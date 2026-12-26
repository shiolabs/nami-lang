//! `nami-lang check <file>...` says what's wrong in a file, and `nami-lang json <file>` what it
//! says, as JSON. nami does both itself; this is the language alone.

use std::process::ExitCode;

const USAGE: &str = "usage: nami-lang check <file>...   what's wrong, if anything\n       nami-lang json <file>        what the file says, as JSON";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (command, files) = match args.split_first() {
        Some((c, f)) if (c == "check" && !f.is_empty()) || (c == "json" && f.len() == 1) => (c.as_str(), f),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    let mut wrong = false;
    for file in files {
        let text = match std::fs::read_to_string(file) {
            Ok(text) => text,
            Err(e) => {
                eprintln!("{file}: {e}");
                wrong = true;
                continue;
            }
        };
        let mistakes = nami_lang::mistakes(&text);
        for m in &mistakes {
            eprintln!("{file}:{}:{}: {}{}", m.line, m.column, m.message, m.hint.as_ref().map(|h| format!("\n  {h}")).unwrap_or_default());
        }
        wrong |= !mistakes.is_empty();
        match nami_lang::from_str(&text) {
            Ok(v) if command == "json" => println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default()),
            Ok(_) => println!("{file}: ok"),
            Err(_) => {}
        }
    }
    if wrong { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}
