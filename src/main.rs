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
        let read = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}")).and_then(|text| {
            nami_lang::from_str(&text).map_err(|m| format!("{file}:{}: {}{}", m.line, m.message, m.hint.map(|h| format!("\n  {h}")).unwrap_or_default()))
        });
        match read {
            Ok(v) if command == "json" => println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default()),
            Ok(_) => println!("{file}: ok"),
            Err(e) => {
                eprintln!("{e}");
                wrong = true;
            }
        }
    }
    if wrong { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}
