//! The command: `textstat --version`, `textstat greet <name>`, `textstat count <file> [--json]`,
//! and `textstat longest <file>`.
use std::{
    ffi::OsString,
    fmt,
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
        return write_diagnostic(2, format_args!("error: arguments must be valid UTF-8"));
    };
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["--version"] => write_result(format_args!("{}", textstat::version())),
        ["greet", name] => match textstat::greet(name) {
            Some(text) => write_result(format_args!("{text}")),
            None => write_diagnostic(2, format_args!("error: greet needs a name")),
        },
        args @ (["count", file] | ["count", file, "--json"]) => {
            match textstat::count_file(Path::new(file)) {
                Ok(counts) if args.len() == 3 => write_result(format_args!("{}", counts.to_json())),
                Ok(textstat::Counts {
                    lines,
                    words,
                    chars,
                }) => write_result(format_args!("lines={lines} words={words} chars={chars}")),
                Err(error) => write_diagnostic(1, format_args!("error: {file}: {error}")),
            }
        }
        ["longest", file] => match textstat::longest_word_file(Path::new(file)) {
            Ok(word) => write_result(format_args!("{word}")),
            Err(error) => write_diagnostic(1, format_args!("error: {file}: {error}")),
        },
        ["longest", ..] => write_diagnostic(2, format_args!("usage: textstat longest <file>")),
        _ => write_diagnostic(
            2,
            format_args!(
                "usage: textstat --version | textstat greet <name> | \
                 textstat count <file> [--json] | textstat longest <file>"
            ),
        ),
    }
}

fn write_result(line: fmt::Arguments<'_>) -> ExitCode {
    let result = writeln!(io::stdout().lock(), "{line}");
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) if error.kind() == ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => write_diagnostic(1, format_args!("error: stdout: {error}")),
    }
}

fn write_diagnostic(status: u8, line: fmt::Arguments<'_>) -> ExitCode {
    let result = writeln!(io::stderr().lock(), "{line}");
    match result {
        Ok(()) => ExitCode::from(status),
        Err(error) if error.kind() == ErrorKind::BrokenPipe => ExitCode::from(status),
        Err(error) => {
            // Try the other stream once in case stderr cannot carry the diagnostic.
            let _ = writeln!(io::stdout().lock(), "error: stderr: {error}");
            ExitCode::FAILURE
        }
    }
}
