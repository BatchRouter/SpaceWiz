use std::io;
use std::path::PathBuf;
use std::process::ExitCode;

use spacewiz::scanner::{ScanHandle, ScanOptions};
use wiz_base::terminal::escape;

mod usage;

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
        Ok(usage::Command::Scan(mut options)) if options.mode == usage::Mode::Legacy => {
            let mut scan = ScanOptions {
                stay_on_filesystem: options.one_filesystem.unwrap_or(true),
                ..Default::default()
            };
            if let Some(threads) = options.threads {
                scan.threads = threads;
            }
            // Parsing leaves exactly one path in this mode.
            summary(options.paths.remove(0), scan)
        }
        Ok(usage::Command::Scan(options)) => match usage::run(options) {
            Ok(code) => code,
            // The reader, such as `head`, has what it wanted.
            Err(error) if error.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("swz: {}", escape(&error.to_string(), &[]));
                ExitCode::FAILURE
            }
        },
        Err(message) => {
            eprintln!("{}\n\n{}", escape(&message, &[]), usage::USAGE);
            ExitCode::FAILURE
        }
    }
}

/// The `key=value` summary of one path.
fn summary(path: PathBuf, options: ScanOptions) -> ExitCode {
    let scan = ScanHandle::start(path.clone(), options);
    scan.wait();
    let progress = scan.progress();
    println!("path={}", escape(&path.to_string_lossy(), &[]));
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
                escape(&error.path.to_string_lossy(), &[]),
                escape(&error.message, &[])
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
        assert_eq!(escape(r"C:\Data\café", &[]), r"C:\Data\café");
        assert_eq!(
            escape("fixture\nline\r\t\u{1b}", &[]),
            r"fixture\nline\r\t\u{1b}"
        );
    }
}
