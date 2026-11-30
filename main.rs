use std::{env, path::PathBuf, process};

fn print_help() {
    println!("YESH AI — independent cybersecurity research project");
    println!();
    println!("Usage:");
    println!("  yesh-ai inspect-file <path>");
    println!("  yesh-ai help");
    println!();
    println!("This initial build performs local, read-only source inspection.");
    println!("Only assess systems and code you own or are authorized to test.");
}

fn main() {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("inspect-file") => {
            let Some(path) = args.next() else {
                eprintln!("Missing file path.");
                process::exit(2);
            };
            match security_core::inspect_file(&PathBuf::from(path)) {
                Ok(findings) if findings.is_empty() => println!("No starter-rule findings detected."),
                Ok(findings) => {
                    for finding in findings {
                        println!("[{}] {} — {}", finding.severity, finding.rule_id, finding.description);
                        println!("  Location: {}", finding.location);
                    }
                }
                Err(err) => {
                    eprintln!("Inspection failed: {err}");
                    process::exit(1);
                }
            }
        }
        Some("help") | None => print_help(),
        Some(command) => {
            eprintln!("Unknown command: {command}");
            print_help();
            process::exit(2);
        }
    }
}
