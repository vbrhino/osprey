use std::sync::atomic::AtomicUsize;

use egui_kittest::kittest::Queryable;

use super::*;

static READS: AtomicUsize = AtomicUsize::new(0);
static WRITES: AtomicUsize = AtomicUsize::new(0);
static DELETES: AtomicUsize = AtomicUsize::new(0);

fn counted_password(_: i64) -> Result<Option<String>, SecretError> {
    READS.fetch_add(1, Ordering::SeqCst);
    Ok(None)
}

fn counted_set(_: i64, _: &str) -> Result<(), SecretError> {
    WRITES.fetch_add(1, Ordering::SeqCst);
    Ok(())
}

fn counted_delete(_: i64) -> Result<(), SecretError> {
    DELETES.fetch_add(1, Ordering::SeqCst);
    Ok(())
}

// a with_env that ignored its store or keychain would show the user's real profiles and write
// their OS keychain from every UI test; the seeded profile must be listed, startup must not read
// the keychain, and save and delete must reach the injected functions.
#[test]
fn with_env_runs_on_the_given_store_and_keychain() {
    let keychain = Keychain {
        password: counted_password,
        set_password: counted_set,
        delete_password: counted_delete,
    };
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .build_eframe(|cc| {
            let store = Store::open_in_memory().expect("in-memory store");
            seed_stored_profile(&store);
            App::with_env(&cc.egui_ctx, store, keychain)
        });
    harness.run_steps(5);

    harness.get_by_label("Run");
    harness.get_by_label("seed");
    assert_eq!(READS.load(Ordering::SeqCst), 0, "startup reads no password");

    let app = harness.state_mut();
    app.save(
        stored_profile(Environment::Test, false),
        Some("secret".to_owned()),
    );
    app.delete(STORED_PROFILE);
    assert_eq!(WRITES.load(Ordering::SeqCst), 1);
    assert_eq!(DELETES.load(Ordering::SeqCst), 1);
}
