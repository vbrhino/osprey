//! Binary entry point: opens the `osprey` window.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use osprey::build_info;
use osprey::ui::app::App;

const ICON_PNG: &[u8] = include_bytes!("../assets/icon/icon-256.png");

fn main() -> eframe::Result {
    // A window carries its build in the title bar; from a terminal `--version` names it without
    // opening one, which is how an installed binary is told apart from an older one.
    if matches!(
        std::env::args().nth(1).as_deref(),
        Some("--version" | "-V" | "version")
    ) {
        println!("osprey {}", build_info::summary());
        return Ok(());
    }
    install_panic_hook(crash_log_path());
    install_crypto_provider();
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(format!("Osprey {}", build_info::short()))
        // Wayland compositors (WSLg too) find the icon through `osprey.desktop` by this id.
        .with_app_id("osprey")
        .with_inner_size([1200.0, 800.0]);
    match eframe::icon_data::from_png_bytes(ICON_PNG) {
        Ok(icon) => viewport = viewport.with_icon(icon),
        Err(err) => eprintln!("window icon not loaded: {err}"),
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native("Osprey", options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}

/// `crash.log` in the app data dir, the dir the store lives in; None when the system has none.
fn crash_log_path() -> Option<std::path::PathBuf> {
    directories::ProjectDirs::from("", "", "osprey").map(|dirs| dirs.data_dir().join("crash.log"))
}

/// Appends every panic to `log` (time, version, message, location, backtrace) and then runs the
/// default hook, so the terminal output stays as it was. Only the panic payload and the backtrace
/// are written, never a cell value or a password.
fn install_panic_hook(log: Option<std::path::PathBuf>) {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Some(log) = &log {
            append_crash(log, info);
        }
        default_hook(info);
    }));
}

/// One crash entry at the end of `log`; a log that cannot be written is reported on stderr only.
fn append_crash(log: &std::path::Path, info: &std::panic::PanicHookInfo<'_>) {
    use std::io::Write;
    let location = info
        .location()
        .map_or_else(|| "unknown".to_owned(), ToString::to_string);
    let entry = format!(
        "[{}] osprey {}\npanic: {}\nat {}\n{}\n\n",
        chrono::Local::now().format("%Y-%m-%d %H:%M:%S"),
        build_info::summary(),
        info.payload_as_str().unwrap_or("non-text panic payload"),
        location,
        std::backtrace::Backtrace::force_capture(),
    );
    let written = log
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(log)
        })
        .and_then(|mut file| file.write_all(entry.as_bytes()));
    if let Err(error) = written {
        eprintln!("crash log not written: {error}");
    }
}

/// Makes aws-lc-rs the TLS backend of the whole process, before any connection thread starts.
/// Two backends are compiled in (tiberius brings aws-lc-rs, ureq brings ring), so rustls cannot pick
/// one on its own and the Redis client, which asks rustls for the process default, panics without it.
fn install_crypto_provider() {
    if rustls::crypto::aws_lc_rs::default_provider()
        .install_default()
        .is_err()
    {
        eprintln!("a TLS crypto provider was already installed; keeping it");
    }
}

#[cfg(test)]
mod tests {
    use super::{ICON_PNG, install_crypto_provider, install_panic_hook};
    use osprey::build_info::BUILD_ID;
    use osprey::db::protocol::Event;
    use osprey::kv::protocol::{KvCommand, KvConfig};
    use std::io::Write;
    use std::net::TcpListener;
    use std::time::Duration;

    // Without one process-wide TLS backend the Redis client panics on a `rediss://` connect, the
    // thread dies, and the link sits on "connecting" forever instead of reporting the failure.
    #[test]
    fn a_tls_connect_to_a_plain_server_fails_without_killing_the_redis_thread() {
        install_crypto_provider();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            if let Ok((mut socket, _)) = listener.accept() {
                let _ = socket.write_all(b"-ERR plain text, no TLS here\r\n");
            }
        });
        let handle = osprey::kv::worker::spawn(|| {});
        let cfg = KvConfig {
            host: "127.0.0.1".to_owned(),
            port,
            password: "secret".to_owned(),
            tls: true,
            ..KvConfig::default()
        };
        handle.commands.send(KvCommand::Connect(cfg)).unwrap();
        match handle.events.recv_timeout(Duration::from_secs(15)) {
            Ok(Event::ConnectFailed { message }) => {
                assert!(!message.contains("CryptoProvider"), "{message}");
            }
            other => panic!("expected ConnectFailed, got {other:?}"),
        }
    }

    // A corrupted or replaced icon file would ship an iconless window with every check green.
    #[test]
    fn embedded_icon_decodes_at_256_px() {
        let icon = eframe::icon_data::from_png_bytes(ICON_PNG).unwrap();
        assert_eq!((icon.width, icon.height), (256, 256));
    }

    // A hook that only prints leaves a GUI started from a shortcut with no trace of its crash; one
    // that overwrites loses the earlier crash.
    #[test]
    fn a_panic_on_a_thread_is_appended_to_the_crash_log() {
        let dir = std::env::temp_dir().join(format!("osprey-crash-{}", std::process::id()));
        let log = dir.join("crash.log");
        let _ = std::fs::remove_dir_all(&dir);
        let previous = std::panic::take_hook();
        install_panic_hook(Some(log.clone()));
        for message in ["first boom", "second boom"] {
            let _ = std::thread::spawn(move || panic!("{message}")).join();
        }
        std::panic::set_hook(previous);
        let text = std::fs::read_to_string(&log).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(text.contains("panic: first boom"), "{text}");
        assert!(text.contains("panic: second boom"), "{text}");
        // The location arrives with the platform's own separators: `src/main.rs` on unix,
        // `src\main.rs` on Windows. What is held is that a file and line were written down.
        assert!(text.contains("main.rs:"), "location: {text}");
        assert!(text.contains("   0: "), "backtrace: {text}");
        // A crash report that only says `osprey 0.1.0` names no build: every build says that.
        assert!(
            text.contains(&format!("osprey 0.1.0 · {BUILD_ID}")),
            "{text}"
        );
    }
}
