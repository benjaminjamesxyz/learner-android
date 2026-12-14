//! Desktop launcher. The application itself lives in the library crate
//! (`src/lib.rs`), which also carries the Android cdylib entry point.

#[cfg(not(target_os = "android"))]
fn main() {
    main::run();
}

// The Android bin target is never built (packaging compiles the cdylib only,
// see scripts/build-fdroid.sh); keep a valid main so `cargo check` on all
// targets still passes.
#[cfg(target_os = "android")]
fn main() {
    main::run();
}
