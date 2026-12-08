//! `statlab`, the native program for Windows, macOS and Linux.

fn main() {
    let argv: Vec<String> = std::env::args_os().skip(1).map(|arg| arg.to_string_lossy().into_owned()).collect();
    let mut io = statlab_cli::native::NativeIo::new();
    std::process::exit(statlab_cli::run_cli(&argv, &mut io));
}
