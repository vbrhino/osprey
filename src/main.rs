//! Binary entry point: opens the `osprey` window.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use osprey::ui::app::App;

const ICON_PNG: &[u8] = include_bytes!("../assets/icon/icon-256.png");

fn main() -> eframe::Result {
    install_crypto_provider();
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Osprey")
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
    use super::{ICON_PNG, install_crypto_provider};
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
}
