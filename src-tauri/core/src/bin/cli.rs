//! The save editors on the command line (see save_editors::command_line).
fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let (answer, code) = match gte_core::save_editors::command_line(&arguments) {
        Ok(result) => (serde_json::json!({ "ok": true, "result": result }), 0),
        Err(error) => (serde_json::json!({ "ok": false, "error": error.message }), 2),
    };
    println!("{answer}");
    std::process::exit(code);
}
