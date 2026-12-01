use std::{
    env,
    ffi::OsStr,
    fs,
    path::PathBuf,
    process::{self, Command, Output},
    time::{SystemTime, UNIX_EPOCH},
};

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new(case: &str) -> Self {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock is after the epoch")
            .as_nanos();
        let path = env::temp_dir().join(format!("textstat-{case}-{}-{timestamp}", process::id()));
        fs::create_dir(&path).expect("create test directory");
        Self(path)
    }

    fn write_input(&self, text: &str) {
        fs::write(self.0.join("f"), text).expect("write input file");
    }

    fn command(&self, args: &[impl AsRef<OsStr>]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_textstat"));
        command.current_dir(&self.0).args(args);
        command
    }

    fn run(&self, args: &[impl AsRef<OsStr>]) -> Output {
        self.command(args).output().expect("textstat runs")
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn assert_success(output: Output, expected_stdout: &[u8]) {
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(output.stdout, expected_stdout);
    assert!(output.stderr.is_empty());
}

// acceptance: #21 A1
#[test]
fn longest_uses_unicode_whitespace_and_scalar_lengths() {
    let directory = TestDirectory::new("unicode");
    directory.write_input("猫猫猫\u{2003}Pear! fig");
    assert_success(directory.run(&["longest", "f"]), b"Pear!\n");
}

#[cfg(unix)]
// acceptance: #27 A1
#[test]
fn longest_exits_quietly_when_its_pipe_reader_closes() {
    use std::{io::Read, process::Stdio};

    let directory = TestDirectory::new("broken-pipe");
    fs::write(
        directory.0.join("long.txt"),
        format!("short {}\n", "x".repeat(200_000)),
    )
    .expect("write long input file");
    let mut child = Command::new(env!("CARGO_BIN_EXE_textstat"))
        .current_dir(&directory.0)
        .args(["longest", "long.txt"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn textstat");
    let mut reader = child.stdout.take().expect("get stdout pipe");
    let mut prefix = [0; 20];
    reader
        .read_exact(&mut prefix)
        .expect("read the word prefix");
    drop(reader);
    let early_close = child.wait_with_output().expect("wait for textstat");

    directory.write_input("猫猫猫\u{2003}Pear! fig");
    let (reader, writer) = std::io::pipe().expect("create stdout pipe");
    drop(reader);
    let already_closed = Command::new(env!("CARGO_BIN_EXE_textstat"))
        .current_dir(&directory.0)
        .args(["longest", "f"])
        .stdout(writer)
        .output()
        .expect("textstat runs with a closed pipe reader");

    assert_eq!(prefix, [b'x'; 20]);
    assert_success(early_close, b"");
    assert_success(already_closed, b"");
}

#[cfg(target_os = "linux")]
// acceptance: #29 A1
#[test]
fn cli_handles_broken_pipes_and_full_output_streams() {
    use std::{fs::OpenOptions, io::Read, process::Stdio};

    let directory = TestDirectory::new("output-errors");
    fs::write(directory.0.join("small"), b"one two\n").expect("write count input");
    directory.write_input("猫猫猫\u{2003}Pear! fig");
    let full = || {
        OpenOptions::new()
            .write(true)
            .open("/dev/full")
            .expect("open /dev/full")
    };

    for args in [
        &["count", "small"][..],
        &["count", "small", "--json"],
        &["--version"],
        &["greet", "Ada"],
        &["longest", "f"],
    ] {
        let (reader, writer) = std::io::pipe().expect("create stdout pipe");
        drop(reader);
        let closed = directory
            .command(args)
            .stdout(writer)
            .output()
            .expect("run textstat with a closed stdout reader");
        assert_eq!(closed.status.code(), Some(0), "{args:?}: {closed:?}");
        assert!(closed.stderr.is_empty(), "{args:?}: {closed:?}");

        let output = directory
            .command(args)
            .stdout(full())
            .output()
            .expect("run textstat with full stdout");
        assert_eq!(output.status.code(), Some(1), "{args:?}: {output:?}");
        assert_eq!(
            output.stderr, b"error: stdout: No space left on device (os error 28)\n",
            "{args:?}"
        );
    }

    let mut greeting = directory
        .command(&["greet", &"A".repeat(70_000)])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn long greeting");
    let mut reader = greeting.stdout.take().expect("get stdout reader");
    let mut prefix = [0; 20];
    reader
        .read_exact(&mut prefix)
        .expect("read greeting prefix");
    drop(reader);
    assert_eq!(&prefix, b"Hello, AAAAAAAAAAAAA");
    assert_success(greeting.wait_with_output().expect("wait for textstat"), b"");

    for (args, status) in [(&["longest"][..], 2), (&["longest", "missing.txt"][..], 1)] {
        let (reader, writer) = std::io::pipe().expect("create stderr pipe");
        drop(reader);
        let closed = directory
            .command(args)
            .stderr(writer)
            .output()
            .expect("run textstat with a closed stderr reader");
        assert_eq!(closed.status.code(), Some(status), "{args:?}: {closed:?}");
        assert!(closed.stdout.is_empty(), "{args:?}: {closed:?}");

        let output = directory
            .command(args)
            .stderr(full())
            .output()
            .expect("run textstat with full stderr");
        assert_eq!(output.status.code(), Some(1), "{args:?}: {output:?}");
        assert_eq!(
            output.stdout, b"error: stderr: No space left on device (os error 28)\n",
            "{args:?}"
        );
    }

    let both_full = directory
        .command(&["greet", "Ada"])
        .stdout(full())
        .stderr(full())
        .status()
        .expect("run textstat with both streams full");
    assert_eq!(both_full.code(), Some(1));
}

// acceptance: #21 A2
#[test]
fn longest_keeps_the_first_word_across_lines_when_lengths_tie() {
    let directory = TestDirectory::new("tie");
    directory.write_input("a plum\npear");
    assert_success(directory.run(&["longest", "f"]), b"plum\n");
}

// acceptance: #21 A3
#[test]
fn longest_prints_one_lf_for_files_without_words() {
    let directory = TestDirectory::new("empty");
    for input in ["", " \t\n"] {
        directory.write_input(input);
        assert_success(directory.run(&["longest", "f"]), b"\n");
    }
}

// acceptance: #21 A4
#[test]
fn count_keeps_its_exact_plain_text_and_json_output() {
    let directory = TestDirectory::new("count");
    directory.write_input("one two\n");
    assert_success(directory.run(&["count", "f"]), b"lines=1 words=2 chars=8\n");
    assert_success(
        directory.run(&["count", "f", "--json"]),
        b"{\"lines\":1,\"words\":2,\"chars\":8}\n",
    );
}

// acceptance: #21 A5
#[test]
fn longest_distinguishes_missing_arguments_from_a_missing_file() {
    let directory = TestDirectory::new("errors");

    let usage = directory.run(&["longest"]);
    assert_eq!(usage.status.code(), Some(2));
    assert!(usage.stdout.is_empty());
    assert_eq!(usage.stderr, b"usage: textstat longest <file>\n");

    let missing = directory.run(&["longest", "missing.txt"]);
    assert_eq!(missing.status.code(), Some(1));
    assert!(missing.stdout.is_empty());
    assert!(missing.stderr.starts_with(b"error: missing.txt:"));
}

#[cfg(unix)]
// acceptance: #24 A1
#[test]
fn file_commands_report_a_non_utf8_filename_without_panicking() {
    use std::os::unix::ffi::OsStrExt;

    let directory = TestDirectory::new("non-utf8-filename");
    let filename = OsStr::from_bytes(b"bad\xff.txt");
    fs::write(directory.0.join(filename), b"hello worldish\n").expect("write input file");

    for command in ["longest", "count"] {
        let output = directory.run(&[OsStr::new(command), filename]);
        assert_eq!(output.status.code(), Some(2), "{command}: {output:?}");
        assert!(output.stdout.is_empty(), "{command}: {output:?}");
        assert_eq!(output.stderr, b"error: arguments must be valid UTF-8\n");
    }
}

// acceptance: #23 A1
#[test]
fn general_usage_lists_longest_for_bare_invocation_and_help() {
    let directory = TestDirectory::new("general-usage");
    for args in [&[][..], &["--help"][..]] {
        let usage = directory.run(args);
        assert_eq!(usage.status.code(), Some(2), "args: {args:?}");
        assert!(usage.stdout.is_empty(), "args: {args:?}");
        assert_eq!(
            String::from_utf8_lossy(&usage.stderr),
            "usage: textstat --version | textstat greet <name> | \
             textstat count <file> [--json] | textstat longest <file>\n",
            "args: {args:?}"
        );
    }
}
