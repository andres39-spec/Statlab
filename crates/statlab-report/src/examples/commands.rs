//! Help › Examples and the file for AI assistants on JSON, for the differential tests that hold them to v1's TypeScript. Commands are
//! named `example.…`.

use serde_json::Value;

/// The commands, by name.
pub const COMMANDS: &[&str] = &[];

/// Run a command on its input, or `None` when it is not one of these.
pub fn run(command: &str, _input: &Value) -> Option<Result<Value, String>> {
    if !COMMANDS.contains(&command) {
        return None;
    }
    None
}
