use super::options::{Options, Units, format_size};
use super::scan::{self, Entry, Kind, ScanReport};
use crossterm::cursor::{Hide, MoveTo, Show};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::style::{Attribute, Color, Print, ResetColor, SetAttribute, SetForegroundColor};
use crossterm::terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::{execute, queue};
use std::io::{self, BufWriter, IsTerminal, Write};
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, TryRecvError};
use std::time::Duration;
use unicode_width::UnicodeWidthChar;
use wiz_base::terminal::escape;

const STATUS_KEYS: &str = "↑↓ Navigate   Enter Open   ← Back   S Sort   / Filter   ? Help   Q Quit";

pub fn run(options: Options) -> io::Result<ExitCode> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err(io::Error::other("--tui requires an interactive terminal"));
    }
    let path = escape(&options.paths[0].to_string_lossy(), &[]).into_owned();
    let units = options.display_units();
    let size_kind = if options.apparent {
        "Apparent size"
    } else {
        "Allocated space"
    };
    let scanned = Arc::new(AtomicU64::new(0));
    let progress = Arc::clone(&scanned);
    let (sender, receiver) = mpsc::channel();
    let _screen = Screen::enter()?;
    std::thread::Builder::new()
        .name("swz-scan".into())
        .spawn(move || {
            let mut tree = Tree::default();
            let result = scan::scan(
                &options,
                |entry| {
                    tree.insert(entry);
                    Ok(())
                },
                || {
                    progress.fetch_add(1, Ordering::Relaxed);
                    true
                },
            );
            let _ = sender.send(result.map(|report| Browser::new(tree, report)));
        })?;

    let mut output = BufWriter::new(io::stdout().lock());
    let mut browser = None;
    let mut redraw = true;
    loop {
        if browser.is_none() {
            match receiver.try_recv() {
                Ok(result) => {
                    browser = Some(result?);
                    redraw = true;
                }
                Err(TryRecvError::Disconnected) => return Err(io::Error::other("scan failed")),
                Err(TryRecvError::Empty) => {}
            }
        }
        let (width, height) = terminal::size()?;
        if let Some(view) = &mut browser {
            view.keep_visible(rows_on_screen(height));
            if redraw {
                view.draw(&mut output, width, height, &path, units, size_kind)?;
            }
        } else {
            queue!(output, Clear(ClearType::All))?;
            line(&mut output, width, 0, "SpaceWiz", Color::Cyan)?;
            if height > 2 {
                line(&mut output, width, 1, &path, Color::Reset)?;
                let status = format!(
                    "Scanning… {} entries checked",
                    scanned.load(Ordering::Relaxed)
                );
                line(&mut output, width, 2, &status, Color::Reset)?;
            }
            if height > 3 {
                line(&mut output, width, height - 1, "Q Quit", Color::DarkCyan)?;
            }
        }
        output.flush()?;
        redraw = false;

        if !event::poll(Duration::from_millis(100))? {
            continue;
        }
        let input = event::read()?;
        redraw = match input {
            Event::Resize(..) => true,
            Event::Key(key) if key.kind != KeyEventKind::Release => {
                if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
                    return Ok(ExitCode::from(130));
                }
                let quit = match &mut browser {
                    Some(view) => view.key(key, rows_on_screen(height)),
                    None => matches!(key.code, KeyCode::Char('q' | 'Q') | KeyCode::Esc),
                };
                if quit {
                    return Ok(
                        if browser.is_some_and(|view| !view.report.errors.is_empty()) {
                            ExitCode::from(2)
                        } else {
                            ExitCode::SUCCESS
                        },
                    );
                }
                true
            }
            _ => false,
        };
    }
}

struct Screen;

impl Screen {
    fn enter() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        let screen = Self;
        execute!(io::stdout(), EnterAlternateScreen, Hide)?;
        Ok(screen)
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        let _ = execute!(
            io::stdout(),
            ResetColor,
            SetAttribute(Attribute::Reset),
            Show,
            LeaveAlternateScreen
        );
        let _ = terminal::disable_raw_mode();
    }
}

struct Node {
    entry: Entry,
    parent: Option<usize>,
    children: Vec<usize>,
}

#[derive(Default)]
struct Tree {
    nodes: Vec<Node>,
    pending: Vec<usize>,
}

impl Tree {
    fn insert(&mut self, entry: Entry) {
        let index = self.nodes.len();
        let cut = self
            .pending
            .partition_point(|&child| self.nodes[child].entry.depth <= entry.depth);
        let children = self.pending.split_off(cut);
        for &child in &children {
            self.nodes[child].parent = Some(index);
        }
        self.nodes.push(Node {
            entry,
            parent: None,
            children,
        });
        self.pending.push(index);
    }
}

#[derive(Clone, Copy)]
enum Sort {
    Size,
    Name,
}

struct Browser {
    tree: Tree,
    report: ScanReport,
    current: Option<usize>,
    visible: Vec<usize>,
    selection: usize,
    offset: usize,
    sort: Sort,
    filter: String,
    editing_filter: Option<String>,
    help: bool,
    errors: bool,
}

impl Browser {
    fn new(tree: Tree, report: ScanReport) -> Self {
        let current = tree.pending.last().copied();
        let mut view = Self {
            tree,
            report,
            current,
            visible: Vec::new(),
            selection: 0,
            offset: 0,
            sort: Sort::Size,
            filter: String::new(),
            editing_filter: None,
            help: false,
            errors: false,
        };
        view.refresh();
        view
    }

    fn refresh(&mut self) {
        self.visible.clear();
        let Some(current) = self.current else { return };
        let term = self.filter.to_lowercase();
        self.visible.extend(
            self.tree.nodes[current]
                .children
                .iter()
                .copied()
                .filter(|&child| {
                    term.is_empty()
                        || file_name(&self.tree.nodes[child].entry.path)
                            .to_lowercase()
                            .contains(&term)
                }),
        );
        self.visible.sort_unstable_by(|&left, &right| {
            let left = &self.tree.nodes[left].entry;
            let right = &self.tree.nodes[right].entry;
            let name_order = || left.path.file_name().cmp(&right.path.file_name());
            match self.sort {
                Sort::Size => right.bytes.cmp(&left.bytes).then_with(name_order),
                Sort::Name => name_order(),
            }
        });
        self.selection = 0;
        self.offset = 0;
    }

    fn keep_visible(&mut self, rows: usize) {
        if self.selection < self.offset {
            self.offset = self.selection;
        } else if self.selection >= self.offset.saturating_add(rows) {
            self.offset = self.selection.saturating_add(1).saturating_sub(rows);
        }
        self.offset = self.offset.min(self.visible.len().saturating_sub(rows));
    }

    fn key(&mut self, key: KeyEvent, rows: usize) -> bool {
        if self.help || self.errors {
            self.help = false;
            self.errors = false;
            return false;
        }
        if self.editing_filter.is_some() {
            match key.code {
                KeyCode::Esc => {
                    self.filter = self.editing_filter.take().unwrap();
                    self.refresh();
                }
                KeyCode::Enter => self.editing_filter = None,
                KeyCode::Backspace => {
                    self.filter.pop();
                    self.refresh();
                }
                KeyCode::Char(ch)
                    if !key
                        .modifiers
                        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
                {
                    self.filter.push(ch);
                    self.refresh();
                }
                _ => {}
            }
            return false;
        }
        let end = self.visible.len().saturating_sub(1);
        match key.code {
            KeyCode::Char('q' | 'Q') | KeyCode::Esc => return true,
            KeyCode::Char('?') | KeyCode::F(1) => self.help = true,
            KeyCode::Char('e' | 'E') if !self.report.errors.is_empty() => self.errors = true,
            KeyCode::Char('s' | 'S') => {
                let selected = self.visible.get(self.selection).copied();
                self.sort = match self.sort {
                    Sort::Size => Sort::Name,
                    Sort::Name => Sort::Size,
                };
                self.refresh();
                self.select(selected);
            }
            KeyCode::Char('/') => self.editing_filter = Some(self.filter.clone()),
            KeyCode::Up | KeyCode::Char('k') => self.selection = self.selection.saturating_sub(1),
            KeyCode::Down | KeyCode::Char('j') => self.selection = (self.selection + 1).min(end),
            KeyCode::PageUp => self.selection = self.selection.saturating_sub(rows),
            KeyCode::PageDown => self.selection = self.selection.saturating_add(rows).min(end),
            KeyCode::Home => self.selection = 0,
            KeyCode::End => self.selection = end,
            KeyCode::Enter | KeyCode::Right | KeyCode::Char('l') => {
                if let Some(&next) = self.visible.get(self.selection)
                    && self.tree.nodes[next].entry.kind == Kind::Directory
                {
                    self.current = Some(next);
                    self.filter.clear();
                    self.refresh();
                }
            }
            KeyCode::Left | KeyCode::Backspace | KeyCode::Char('h') => {
                let child = self.current;
                if let Some(parent) = child.and_then(|id| self.tree.nodes[id].parent) {
                    self.current = Some(parent);
                    self.filter.clear();
                    self.refresh();
                    self.select(child);
                }
            }
            _ => {}
        }
        false
    }

    fn select(&mut self, node: Option<usize>) {
        if let Some(node) = node
            && let Some(index) = self.visible.iter().position(|&id| id == node)
        {
            self.selection = index;
        }
    }

    fn draw(
        &self,
        output: &mut impl Write,
        width: u16,
        height: u16,
        path: &str,
        units: Units,
        size_kind: &str,
    ) -> io::Result<()> {
        queue!(output, Clear(ClearType::All))?;
        let current = self.current.map(|id| &self.tree.nodes[id].entry);
        let title = match current {
            Some(entry) => format!(
                "SpaceWiz  {}  {}",
                size_kind,
                format_size(entry.bytes, units)
            ),
            None => format!("SpaceWiz  {size_kind}"),
        };
        line(output, width, 0, &title, Color::Cyan)?;
        if height <= 3 {
            return Ok(());
        }
        let label = current.map_or_else(
            || path.to_owned(),
            |entry| escape(&entry.path.to_string_lossy(), &[]).into_owned(),
        );
        line(output, width, 1, &label, Color::Reset)?;

        if self.help {
            self.help_screen(output, width, height)
        } else if self.errors {
            self.error_screen(output, width, height)
        } else {
            self.list(output, width, height, current, units)
        }
    }

    fn list(
        &self,
        output: &mut impl Write,
        width: u16,
        height: u16,
        current: Option<&Entry>,
        units: Units,
    ) -> io::Result<()> {
        let sort = match self.sort {
            Sort::Size => "Size",
            Sort::Name => "Name",
        };
        let note = if self.editing_filter.is_some() {
            format!(
                "Filter: {}_   Enter Apply   Esc Cancel",
                escape(&self.filter, &[])
            )
        } else if !self.filter.is_empty() {
            format!("Sorted by {sort}   Filter: {}", escape(&self.filter, &[]))
        } else if self.report.errors.is_empty() {
            format!("Sorted by {sort}")
        } else {
            format!(
                "Sorted by {sort}   {} scan errors · E Details",
                self.report.errors.len()
            )
        };
        line(output, width, 2, &note, Color::DarkCyan)?;
        let rows = rows_on_screen(height);
        for (row, &index) in self.visible.iter().skip(self.offset).take(rows).enumerate() {
            let entry = &self.tree.nodes[index].entry;
            let selected = self.offset + row == self.selection;
            let marker = if selected { '›' } else { ' ' };
            let name = file_name(&entry.path);
            let name = escape(&name, &[]);
            let suffix = match entry.kind {
                Kind::Directory => "/",
                Kind::Symlink => "@",
                _ => "",
            };
            let size = format_size(entry.bytes, units);
            let text = if width >= 32 {
                let total = current.map_or(0, |parent| parent.bytes);
                let fraction = if total == 0 {
                    0.0
                } else {
                    entry.bytes as f64 / total as f64
                };
                format!(
                    "{marker} {size:>7} {:>5.1}%  {name}{suffix}",
                    fraction * 100.0
                )
            } else {
                format!("{marker} {size}  {name}{suffix}")
            };
            let color = match entry.kind {
                Kind::Directory => Color::Cyan,
                _ => Color::Reset,
            };
            if selected {
                queue!(output, SetAttribute(Attribute::Reverse))?;
            }
            line(output, width, 3 + row as u16, &text, color)?;
            if selected {
                queue!(output, SetAttribute(Attribute::NoReverse))?;
            }
        }
        if self.visible.is_empty() && rows > 0 {
            let empty = match current {
                Some(entry) if entry.kind != Kind::Directory => "This path is a file or link.",
                _ if !self.filter.is_empty() => "No matching entries.",
                _ => "No entries to display.",
            };
            line(output, width, 3, empty, Color::Reset)?;
        }
        let status = if width < 70 {
            "↑↓ Move  Enter Open  ? Help  Q Quit"
        } else {
            STATUS_KEYS
        };
        line(output, width, height - 1, status, Color::DarkCyan)
    }

    fn help_screen(&self, output: &mut impl Write, width: u16, height: u16) -> io::Result<()> {
        for (row, text) in [
            "Keyboard shortcuts",
            "↑ ↓ / J K    Move selection",
            "PgUp/PgDn   Move one page",
            "Home/End    First or last row",
            "Enter / →   Open directory",
            "← / Backspace   Parent directory",
            "S   Switch sort between size and name",
            "/   Filter names in this directory",
            "E   Show scan errors",
            "Q   Quit",
        ]
        .into_iter()
        .enumerate()
        .take(usize::from(height - 3))
        {
            line(output, width, 2 + row as u16, text, Color::Reset)?;
        }
        line(
            output,
            width,
            height - 1,
            "Any key returns to the list",
            Color::DarkCyan,
        )
    }

    fn error_screen(&self, output: &mut impl Write, width: u16, height: u16) -> io::Result<()> {
        let rows = rows_on_screen(height);
        let note = format!(
            "Showing {} of {} scan errors",
            rows.min(self.report.errors.len()),
            self.report.errors.len()
        );
        line(output, width, 2, &note, Color::Yellow)?;
        for (index, error) in self.report.errors.iter().take(rows).enumerate() {
            let text = format!("{} · {}", error.path.display(), error.message);
            line(
                output,
                width,
                3 + index as u16,
                &escape(&text, &[]),
                Color::Reset,
            )?;
        }
        line(
            output,
            width,
            height - 1,
            "Any key returns to the list",
            Color::DarkCyan,
        )
    }
}

fn file_name(path: &Path) -> std::borrow::Cow<'_, str> {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
}

fn rows_on_screen(height: u16) -> usize {
    usize::from(height.saturating_sub(4))
}

fn line(output: &mut impl Write, width: u16, row: u16, text: &str, color: Color) -> io::Result<()> {
    // Leave the last cell empty to avoid terminals wrapping at the right edge.
    let mut remaining = usize::from(width.saturating_sub(1));
    let mut end = 0;
    for (index, ch) in text.char_indices() {
        let cells = ch.width().unwrap_or(0);
        if cells > remaining {
            break;
        }
        remaining -= cells;
        end = index + ch.len_utf8();
    }
    queue!(
        output,
        MoveTo(0, row),
        SetForegroundColor(color),
        Print(&text[..end]),
        ResetColor
    )
}
