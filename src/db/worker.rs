//! The DB thread: connecting, running batches, streaming rows.

use std::sync::mpsc::{Receiver, Sender};
use std::time::Duration;

use tiberius::Client;
use tokio::net::TcpStream;
use tokio_util::compat::{Compat, TokioAsyncWriteCompatExt};

use crate::conn::config::ConnConfig;
use crate::db::protocol::{Command, Event};

/// How long one connect attempt may take before the UI is told it timed out.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// The channels to the DB thread; dropping `commands` ends it, dropping `events` at its next event.
pub struct WorkerHandle {
    /// Send requests to the DB thread here.
    pub commands: Sender<Command>,
    /// Read what happened on the DB thread from here.
    pub events: Receiver<Event>,
}

/// Starts the DB thread. `notify` is called after every event sent (UI passes ctx.request_repaint).
pub fn spawn(notify: impl Fn() + Send + 'static) -> WorkerHandle {
    spawn_with_connect_timeout(notify, CONNECT_TIMEOUT)
}

/// `spawn`, with `connect_timeout` as the connect budget instead of [`CONNECT_TIMEOUT`].
fn spawn_with_connect_timeout(
    notify: impl Fn() + Send + 'static,
    connect_timeout: Duration,
) -> WorkerHandle {
    let (commands, cmd_rx) = std::sync::mpsc::channel();
    let (evt_tx, events) = std::sync::mpsc::channel();
    std::thread::spawn(move || run(cmd_rx, evt_tx, notify, connect_timeout));
    WorkerHandle { commands, events }
}

/// Why a connect attempt failed; the message is what the UI shows the user.
#[derive(Debug, thiserror::Error)]
enum ConnectError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Driver(#[from] tiberius::error::Error),
    #[error("SELECT @@VERSION returned no version")]
    NoVersion,
}

/// Owns the connection until the UI goes away, handling one command at a time.
fn run(
    cmd_rx: Receiver<Command>,
    evt_tx: Sender<Event>,
    notify: impl Fn() + Send + 'static,
    connect_timeout: Duration,
) {
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(e) => {
            // Deliberate: the thread's last word, and no other Event says it never started.
            send(
                &evt_tx,
                &notify,
                Event::ConnectFailed {
                    message: e.to_string(),
                },
            );
            return;
        }
    };

    let mut client = None;
    while let Ok(cmd) = cmd_rx.recv() {
        if !runtime.block_on(handle(cmd, &mut client, &evt_tx, &notify, connect_timeout)) {
            break;
        }
    }
}

/// Handles one command; false means the UI dropped its receiver and the thread should end.
async fn handle(
    cmd: Command,
    client: &mut Option<Client<Compat<TcpStream>>>,
    events: &Sender<Event>,
    notify: &dyn Fn(),
    connect_timeout: Duration,
) -> bool {
    match cmd {
        Command::Connect(cfg) => match tokio::time::timeout(connect_timeout, connect(&cfg)).await {
            Ok(Ok((connected, server))) => {
                *client = Some(connected);
                send(events, notify, Event::Connected { server })
            }
            Ok(Err(e)) => send(
                events,
                notify,
                Event::ConnectFailed {
                    message: e.to_string(),
                },
            ),
            Err(_) => send(
                events,
                notify,
                Event::ConnectFailed {
                    message: "connect timeout".to_owned(),
                },
            ),
        },
        Command::Execute { query_id, sql } => match client.as_mut() {
            Some(client) => execute(client, query_id, sql, events, notify).await,
            None => send(
                events,
                notify,
                Event::QueryFailed {
                    query_id,
                    message: "not connected".to_owned(),
                },
            ),
        },
        Command::Disconnect => {
            *client = None;
            send(events, notify, Event::Disconnected)
        }
        Command::Shutdown => false,
    }
}

/// Opens a connection with these settings and reads the server's version line from it.
async fn connect(cfg: &ConnConfig) -> Result<(Client<Compat<TcpStream>>, String), ConnectError> {
    let config = cfg.to_tiberius();
    let tcp = TcpStream::connect(config.get_addr()).await?;
    tcp.set_nodelay(true)?;
    let mut client = Client::connect(config, tcp.compat_write()).await?;

    let Some(row) = client
        .simple_query("SELECT @@VERSION")
        .await?
        .into_row()
        .await?
    else {
        return Err(ConnectError::NoVersion);
    };
    let Ok(Some(version)) = row.try_get::<&str, _>(0) else {
        return Err(ConnectError::NoVersion);
    };
    Ok((client, version_line(version)))
}

/// The first line of `@@VERSION`: the version, without the build and copyright lines below it.
fn version_line(version: &str) -> String {
    version.lines().next().unwrap_or_default().to_owned()
}

/// Runs one script on an open connection; false means the UI dropped its receiver. M-08 fills this in.
async fn execute(
    _client: &mut Client<Compat<TcpStream>>,
    query_id: u64,
    _sql: String,
    events: &Sender<Event>,
    notify: &dyn Fn(),
) -> bool {
    send(
        events,
        notify,
        Event::QueryFailed {
            query_id,
            message: "execute: not implemented".to_owned(),
        },
    )
}

/// Sends one event, then wakes the UI; false when the UI dropped its receiver.
fn send(events: &Sender<Event>, notify: &dyn Fn(), event: Event) -> bool {
    if events.send(event).is_err() {
        return false;
    }
    notify();
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc::RecvTimeoutError;

    /// How long the DB thread may take to answer a command that needs no server.
    const ANSWER_WITHIN: Duration = Duration::from_secs(5);

    fn config_to(port: u16) -> ConnConfig {
        ConnConfig {
            host: "127.0.0.1".to_owned(),
            port,
            user: "sa".to_owned(),
            password: "pw".to_owned(),
            ..ConnConfig::default()
        }
    }

    // A refused TCP connection has to reach the UI as a worded ConnectFailed, not be swallowed.
    #[test]
    fn connect_to_a_closed_port_reports_connect_failed() {
        let worker = spawn(|| {});
        worker
            .commands
            .send(Command::Connect(config_to(1)))
            .unwrap();

        let event = worker.events.recv_timeout(ANSWER_WITHIN).unwrap();
        assert!(
            matches!(event, Event::ConnectFailed { message } if !message.is_empty()),
            "the UI shows this message to the user"
        );
    }

    // The UI drops events of any other query_id, so Execute answers under the id it was given.
    #[test]
    fn execute_without_a_connection_answers_its_own_query() {
        let worker = spawn(|| {});
        worker
            .commands
            .send(Command::Execute {
                query_id: 7,
                sql: "SELECT 1".to_owned(),
            })
            .unwrap();

        let event = worker.events.recv_timeout(ANSWER_WITHIN).unwrap();
        assert!(
            matches!(event, Event::QueryFailed { query_id: 7, message } if message == "not connected")
        );
    }

    // notify fires once per event: zero leaves the window unpainted, twice repaints it every frame.
    #[test]
    fn notify_fires_once_per_event() {
        let notified = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&notified);
        let worker = spawn(move || {
            counter.fetch_add(1, Ordering::Relaxed);
        });

        for cmd in [
            Command::Execute {
                query_id: 1,
                sql: String::new(),
            },
            Command::Disconnect,
        ] {
            worker.commands.send(cmd).unwrap();
        }
        worker.commands.send(Command::Shutdown).unwrap();
        drop(worker.commands);

        let mut events = Vec::new();
        while let Ok(event) = worker.events.recv() {
            events.push(event);
        }
        assert_eq!(events.len(), 2);
        assert!(matches!(events[0], Event::QueryFailed { query_id: 1, .. }));
        assert!(matches!(events[1], Event::Disconnected));
        assert_eq!(notified.load(Ordering::Relaxed), 2);
    }

    // A server that takes the socket and never answers has to end in "connect timeout": without the
    // timeout the worker hangs and every later command queues behind it.
    #[test]
    fn a_silent_server_times_out_the_connect() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let worker = spawn_with_connect_timeout(|| {}, Duration::from_millis(200));
        worker
            .commands
            .send(Command::Connect(config_to(port)))
            .unwrap();

        let event = worker.events.recv_timeout(ANSWER_WITHIN).unwrap();
        assert!(
            matches!(event, Event::ConnectFailed { message } if message == "connect timeout"),
            "a silent server has to hit the timeout, not an early error"
        );
    }

    // The status bar shows the version only: @@VERSION carries build and copyright lines below it.
    #[test]
    fn version_line_keeps_the_first_line_of_the_server_value() {
        let value = "Microsoft SQL Server 2022 (RTM-CU16) (KB5017553) - 16.0.4125.3 (X64)\n\
                     \tJun  1 2023 09:51:58\n\
                     \tCopyright (C) 2022 Microsoft Corporation\n\
                     \tDeveloper Edition (64-bit) on Windows 10 Pro 10.0 <X64>";
        assert_eq!(
            version_line(value),
            "Microsoft SQL Server 2022 (RTM-CU16) (KB5017553) - 16.0.4125.3 (X64)"
        );
        assert_eq!(version_line(""), "");
    }

    // Shutdown has to leave the loop, or the thread and its connection outlive the window.
    #[test]
    fn shutdown_ends_the_thread() {
        let worker = spawn(|| {});
        worker.commands.send(Command::Shutdown).unwrap();

        assert!(matches!(
            worker.events.recv_timeout(ANSWER_WITHIN),
            Err(RecvTimeoutError::Disconnected)
        ));
    }

    // A window that closes without Shutdown drops the sender; recv() fails and the thread must notice.
    #[test]
    fn dropping_the_commands_sender_ends_the_thread() {
        let worker = spawn(|| {});
        drop(worker.commands);

        assert!(matches!(
            worker.events.recv_timeout(ANSWER_WITHIN),
            Err(RecvTimeoutError::Disconnected)
        ));
    }
}
