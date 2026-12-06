use clap::Parser;
use std::io::{self, IsTerminal, Read};

fn main() {
    let mut args: Vec<String> = std::env::args_os()
        .map(|s| s.to_string_lossy().into_owned())
        .collect();

    if args.len() == 2 && (args[1] == "-h" || args[1] == "--help") {
        ice::app::cli::print_help();
        return;
    }

    let stdin_has_content = !io::stdin().is_terminal();

    if stdin_has_content {
        let mut bytes = Vec::new();
        if let Err(e) = io::stdin().read_to_end(&mut bytes) {
            eprintln!("{}", ice::utils::color::red(&format!("Error: failed to read stdin: {}", e)));
            std::process::exit(1);
        }
        match String::from_utf8(bytes) {
            Ok(text) => {
                let text = text.trim();
                if !text.is_empty() {
                    args.push(text.to_string());
                }
            }
            // Binary input: keep the raw bytes for hexdump/strings/entropy/hashes.
            Err(e) => args.push(ice::utils::utils::set_raw_stdin(e.into_bytes())),
        }
    }

    let candidate = args
        .get(1)
        .filter(|a| !a.starts_with('-'))
        .cloned();

    let cli = ice::app::cli::Cli::try_parse_from(args).unwrap_or_else(|e| {
        match e.kind() {
            clap::error::ErrorKind::DisplayHelp | clap::error::ErrorKind::DisplayVersion => {
                print!("{}", e);
                std::process::exit(0);
            }
            _ => {}
        }
        let suggestion = if e.kind() == clap::error::ErrorKind::InvalidSubcommand {
            candidate
                .as_deref()
                .and_then(ice::utils::fuzzy::suggest_subcommand)
        } else {
            None
        };
        match suggestion {
            Some(list) => {
                eprintln!("{}", ice::utils::color::red(&format!("Error: {}", e)));
                eprintln!("{}", ice::utils::color::yellow(&format!("Did you mean: {}", list)));
            }
            None => eprintln!("{}", ice::utils::color::red(&format!("Error: {}", e))),
        }
        std::process::exit(1);
    });

    if let Err(e) = cli.command.run() {
        eprintln!("{}", ice::utils::color::red(&format!("Error: {}", e)));
        std::process::exit(1);
    }
}
