use glob::Pattern;
use std::ffi::OsString;
use std::path::PathBuf;

pub const USAGE: &str = "\
Usage: swz [OPTIONS] [--] [PATH ...]
       spacewiz-scan [OPTIONS] [--] [PATH ...]

A single PATH without disk-usage options prints the original scan summary.
Use --du or any disk-usage option for per-path usage. New modes default to '.'.

Output:
      --du               Print disk usage for directories
      --json             Print a JSON disk-usage report with sizes in bytes
      --tui              Browse one path in a terminal
  -a, --all              Include files as well as directories
  -d, --max-depth=N      Limit output to N levels below each operand
  -s, --summarize        Show only the total for each operand
  -c, --total            Add a grand total
  -0, --null             End each text result with NUL

Sizes:
      --apparent-size    Count file and link lengths instead of allocated space
  -b, --bytes            Use apparent size in bytes
  -B, --block-size=SIZE  Use blocks of SIZE, rounded up (e.g. 512, K, MiB, GB)
  -h, --human-readable   Show binary units (KiB = 1024 bytes)
      --si               Show decimal units (kB = 1000 bytes)
  -k, -m                 Use 1024- or 1048576-byte blocks

Traversal:
  -x, --one-file-system  Skip other filesystems (crossed by default in du and JSON)
      --cross-filesystems  Include other filesystems (also in original summary and TUI)
  -l, --count-links      Count every hard link
  -P, --no-dereference   Measure symbolic links themselves (default)
  -H, -D, --dereference-args Follow symbolic links given as operands
  -L, --dereference      Follow all symbolic links and detect cycles
      --exclude=GLOB     Skip matching files or directories (repeatable)
      --threads=N        Set scanner threads (1–64) in the original summary

      --help             Show this help
  -V, --version          Show the version";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Legacy,
    Text,
    Json,
    Tui,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Follow {
    #[default]
    None,
    Arguments,
    All,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Units {
    Blocks(u64),
    LabeledBlocks(u64, &'static str),
    HumanBinary,
    HumanDecimal,
}

#[derive(Debug, Default)]
pub struct Options {
    pub mode: Mode,
    pub apparent: bool,
    pub count_links: bool,
    pub one_filesystem: Option<bool>,
    pub all: bool,
    pub summarize: bool,
    pub max_depth: Option<usize>,
    pub total: bool,
    pub null: bool,
    pub units: Option<Units>,
    pub follow: Follow,
    pub exclude: Vec<Pattern>,
    pub threads: Option<usize>,
    pub paths: Vec<PathBuf>,
}

pub enum Command {
    Help,
    Version,
    Scan(Options),
}

impl Options {
    pub fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Command, String> {
        let mut args = args.into_iter().peekable();
        let mut options = Self::default();
        let mut literal = false;
        while let Some(arg) = args.next() {
            if literal || !arg.as_encoded_bytes().starts_with(b"-") || arg == "-" {
                options.paths.push(PathBuf::from(arg));
                continue;
            }

            let flag = arg.to_str().ok_or("Option names must be valid Unicode")?;
            if flag == "--" {
                literal = true;
            } else if let Some(long) = flag.strip_prefix("--") {
                let (name, value) = match long.split_once('=') {
                    Some((name, value)) => (name, Some(value)),
                    None => (long, None),
                };
                if value.is_some()
                    && !matches!(name, "block-size" | "max-depth" | "threads" | "exclude")
                {
                    return Err(format!("Option --{name} does not take a value"));
                }
                let mut value = || {
                    value
                        .map(str::to_owned)
                        .or_else(|| args.next()?.into_string().ok())
                        .ok_or_else(|| format!("Option --{name} requires a value"))
                };
                match name {
                    "help" => return Ok(Command::Help),
                    "version" => return Ok(Command::Version),
                    "json" => options.select_mode(Mode::Json)?,
                    "tui" => options.select_mode(Mode::Tui)?,
                    "cross-filesystems" => options.one_filesystem = Some(false),
                    "threads" => {
                        options.threads = Some(
                            value()?
                                .parse::<usize>()
                                .ok()
                                .filter(|value| (1..=64).contains(value))
                                .ok_or("--threads requires an integer from 1 through 64")?,
                        );
                    }
                    "du" | "apparent-size" | "si" | "exclude" => {
                        options.enable_usage();
                        match name {
                            "apparent-size" => options.apparent = true,
                            "si" => options.units = Some(Units::HumanDecimal),
                            "exclude" => options.exclude.push(
                                Pattern::new(&value()?)
                                    .map_err(|error| format!("Invalid --exclude glob: {error}"))?,
                            ),
                            _ => {}
                        }
                    }
                    _ => {
                        let short = match name {
                            "all" => 'a',
                            "block-size" => 'B',
                            "bytes" => 'b',
                            "count-links" => 'l',
                            "dereference" => 'L',
                            "dereference-args" => 'H',
                            "human-readable" => 'h',
                            "max-depth" => 'd',
                            "no-dereference" => 'P',
                            "null" => '0',
                            "one-file-system" => 'x',
                            "summarize" => 's',
                            "total" => 'c',
                            _ => return Err(format!("Unknown option --{name}")),
                        };
                        let value = if matches!(short, 'B' | 'd') {
                            Some(value()?)
                        } else {
                            None
                        };
                        options.apply_short(short, value)?;
                    }
                }
            } else {
                if flag == "-h"
                    && options.paths.is_empty()
                    && options.mode == Mode::Legacy
                    && args.peek().is_none()
                {
                    return Ok(Command::Help);
                }
                let mut chars = flag[1..].chars();
                while let Some(short) = chars.next() {
                    if short == 'V' {
                        return Ok(Command::Version);
                    }
                    let value = if matches!(short, 'B' | 'd') {
                        let rest = chars.as_str();
                        Some(if rest.is_empty() {
                            args.next()
                                .and_then(|next| next.into_string().ok())
                                .ok_or_else(|| format!("Option -{short} requires a value"))?
                        } else {
                            rest.to_owned()
                        })
                    } else {
                        None
                    };
                    let had_value = value.is_some();
                    options.apply_short(short, value)?;
                    if had_value {
                        break;
                    }
                }
            }
        }

        options.validate()?;
        Ok(Command::Scan(options))
    }

    fn enable_usage(&mut self) {
        if self.mode == Mode::Legacy {
            self.mode = Mode::Text;
        }
    }

    fn select_mode(&mut self, mode: Mode) -> Result<(), String> {
        if matches!(
            (self.mode, mode),
            (Mode::Tui, Mode::Json) | (Mode::Json, Mode::Tui)
        ) {
            return Err("--tui and --json cannot be combined".into());
        }
        self.mode = mode;
        Ok(())
    }

    fn apply_short(&mut self, flag: char, value: Option<String>) -> Result<(), String> {
        self.enable_usage();
        match flag {
            'a' => self.all = true,
            's' => self.summarize = true,
            'b' => {
                self.apparent = true;
                self.units = Some(Units::Blocks(1));
            }
            'B' => self.units = Some(block_units(&value.unwrap())?),
            'd' => {
                self.max_depth = Some(
                    value
                        .unwrap()
                        .parse()
                        .map_err(|_| "--max-depth requires a nonnegative integer")?,
                );
            }
            'c' => self.total = true,
            '0' => self.null = true,
            'h' => self.units = Some(Units::HumanBinary),
            'k' => self.units = Some(Units::Blocks(1024)),
            'm' => self.units = Some(Units::Blocks(1024 * 1024)),
            'x' => self.one_filesystem = Some(true),
            'l' => self.count_links = true,
            'P' => self.follow = Follow::None,
            'H' | 'D' => self.follow = Follow::Arguments,
            'L' => self.follow = Follow::All,
            _ => return Err(format!("Unknown option -{flag}")),
        }
        Ok(())
    }

    fn validate(&mut self) -> Result<(), String> {
        if self.mode == Mode::Legacy {
            return match self.paths.len() {
                1 => Ok(()),
                0 => Err(
                    "A path is required. Try --du or --tui to scan the current directory".into(),
                ),
                _ => {
                    Err("Supply one path per scan, or use --du or --json for multiple paths".into())
                }
            };
        }
        if self.paths.is_empty() {
            self.paths.push(PathBuf::from("."));
        }
        if self.threads.is_some() {
            return Err("--threads is available only in the original scan summary".into());
        }
        if self.null && self.mode != Mode::Text {
            return Err("--null requires text output".into());
        }
        if self.mode == Mode::Tui {
            if self.paths.len() != 1 {
                return Err("--tui requires a single path".into());
            }
            if self.summarize || self.max_depth.is_some() || self.total || self.all {
                return Err("--tui always scans and browses the complete tree".into());
            }
        }
        if self.summarize {
            if self.all || self.max_depth.is_some_and(|depth| depth > 0) {
                return Err(
                    "--summarize cannot be combined with --all or a positive --max-depth".into(),
                );
            }
            self.max_depth = Some(0);
        }
        Ok(())
    }

    pub fn display_units(&self) -> Units {
        if let Some(units) = self.units {
            return units;
        }
        if self.mode == Mode::Tui {
            return Units::HumanBinary;
        }
        for var in ["DU_BLOCK_SIZE", "BLOCK_SIZE", "BLOCKSIZE"] {
            if let Ok(value) = std::env::var(var)
                && let Ok(units) = block_units(&value)
            {
                return units;
            }
        }
        Units::Blocks(if std::env::var_os("POSIXLY_CORRECT").is_some() {
            512
        } else {
            1024
        })
    }

    pub fn on_one_filesystem(&self) -> bool {
        self.one_filesystem.unwrap_or(self.mode == Mode::Tui)
    }
}

fn block_units(value: &str) -> Result<Units, String> {
    match value {
        "human-readable" => return Ok(Units::HumanBinary),
        "si" => return Ok(Units::HumanDecimal),
        _ => {}
    }
    let invalid = || format!("Invalid block size '{value}'");
    let end = value.bytes().take_while(u8::is_ascii_digit).count();
    let (number, suffix) = value.split_at(end);
    let number: u64 = if number.is_empty() {
        1
    } else {
        number.parse().map_err(|_| invalid())?
    };
    let (multiplier, label) = match suffix.as_bytes() {
        b"" if end != 0 => (1, ""),
        [prefix, tail @ ..] => {
            let index = b"KMGTPE"
                .iter()
                .position(|&power| prefix.to_ascii_uppercase() == power)
                .ok_or_else(invalid)?;
            let (base, labels): (u64, _) = match tail {
                b"" => (1024, ["K", "M", "G", "T", "P", "E"]),
                b"iB" => (1024, ["KiB", "MiB", "GiB", "TiB", "PiB", "EiB"]),
                b"B" => (1000, ["kB", "MB", "GB", "TB", "PB", "EB"]),
                _ => return Err(invalid()),
            };
            (base.pow(index as u32 + 1), labels[index])
        }
        _ => return Err(invalid()),
    };
    let size = number
        .checked_mul(multiplier)
        .filter(|&size| size != 0)
        .ok_or_else(invalid)?;
    Ok(if end == 0 {
        Units::LabeledBlocks(size, label)
    } else {
        Units::Blocks(size)
    })
}

pub fn format_size(bytes: u64, units: Units) -> String {
    let (base, suffixes) = match units {
        Units::Blocks(size) => return bytes.div_ceil(size).to_string(),
        Units::LabeledBlocks(size, label) => return format!("{}{label}", bytes.div_ceil(size)),
        Units::HumanBinary => (1024, [' ', 'K', 'M', 'G', 'T', 'P', 'E']),
        Units::HumanDecimal => (1000, [' ', 'k', 'M', 'G', 'T', 'P', 'E']),
    };
    let mut size = 1u128;
    let bytes = u128::from(bytes);
    let mut unit = 0;
    while unit + 1 < suffixes.len() && bytes > (base - 1) * size {
        size *= base;
        unit += 1;
    }
    if unit == 0 {
        return bytes.to_string();
    }
    let tenths = (bytes * 10).div_ceil(size);
    if tenths < 100 {
        format!("{}.{:01}{}", tenths / 10, tenths % 10, suffixes[unit])
    } else {
        format!("{}{}", tenths.div_ceil(10), suffixes[unit])
    }
}
