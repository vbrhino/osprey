use super::*;
use egui_kittest::kittest::Queryable;

fn panics_password(_: i64) -> Result<Option<String>, SecretError> {
    panic!("the keychain was read at startup");
}

fn panics_set(_: i64, _: &str) -> Result<(), SecretError> {
    panic!("the keychain was written at startup");
}

fn panics_delete(_: i64) -> Result<(), SecretError> {
    panic!("the keychain was cleared at startup");
}

// an app that reached for the OS keychain at startup would prompt the user (or fail) in every UI
// test; with_env must start on the given store and keychain and leave the keychain alone.
#[test]
fn with_env_starts_without_touching_the_keychain() {
    let keychain = Keychain {
        password: panics_password,
        set_password: panics_set,
        delete_password: panics_delete,
    };
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .build_eframe(|cc| {
            let store = Store::open_in_memory().expect("in-memory store");
            App::with_env(&cc.egui_ctx, store, keychain)
        });
    harness.run_steps(5);
    harness.get_by_label("Run");
}
