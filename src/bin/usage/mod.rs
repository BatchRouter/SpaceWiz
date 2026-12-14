mod options;
mod scan;
mod tui;

pub use options::{Command, Mode, Options, USAGE};

use options::format_size;
use scan::{Entry, Problem, ScanReport};
use serde::Serialize;
use std::io::{self, BufWriter, IsTerminal, Write};
use std::process::ExitCode;

#[derive(Serialize)]
struct JsonReport<'a> {
    size_kind: &'static str,
    entries: Vec<Entry>,
    #[serde(skip_serializing_if = "Option::is_none")]
    total_bytes: Option<u64>,
    errors: &'a [Problem],
    error_count: usize,
}

pub fn run(options: Options) -> io::Result<ExitCode> {
    if options.mode == Mode::Tui {
        return tui::run(options);
    }
    let stdout = io::stdout();
    let terminal = stdout.is_terminal();
    let mut output = BufWriter::new(stdout.lock());
    let report = if options.mode == Mode::Json {
        let mut entries = Vec::new();
        let report = scan::scan(
            &options,
            |entry| {
                entries.push(entry);
                Ok(())
            },
            || true,
        )?;
        let json = JsonReport {
            size_kind: if options.apparent {
                "apparent"
            } else {
                "allocated"
            },
            entries,
            total_bytes: options.total.then_some(report.total_bytes),
            errors: &report.errors,
            error_count: report.errors.len(),
        };
        serde_json::to_writer(&mut output, &json)?;
        writeln!(output)?;
        report
    } else {
        write_text(&options, &mut output, terminal)?
    };
    output.flush()?;
    for error in &report.errors {
        eprintln!(
            "swz: {}: {}",
            super::terminal_text(&error.path.to_string_lossy()),
            super::terminal_text(&error.message),
        );
    }
    Ok(if report.errors.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(2)
    })
}

fn write_text(
    options: &Options,
    output: &mut impl Write,
    terminal: bool,
) -> io::Result<ScanReport> {
    let units = options.display_units();
    let end = if options.null { b"\0" } else { b"\n" };
    let report = scan::scan(
        options,
        |entry| {
            write!(output, "{}\t", format_size(entry.bytes, units))?;
            let path = entry.path.as_os_str();
            if terminal && !options.null {
                write!(output, "{}", super::terminal_text(&path.to_string_lossy()))?;
            } else {
                // NUL-delimited output can round-trip arbitrary Unix file names.
                #[cfg(unix)]
                output.write_all(path.as_encoded_bytes())?;
                #[cfg(not(unix))]
                output.write_all(path.to_string_lossy().as_bytes())?;
            }
            output.write_all(end)
        },
        || true,
    )?;
    if options.total {
        write!(output, "{}\ttotal", format_size(report.total_bytes, units))?;
        output.write_all(end)?;
    }
    Ok(report)
}
