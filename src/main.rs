//! The command: `textstat --version`, `textstat greet <name>`, `textstat count <file> [--json]`,
//! and `textstat longest <file>`.
use std::{
    ffi::OsString,
    io::{self, ErrorKind, Write},
    path::Path,
    process::ExitCode,
};

fn main() -> ExitCode {
    let Ok(args) = std::env::args_os()
        .skip(1)
        .map(OsString::into_string)
        .collect::<Result<Vec<_>, _>>()
    else {
        eprintln!("error: arguments must be valid UTF-8");
        return ExitCode::from(2);
    };
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["--version"] => {
            println!("{}", textstat::version());
            ExitCode::SUCCESS
        }
        ["greet", name] => match textstat::greet(name) {
            Some(text) => {
                println!("{text}");
                ExitCode::SUCCESS
            }
            None => {
                eprintln!("error: greet needs a name");
                ExitCode::from(2)
            }
        },
        args @ (["count", file] | ["count", file, "--json"]) => {
            match textstat::count_file(Path::new(file)) {
                Ok(counts) if args.len() == 3 => {
                    println!("{}", counts.to_json());
                    ExitCode::SUCCESS
                }
                Ok(textstat::Counts {
                    lines,
                    words,
                    chars,
                }) => {
                    println!("lines={lines} words={words} chars={chars}");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("error: {file}: {error}");
                    ExitCode::from(1)
                }
            }
        }
        ["longest", file] => match textstat::longest_word_file(Path::new(file)) {
            Ok(word) => match writeln!(io::stdout().lock(), "{word}") {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) if error.kind() == ErrorKind::BrokenPipe => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("error: stdout: {error}");
                    ExitCode::from(1)
                }
            },
            Err(error) => {
                eprintln!("error: {file}: {error}");
                ExitCode::from(1)
            }
        },
        ["longest", ..] => {
            eprintln!("usage: textstat longest <file>");
            ExitCode::from(2)
        }
        _ => {
            eprintln!(
                "usage: textstat --version | textstat greet <name> | \
                 textstat count <file> [--json] | textstat longest <file>"
            );
            ExitCode::from(2)
        }
    }
}
