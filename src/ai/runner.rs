//! The AI thread: one request at a time, running the provider's command and streaming its answer.

use std::collections::VecDeque;
use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::process::{Child, ChildStderr, ChildStdin, ChildStdout, Command, ExitStatus, Stdio};
use std::sync::mpsc::{Receiver, RecvError, RecvTimeoutError, Sender, channel};
use std::time::{Duration, Instant};

use crate::store::ai::AiProvider;

/// How often the command loop looks for a command and at the running process.
const POLL: Duration = Duration::from_millis(50);
/// How long a process may stay silent before it is killed and the request is called a timeout.
/// Anything it writes, to stdout or to stderr, starts the clock again.
const IDLE_TIMEOUT: Duration = Duration::from_secs(300);
/// Stderr lines a failed request reports back.
const STDERR_TAIL: usize = 20;
/// Bytes of stdout one read takes.
const READ_BYTES: usize = 8 * 1024;
/// How long the answer still in the pipes is collected after the process exits.
const EXIT_DRAIN: Duration = Duration::from_millis(200);
/// What the UI is told about a request it cancelled itself, or that a new request replaced.
const CANCELLED: &str = "cancelled";

/// The commands the AI thread handles.
pub enum AiCommand {
    /// Run `provider`'s command with `prompt` on its stdin, answering as `request_id`.
    Run {
        /// Id every event of this request carries.
        request_id: u64,
        /// The provider whose command is started.
        provider: AiProvider,
        /// The text written to the command's stdin; never logged.
        prompt: String,
    },
    /// Kill the running request; nothing running means nothing happens.
    Cancel,
    /// End the thread, killing whatever still runs.
    Shutdown,
}

/// What the AI thread reports about a request.
#[derive(Debug)]
pub enum AiEvent {
    /// Part of the answer, in the order the command wrote it.
    Chunk {
        /// Request this part belongs to.
        request_id: u64,
        /// The text, complete characters only.
        text: String,
    },
    /// The command answered with exit status 0.
    Done {
        /// Request that finished.
        request_id: u64,
    },
    /// The request failed; `message` is what the UI shows.
    Failed {
        /// Request that failed.
        request_id: u64,
        /// Why it failed.
        message: String,
    },
}

/// The channels to the AI thread; dropping `commands` ends it.
pub struct AiHandle {
    /// Send requests to the AI thread here.
    pub commands: Sender<AiCommand>,
    /// Read the answers from here.
    pub events: Receiver<AiEvent>,
}

/// Starts the AI thread; `notify` after every event. A request runs `provider.program` with
/// `provider.args`, the prompt on stdin, stdout streamed in chunks; non-zero exit → Failed with the
/// last stderr lines; 300 s without output → Failed("timeout"); Cancel kills the process.
pub fn spawn(notify: impl Fn() + Send + 'static) -> AiHandle {
    spawn_with_idle_timeout(notify, IDLE_TIMEOUT)
}

/// `spawn`, with `idle_timeout` as the silence budget instead of [`IDLE_TIMEOUT`].
fn spawn_with_idle_timeout(notify: impl Fn() + Send + 'static, idle_timeout: Duration) -> AiHandle {
    let (commands, cmd_rx) = channel();
    let (evt_tx, events) = channel();
    std::thread::spawn(move || run(cmd_rx, evt_tx, notify, idle_timeout));
    AiHandle { commands, events }
}

/// What one process's reader threads forward to the command loop.
enum ReaderMessage {
    /// Part of stdout.
    Chunk(String),
    /// One line of stderr.
    Stderr(String),
}

/// Sends events to the UI and wakes it; false when the UI has gone away.
struct Uplink<'a> {
    events: &'a Sender<AiEvent>,
    notify: &'a dyn Fn(),
}

impl Uplink<'_> {
    /// Sends one event, then wakes the UI; false when the UI dropped its receiver.
    fn send(&self, event: AiEvent) -> bool {
        if self.events.send(event).is_err() {
            return false;
        }
        (self.notify)();
        true
    }
}

/// One running request: the process, what its reader threads forward, and the stderr kept for a
/// failure. The prompt is not kept here: the thread that wrote it to stdin is already gone.
struct Request {
    request_id: u64,
    program: String,
    child: Child,
    /// One channel for both readers: it closes when the last of them is done.
    messages: Receiver<ReaderMessage>,
    stderr: VecDeque<String>,
    last_output: Instant,
}

impl Request {
    /// Starts `provider`'s command with the prompt on its stdin; the error is what the UI is told
    /// about a command that cannot be started.
    fn start(request_id: u64, provider: &AiProvider, prompt: String) -> Result<Request, String> {
        let mut command = Command::new(&provider.program);
        command
            .args(&provider.args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = match command.spawn() {
            Ok(child) => child,
            Err(error) => return Err(format!("cannot start {}: {error}", provider.program)),
        };
        let (messages_tx, messages) = channel();
        if let Some(stdin) = child.stdin.take() {
            std::thread::spawn(move || write_prompt(stdin, prompt));
        }
        if let Some(stdout) = child.stdout.take() {
            let stdout_tx = messages_tx.clone();
            std::thread::spawn(move || read_stdout(stdout, stdout_tx));
        }
        if let Some(stderr) = child.stderr.take() {
            let stderr_tx = messages_tx.clone();
            std::thread::spawn(move || read_stderr(stderr, stderr_tx));
        }
        drop(messages_tx);
        Ok(Request {
            request_id,
            program: provider.program.clone(),
            child,
            messages,
            stderr: VecDeque::new(),
            last_output: Instant::now(),
        })
    }

    /// Forwards what the process produced since the last look; Some is the event that ends the
    /// request.
    fn poll(&mut self, uplink: &Uplink<'_>, idle_timeout: Duration) -> Option<AiEvent> {
        loop {
            match self.messages.try_recv() {
                Ok(ReaderMessage::Chunk(text)) => {
                    self.last_output = Instant::now();
                    self.forward(uplink, text);
                }
                Ok(ReaderMessage::Stderr(line)) => {
                    self.last_output = Instant::now();
                    self.keep_stderr(line);
                }
                Err(_) => break,
            }
        }
        match self.child.try_wait() {
            Ok(None) => {}
            Ok(Some(status)) => return Some(self.finish(status, uplink)),
            Err(error) => {
                return Some(AiEvent::Failed {
                    request_id: self.request_id,
                    message: format!("cannot wait for {}: {error}", self.program),
                });
            }
        }
        if self.last_output.elapsed() >= idle_timeout {
            let request_id = self.request_id;
            self.kill();
            return Some(AiEvent::Failed {
                request_id,
                message: "timeout".to_owned(),
            });
        }
        None
    }

    /// Kills the process and reaps it; its reader threads see the pipes close and stop. Only this
    /// process is killed: a wrapper command keeps its own children running, and killing a whole
    /// process group would need a dependency this card does not add.
    fn kill(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }

    /// Sends one part of the answer to the UI.
    fn forward(&self, uplink: &Uplink<'_>, text: String) {
        let _ = uplink.send(AiEvent::Chunk {
            request_id: self.request_id,
            text,
        });
    }

    /// Keeps the last [`STDERR_TAIL`] stderr lines of the request.
    fn keep_stderr(&mut self, line: String) {
        if self.stderr.len() == STDERR_TAIL {
            self.stderr.pop_front();
        }
        self.stderr.push_back(line);
    }

    /// Collects the answer still in the pipes, then ends the request on the process's exit status.
    fn finish(&mut self, status: ExitStatus, uplink: &Uplink<'_>) -> AiEvent {
        let deadline = Instant::now() + EXIT_DRAIN;
        loop {
            let wait = deadline.saturating_duration_since(Instant::now());
            if wait.is_zero() {
                break;
            }
            match self.messages.recv_timeout(wait) {
                Ok(ReaderMessage::Chunk(text)) => {
                    self.forward(uplink, text);
                }
                Ok(ReaderMessage::Stderr(line)) => {
                    self.keep_stderr(line);
                }
                Err(_) => break,
            }
        }
        let request_id = self.request_id;
        if status.success() {
            AiEvent::Done { request_id }
        } else {
            AiEvent::Failed {
                request_id,
                message: failure_message(status, &self.stderr),
            }
        }
    }
}

/// Owns the command loop: one request at a time, commands and process status polled every
/// [`POLL`] while one runs.
fn run(
    cmd_rx: Receiver<AiCommand>,
    evt_tx: Sender<AiEvent>,
    notify: impl Fn() + Send + 'static,
    idle_timeout: Duration,
) {
    let uplink = Uplink {
        events: &evt_tx,
        notify: &notify,
    };
    let mut active: Option<Request> = None;
    loop {
        let command = if active.is_some() {
            match cmd_rx.recv_timeout(POLL) {
                Ok(command) => Some(command),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => break,
            }
        } else {
            match cmd_rx.recv() {
                Ok(command) => Some(command),
                Err(RecvError) => break,
            }
        };
        match command {
            Some(AiCommand::Shutdown) => {
                if let Some(mut request) = active.take() {
                    request.kill();
                }
                break;
            }
            Some(AiCommand::Cancel) => {
                if let Some(request) = active.take()
                    && !cancel(request, &uplink)
                {
                    break;
                }
            }
            Some(AiCommand::Run {
                request_id,
                provider,
                prompt,
            }) => {
                if let Some(previous) = active.take()
                    && !cancel(previous, &uplink)
                {
                    break;
                }
                match Request::start(request_id, &provider, prompt) {
                    Ok(request) => active = Some(request),
                    Err(message) => {
                        if !uplink.send(AiEvent::Failed {
                            request_id,
                            message,
                        }) {
                            break;
                        }
                    }
                }
            }
            None => {}
        }
        if let Some(request) = &mut active
            && let Some(event) = request.poll(&uplink, idle_timeout)
        {
            active = None;
            if !uplink.send(event) {
                break;
            }
        }
    }
}

/// Kills `request` and tells the UI it was cancelled; false when the UI has gone away.
fn cancel(mut request: Request, uplink: &Uplink<'_>) -> bool {
    let request_id = request.request_id;
    request.kill();
    uplink.send(AiEvent::Failed {
        request_id,
        message: CANCELLED.to_owned(),
    })
}

/// The last stderr lines of a failed request, with its exit status in front.
fn failure_message(status: ExitStatus, stderr: &VecDeque<String>) -> String {
    let status = match status.code() {
        Some(code) => code.to_string(),
        None => "by signal".to_owned(),
    };
    if stderr.is_empty() {
        return format!("exit status {status}");
    }
    format!(
        "exit status {status}: {}",
        stderr
            .iter()
            .map(String::as_str)
            .collect::<Vec<&str>>()
            .join("\n")
    )
}

/// Writes the prompt to the child's stdin and closes it; on its own thread, so a command that never
/// reads its stdin cannot stop the command loop.
fn write_prompt(mut stdin: ChildStdin, prompt: String) {
    let _ = stdin.write_all(prompt.as_bytes());
}

/// Forwards `stdout` in chunks until it ends, re-joining characters split across reads.
fn read_stdout(mut stdout: ChildStdout, messages: Sender<ReaderMessage>) {
    let mut pending: Vec<u8> = Vec::new();
    let mut buffer = [0_u8; READ_BYTES];
    loop {
        match stdout.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => {
                pending.extend_from_slice(&buffer[..read]);
                let text = complete_text(&mut pending);
                if !text.is_empty() && messages.send(ReaderMessage::Chunk(text)).is_err() {
                    return;
                }
            }
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(_) => break,
        }
    }
    if !pending.is_empty() {
        let text = String::from_utf8_lossy(&pending).into_owned();
        let _ = messages.send(ReaderMessage::Chunk(text));
    }
}

/// Forwards `stderr` as one message per line until it ends; a line that is not UTF-8 is forwarded
/// as it reads, so one byte does not lose the lines after it.
fn read_stderr(stderr: ChildStderr, messages: Sender<ReaderMessage>) {
    let mut reader = BufReader::new(stderr);
    let mut line: Vec<u8> = Vec::new();
    loop {
        line.clear();
        match reader.read_until(b'\n', &mut line) {
            Ok(0) => break,
            Ok(_) => {
                while line.last() == Some(&b'\n') || line.last() == Some(&b'\r') {
                    line.pop();
                }
                let text = String::from_utf8_lossy(&line).into_owned();
                if messages.send(ReaderMessage::Stderr(text)).is_err() {
                    return;
                }
            }
            Err(_) => break,
        }
    }
}

/// The text of the complete characters at the front of `pending`; the bytes of a character that a
/// read cut in half stay in `pending` for the next read.
fn complete_text(pending: &mut Vec<u8>) -> String {
    let taken = match std::str::from_utf8(pending) {
        Ok(text) => text.len(),
        Err(error) => error.valid_up_to() + error.error_len().unwrap_or(0),
    };
    if taken == 0 {
        return String::new();
    }
    let text = String::from_utf8_lossy(&pending[..taken]).into_owned();
    pending.drain(..taken);
    text
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// How long a started command may take to answer.
    const ANSWER_WITHIN: Duration = Duration::from_secs(10);
    /// How long a killed command had to write its marker file, so a missing marker means it died.
    const MARKER_WAIT: Duration = Duration::from_millis(900);

    fn provider(program: &str, args: &[&str]) -> AiProvider {
        AiProvider {
            id: Some(1),
            name: "test".to_owned(),
            program: program.to_owned(),
            args: args.iter().map(|arg| (*arg).to_owned()).collect(),
            local: true,
            share_server: false,
            share_error: false,
            is_default: false,
        }
    }

    fn run_request(ai: &AiHandle, request_id: u64, command: &AiProvider, prompt: &str) {
        ai.commands
            .send(AiCommand::Run {
                request_id,
                provider: command.clone(),
                prompt: prompt.to_owned(),
            })
            .unwrap();
    }

    /// Events until the request that was sent last is over; a Failed is shown as itself.
    fn events_until_done(ai: &AiHandle) -> Vec<AiEvent> {
        let mut events = Vec::new();
        loop {
            let event = ai.events.recv_timeout(ANSWER_WITHIN).unwrap();
            match event {
                AiEvent::Chunk { .. } => events.push(event),
                AiEvent::Done { .. } => {
                    events.push(event);
                    return events;
                }
                AiEvent::Failed { .. } => panic!("the request failed: {event:?}"),
            }
        }
    }

    fn answer(events: &[AiEvent]) -> String {
        events
            .iter()
            .filter_map(|event| match event {
                AiEvent::Chunk { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect()
    }

    /// A file in the temporary directory, named for the test that uses it.
    fn marker(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("mssql-ui-p27-{name}-{}", std::process::id()))
    }

    /// A command that writes `marker` half a second after it starts: the marker staying away is the
    /// proof that the runner killed the command instead of only stopping listening to it.
    fn marks_after(marker: &Path) -> AiProvider {
        let script = format!("sleep 0.5; touch '{}'", marker.display());
        provider("sh", &["-c", script.as_str()])
    }

    /// The request id of the last event, which every event of a request carries.
    fn request_id(events: &[AiEvent]) -> u64 {
        match events.last().unwrap() {
            AiEvent::Chunk { request_id, .. }
            | AiEvent::Done { request_id }
            | AiEvent::Failed { request_id, .. } => *request_id,
        }
    }

    // A command that only reads its arguments answers nothing, so the prompt has to reach its stdin
    // and stdin has to close for it to finish.
    #[test]
    fn prompt_reaches_stdin_and_exit_0_is_done() {
        let ai = spawn(|| {});
        run_request(&ai, 1, &provider("cat", &[]), "hello ai\n");

        let events = events_until_done(&ai);
        assert_eq!(answer(&events), "hello ai\n");
        assert_eq!(request_id(&events), 1);
        assert!(ai.events.recv_timeout(Duration::from_millis(100)).is_err());
    }

    // A command that cannot be started has to reach the UI as a Failed naming the program, not
    // leave the panel waiting.
    #[test]
    fn a_program_that_is_not_there_fails_naming_it() {
        let ai = spawn(|| {});
        run_request(
            &ai,
            1,
            &provider("mssql-ui-no-such-program", &["-p"]),
            "prompt",
        );

        let event = ai.events.recv_timeout(ANSWER_WITHIN).unwrap();
        assert!(
            matches!(event, AiEvent::Failed { request_id: 1, ref message }
                if message.starts_with("cannot start mssql-ui-no-such-program: ")),
            "the UI shows this message to the user: {event:?}"
        );
    }

    // The answer arrives in pieces: chunks keep their order and a character a read cut in half is
    // re-joined instead of reaching the editor as replacement characters.
    #[test]
    fn chunks_keep_their_order_and_split_characters_are_rejoined() {
        let ai = spawn(|| {});
        run_request(
            &ai,
            1,
            &provider(
                "sh",
                &[
                    "-c",
                    "printf 'a'; sleep 0.2; printf '\\303'; sleep 0.2; printf '\\251 z'",
                ],
            ),
            "prompt",
        );

        let events = events_until_done(&ai);
        assert_eq!(answer(&events), "aé z");
        assert!(
            events
                .iter()
                .filter(|event| matches!(event, AiEvent::Chunk { .. }))
                .count()
                >= 2,
            "the answer is streamed, not held back: {events:?}"
        );
    }

    // A command that fails says why on stderr, and only the last 20 lines are kept: the UI has to
    // see the end of a long complaint rather than its start.
    #[test]
    fn a_non_zero_exit_fails_with_its_last_stderr_lines() {
        let ai = spawn(|| {});
        run_request(
            &ai,
            1,
            &provider(
                "sh",
                &[
                    "-c",
                    "i=0; while [ $i -lt 25 ]; do i=$((i + 1)); printf 'line %s\\n' \"$i\" >&2; done; exit 3",
                ],
            ),
            "prompt",
        );

        let event = ai.events.recv_timeout(ANSWER_WITHIN).unwrap();
        let AiEvent::Failed {
            request_id: 1,
            message,
        } = event
        else {
            panic!("the command failed, the UI sees: {event:?}");
        };
        assert!(message.contains("exit status 3"), "{message}");
        assert!(
            message.contains("line 25") && message.contains("line 6"),
            "the last 20 lines are there: {message}"
        );
        assert!(
            !message.contains("line 5"),
            "the first five of 25 lines are dropped: {message}"
        );
    }

    // A command that stops answering has to be killed and not only given up on; the silence budget
    // is short here so the test does not wait for the real 300 s.
    #[test]
    fn silence_for_the_idle_timeout_kills_the_command() {
        let marker = marker("timeout");
        let _ = std::fs::remove_file(&marker);
        let ai = spawn_with_idle_timeout(|| {}, Duration::from_millis(300));
        run_request(&ai, 1, &marks_after(&marker), "prompt");

        let event = ai.events.recv_timeout(ANSWER_WITHIN).unwrap();
        assert!(
            matches!(event, AiEvent::Failed { request_id: 1, ref message } if message == "timeout"),
            "the UI shows this message to the user: {event:?}"
        );
        std::thread::sleep(MARKER_WAIT);
        assert!(
            !marker.exists(),
            "the timed-out command died before it could write {}",
            marker.display()
        );
        let _ = std::fs::remove_file(&marker);
    }

    // Answering restarts the silence clock: a command that keeps streaming must not be killed at
    // the idle timeout, however long it takes. Each gap stays well under the budget and their total
    // well over it, so a runner that never restarts the clock still kills the command.
    #[test]
    fn output_resets_the_idle_timeout() {
        let ai = spawn_with_idle_timeout(|| {}, Duration::from_secs(1));
        run_request(
            &ai,
            1,
            &provider(
                "sh",
                &[
                    "-c",
                    "printf a; sleep 0.4; printf b; sleep 0.4; printf c; sleep 0.4; printf d; sleep 0.4; printf e",
                ],
            ),
            "prompt",
        );

        let events = events_until_done(&ai);
        assert_eq!(answer(&events), "abcde");
    }

    // Cancel has to kill the process: dropping the request answers just as fast while the command
    // keeps running and costing.
    #[test]
    fn cancel_kills_the_running_command() {
        let marker = marker("cancel");
        let _ = std::fs::remove_file(&marker);
        let ai = spawn(|| {});
        run_request(&ai, 1, &marks_after(&marker), "prompt");

        ai.commands.send(AiCommand::Cancel).unwrap();
        let event = ai.events.recv_timeout(Duration::from_secs(1)).unwrap();
        assert!(
            matches!(event, AiEvent::Failed { request_id: 1, ref message } if message == CANCELLED),
            "cancel answers within a second: {event:?}"
        );
        assert!(ai.events.recv_timeout(Duration::from_millis(100)).is_err());
        std::thread::sleep(MARKER_WAIT);
        assert!(
            !marker.exists(),
            "the cancelled command died before it could write {}",
            marker.display()
        );
        let _ = std::fs::remove_file(&marker);
    }

    // The panel only follows one request: a new one replaces the running one, whose command has to
    // be killed rather than left running behind the new one.
    #[test]
    fn a_new_request_cancels_the_running_one() {
        let marker = marker("replace");
        let _ = std::fs::remove_file(&marker);
        let ai = spawn(|| {});
        run_request(&ai, 1, &marks_after(&marker), "prompt");
        run_request(&ai, 2, &provider("cat", &[]), "second\n");

        let cancelled = ai.events.recv_timeout(ANSWER_WITHIN).unwrap();
        assert!(
            matches!(cancelled, AiEvent::Failed { request_id: 1, ref message } if message == CANCELLED),
            "the replaced request is reported as cancelled: {cancelled:?}"
        );
        let events = events_until_done(&ai);
        assert_eq!(answer(&events), "second\n");
        assert_eq!(request_id(&events), 2);
        std::thread::sleep(MARKER_WAIT);
        assert!(
            !marker.exists(),
            "the replaced command died before it could write {}",
            marker.display()
        );
        let _ = std::fs::remove_file(&marker);
    }

    // Every event wakes the UI: without that call the answer sits in the channel until the user
    // happens to cause the next repaint. The runner wakes after it sends, so the wake of the last
    // event can still be on its way when that event is read here.
    #[test]
    fn every_event_wakes_the_ui() {
        let woken = Arc::new(AtomicUsize::new(0));
        let counting = Arc::clone(&woken);
        let ai = spawn(move || {
            counting.fetch_add(1, Ordering::Relaxed);
        });
        run_request(&ai, 1, &provider("cat", &[]), "hello\n");

        let events = events_until_done(&ai);
        let deadline = Instant::now() + Duration::from_secs(1);
        while woken.load(Ordering::Relaxed) < events.len() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
        let wakes = woken.load(Ordering::Relaxed);
        assert!(
            wakes >= events.len(),
            "one wake per event: {wakes} wakes for {} events",
            events.len()
        );
    }
}
