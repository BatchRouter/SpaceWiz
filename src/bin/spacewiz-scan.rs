use std::io;
use std::path::PathBuf;
use std::process::ExitCode;

use spacewiz::scanner::{ScanHandle, ScanOptions};

mod usage;

fn terminal_text(value: &str) -> String {
    let mut text = String::new();
    for ch in value.chars() {
        if ch.is_control()
            || matches!(ch, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{2028}' | '\u{2029}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        {
            text.extend(ch.escape_default());
        } else {
            text.push(ch);
        }
    }
    text
}

fn main() -> ExitCode {
    match usage::Options::parse(std::env::args_os().skip(1)) {
        Ok(usage::Command::Help) => {
            println!("{}", usage::USAGE);
            ExitCode::SUCCESS
        }
        Ok(usage::Command::Version) => {
            println!("spacewiz-scan {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Ok(usage::Command::Scan(options)) if options.mode == usage::Mode::Legacy => {
            let stay_on_filesystem = options.one_filesystem.unwrap_or(true);
            let threads = options
                .threads
                .unwrap_or_else(|| ScanOptions::default().threads);
            legacy(
                options.paths.into_iter().next().unwrap(),
                ScanOptions {
                    stay_on_filesystem,
                    threads,
                },
            )
        }
        Ok(usage::Command::Scan(options)) => match usage::run(options) {
            Ok(code) => code,
            Err(error) if error.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("swz: {}", terminal_text(&error.to_string()));
                ExitCode::FAILURE
            }
        },
        Err(message) => {
            eprintln!("{}\n\n{}", terminal_text(&message), usage::USAGE);
            ExitCode::FAILURE
        }
    }
}

fn legacy(path: PathBuf, options: ScanOptions) -> ExitCode {
    let scan = ScanHandle::start(path.clone(), options);
    scan.wait();
    let progress = scan.progress();
    println!("path={}", terminal_text(&path.to_string_lossy()));
    println!("apparent_bytes={}", progress.bytes);
    println!("files={}", progress.files);
    println!("directories={}", progress.directories);
    println!("links_skipped={}", progress.links);
    println!("mounts_skipped={}", progress.mounts);
    println!("errors={}", progress.errors);
    if let Some(first) = progress.first_results {
        println!("first_results_ms={:.3}", first.as_secs_f64() * 1000.0);
    }
    println!("elapsed_ms={:.3}", progress.elapsed.as_secs_f64() * 1000.0);
    if progress.errors > 0 {
        let tree = scan.tree.read().unwrap_or_else(|error| error.into_inner());
        for error in &tree.errors {
            eprintln!(
                "{} – {}",
                terminal_text(&error.path.to_string_lossy()),
                terminal_text(&error.message)
            );
        }
    }
    if progress.cancelled || progress.errors > 0 {
        ExitCode::from(2)
    } else {
        ExitCode::SUCCESS
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_paths_stay_readable_and_diagnostics_stay_on_one_line() {
        assert_eq!(terminal_text(r"C:\Data\café"), r"C:\Data\café");
        assert_eq!(
            terminal_text("fixture\nline\r\t\u{1b}"),
            r"fixture\nline\r\t\u{1b}"
        );
    }
}
