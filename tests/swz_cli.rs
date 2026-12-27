use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        loop {
            let path = std::env::temp_dir().join(format!(
                "swz-test-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed),
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(error) => panic!("create fixture: {error}"),
            }
        }
    }

    fn swz(&self, args: &[&str]) -> Output {
        self.run(env!("CARGO_BIN_EXE_swz"), args)
    }

    fn run(&self, binary: &str, args: &[&str]) -> Output {
        Command::new(binary)
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn stdout(output: &Output) -> &str {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    std::str::from_utf8(&output.stdout).unwrap()
}

#[test]
fn legacy_summary_matches_across_aliases() {
    let fixture = Fixture::new();
    fs::write(fixture.0.join("file"), b"small file").unwrap();
    let alias = fixture.swz(&["--threads=1", "."]);
    let original = fixture.run(env!("CARGO_BIN_EXE_spacewiz-scan"), &["."]);
    for expected in ["path=.", "apparent_bytes=10", "files=1", "errors=0"] {
        assert!(stdout(&alias).lines().any(|line| line == expected));
        assert!(stdout(&original).lines().any(|line| line == expected));
    }
}

#[test]
fn depth_limits_output_and_excludes_prune_size() {
    let fixture = Fixture::new();
    fs::create_dir_all(fixture.0.join("tree/child")).unwrap();
    fs::create_dir_all(fixture.0.join("tree/cache")).unwrap();
    fs::write(fixture.0.join("tree/child/a"), b"123").unwrap();
    fs::write(fixture.0.join("tree/cache/large"), vec![0u8; 100]).unwrap();
    fs::write(fixture.0.join("tree/b.tmp"), b"12345").unwrap();
    fs::write(fixture.0.join("tree/small"), b"1234").unwrap();
    let output = fixture.swz(&[
        "-abd1",
        "--exclude=cache",
        "--exclude=tree/*.tmp",
        "--total",
        "tree",
    ]);
    let result = stdout(&output).lines().collect::<Vec<_>>();
    let child = PathBuf::from("tree").join("child");
    let small = PathBuf::from("tree").join("small");
    assert_eq!(result.len(), 4);
    assert!(result.contains(&format!("3\t{}", child.display()).as_str()));
    assert!(result.contains(&format!("4\t{}", small.display()).as_str()));
    assert_eq!(&result[2..], ["7\ttree", "7\ttotal"]);
    assert_eq!(stdout(&fixture.swz(&["-sbh", "tree"])), "112\ttree\n");
    assert_eq!(stdout(&fixture.swz(&["-sbB2", "tree"])), "56\ttree\n");
}

#[test]
fn hard_links_are_counted_once_unless_requested() {
    let fixture = Fixture::new();
    fs::write(fixture.0.join("source"), b"abc").unwrap();
    fs::hard_link(fixture.0.join("source"), fixture.0.join("alias")).unwrap();
    assert_eq!(stdout(&fixture.swz(&["-bs", "."])), "3\t.\n");
    assert_eq!(stdout(&fixture.swz(&["-bsl", "."])), "6\t.\n");
    assert_eq!(
        stdout(&fixture.swz(&["-bc", "source", "alias"])),
        "3\tsource\n3\ttotal\n"
    );
}

#[test]
fn json_includes_partial_results_and_raw_byte_sizes() {
    let fixture = Fixture::new();
    fs::write(fixture.0.join("file"), b"abc").unwrap();
    let output = fixture.swz(&[
        "--json",
        "--apparent-size",
        "--max-depth=0",
        "--total",
        "file",
        "missing",
    ]);
    assert_eq!(output.status.code(), Some(2));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["size_kind"], "apparent");
    assert_eq!(report["entries"][0]["kind"], "file");
    assert_eq!(report["entries"][0]["bytes"], 3);
    assert_eq!(report["entries"][0]["depth"], 0);
    assert_eq!(report["entries"][0]["path"], "file");
    assert_eq!(report["total_bytes"], 3);
    assert_eq!(report["error_count"], 1);
    assert_eq!(report["errors"][0]["path"], "missing");
}

#[test]
fn rejects_conflicting_options_and_redirected_tui() {
    let fixture = Fixture::new();
    for args in &[&["--json", "--tui"][..], &["-ad1s", "."], &["--tui", "."]] {
        let output = fixture.swz(args);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
    }
}

#[cfg(unix)]
#[test]
fn symlink_modes_keep_operand_labels_and_detect_cycles() {
    use std::os::unix::fs::symlink;
    let fixture = Fixture::new();
    fs::create_dir(fixture.0.join("target")).unwrap();
    fs::write(fixture.0.join("target/file"), b"1234").unwrap();
    symlink("target", fixture.0.join("link")).unwrap();
    assert_eq!(stdout(&fixture.swz(&["-ab", "link"])), "6\tlink\n");
    assert_eq!(
        stdout(&fixture.swz(&["-aHb", "link"])),
        "4\tlink/file\n4\tlink\n"
    );
    symlink("..", fixture.0.join("target/loop")).unwrap();
    let output = fixture.swz(&["--json", "-L", "target"]);
    assert_eq!(output.status.code(), Some(2));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(
        report["errors"][0]["message"]
            .as_str()
            .unwrap()
            .contains("loop")
    );
}

#[cfg(unix)]
#[test]
fn nul_records_preserve_newlines_in_file_names() {
    let fixture = Fixture::new();
    fs::write(fixture.0.join("one\ntwo"), b"abc").unwrap();
    let output = fixture.swz(&["-ab0", "."]);
    assert!(output.status.success());
    assert_eq!(output.stdout, b"3\t./one\ntwo\x003\t.\x00");
}

// APFS rejects invalid UTF-8 before the scanner can see the directory entry.
#[cfg(all(unix, not(target_os = "macos")))]
#[test]
fn nul_records_preserve_non_unicode_file_names() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let fixture = Fixture::new();
    let filename = OsStr::from_bytes(b"one\n\xff");
    fs::write(fixture.0.join(filename), b"abc").unwrap();
    let output = fixture.swz(&["-ab0", "."]);
    assert!(output.status.success());
    assert_eq!(output.stdout, b"3\t./one\n\xff\x003\t.\x00");
}

#[cfg(unix)]
#[test]
fn allocation_uses_reported_blocks_and_apparent_size_uses_file_length() {
    use std::os::unix::fs::MetadataExt;
    let fixture = Fixture::new();
    let path = fixture.0.join("sparse");
    let file = fs::File::create(&path).unwrap();
    file.set_len(8 * 1024 * 1024).unwrap();
    let allocated = fs::metadata(path).unwrap().blocks() * 512;
    assert_eq!(
        stdout(&fixture.swz(&["-B1", "sparse"])),
        format!("{allocated}\tsparse\n")
    );
    assert_eq!(stdout(&fixture.swz(&["-b", "sparse"])), "8388608\tsparse\n");
}

#[test]
fn explicit_block_size_distinguishes_named_and_numeric_units() {
    let fixture = Fixture::new();
    fs::write(fixture.0.join("file"), vec![0u8; 1001]).unwrap();
    assert_eq!(stdout(&fixture.swz(&["-bBKiB", "file"])), "1KiB\tfile\n");
    assert_eq!(stdout(&fixture.swz(&["-bBKB", "file"])), "2kB\tfile\n");
    assert_eq!(stdout(&fixture.swz(&["-bB1KB", "file"])), "2\tfile\n");
}

#[test]
fn json_writes_what_a_terminal_would_act_on_as_escapes() {
    let fixture = Fixture::new();
    // Names every system allows: DEL, a C1 control and a mark of direction.
    let name = "a\u{7f}b\u{9b}c\u{202e}d";
    fs::write(fixture.0.join(name), b"abc").unwrap();
    let output = fixture.swz(&["--json", "-ab", "."]);
    let text = stdout(&output);
    assert!(!text.contains(['\u{7f}', '\u{9b}']));
    let report: Value = serde_json::from_str(text).unwrap();
    let path = PathBuf::from(".").join(name);
    assert_eq!(report["entries"][0]["path"], path.to_str().unwrap());
}

#[test]
fn a_lone_h_is_help_and_with_a_path_it_means_human_sizes() {
    let fixture = Fixture::new();
    fs::write(fixture.0.join("file"), b"abc").unwrap();
    assert!(stdout(&fixture.swz(&["-h"])).starts_with("Usage: swz"));
    assert!(stdout(&fixture.swz(&["--apparent-size", "-h", "file"])).ends_with("\tfile\n"));
}
