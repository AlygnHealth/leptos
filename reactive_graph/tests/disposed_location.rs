//! A read of a disposed value panics at the caller's line, not at a line
//! of `traits.rs`: a release build has no other way to say which call
//! it was.

use reactive_graph::{
    owner::{Owner, StoredValue},
    signal::RwSignal,
    traits::{Get, GetValue},
};
use std::sync::{Arc, Mutex};

/// The panic hook is global, so the tests take turns with it.
static HOOK: Mutex<()> = Mutex::new(());

fn panic_file_of(read: impl FnOnce() + std::panic::UnwindSafe) -> String {
    let _turn = HOOK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let seen = Arc::new(Mutex::new(String::new()));
    let kept = Arc::clone(&seen);
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        *kept.lock().unwrap() =
            info.location().map(|at| at.file().to_string()).unwrap_or_default();
    }));
    let outcome = std::panic::catch_unwind(read);
    std::panic::set_hook(before);
    assert!(outcome.is_err(), "the read did not panic");
    let file = seen.lock().unwrap().clone();
    file
}

#[test]
fn a_disposed_stored_values_panic_names_the_caller() {
    let owner = Owner::new();
    let value = owner.with(|| StoredValue::new(1));
    owner.cleanup();
    let file = panic_file_of(move || {
        value.get_value();
    });
    assert!(file.ends_with("disposed_location.rs"), "panicked at {file}");
}

#[test]
fn a_disposed_signals_panic_names_the_caller() {
    let owner = Owner::new();
    let signal = owner.with(|| RwSignal::new(1));
    owner.cleanup();
    let file = panic_file_of(move || {
        signal.get();
    });
    assert!(file.ends_with("disposed_location.rs"), "panicked at {file}");
}
