//! `statlab`, the native program for Windows, macOS and Linux.

fn main() {
    let argv: Vec<String> = std::env::args_os().skip(1).map(|arg| arg.to_string_lossy().into_owned()).collect();
    let mut io = statlab_cli::native::NativeIo::new();
    // An internal error (a panic, which the default hook has described) exits with 2, as anything
    // else that goes wrong does, rather than Rust's 101.
    let status = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| statlab_cli::run_cli(&argv, &mut io)));
    std::process::exit(status.unwrap_or(statlab_cli::cli::TROUBLE));
}
