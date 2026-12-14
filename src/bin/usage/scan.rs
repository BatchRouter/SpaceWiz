use super::options::{Follow, Mode, Options};
use serde::Serialize;
use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use walkdir::{DirEntry, WalkDir};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Directory,
    File,
    Symlink,
    Other,
}

#[derive(Debug, Serialize)]
pub struct Entry {
    #[serde(serialize_with = "serialize_path")]
    pub path: PathBuf,
    pub kind: Kind,
    pub depth: usize,
    pub bytes: u64,
}

#[derive(Debug, Serialize)]
pub struct Problem {
    #[serde(serialize_with = "serialize_path")]
    pub path: PathBuf,
    pub message: String,
}

fn serialize_path<S: serde::Serializer>(path: &Path, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&path.to_string_lossy())
}

#[derive(Default)]
pub struct ScanReport {
    pub total_bytes: u64,
    pub errors: Vec<Problem>,
}

impl ScanReport {
    fn error(&mut self, path: PathBuf, error: impl std::fmt::Display) {
        self.errors.push(Problem {
            path,
            message: error.to_string(),
        });
    }
}

struct Details {
    kind: Kind,
    bytes: u64,
    device: u64,
    identity: Option<u128>,
}

impl Options {
    fn track_all_identities(&self) -> bool {
        self.paths.len() > 1 || self.follow == Follow::All
    }

    fn excluded(&self, path: &Path) -> bool {
        // Check a full operand and each component suffix, so patterns can
        // match either a directory name or a relative path such as cache/*.tmp.
        self.exclude.iter().any(|pattern| {
            pattern.matches_path(path)
                || path.ancestors().skip(1).any(|parent| {
                    path.strip_prefix(parent)
                        .is_ok_and(|suffix| pattern.matches_path(suffix))
                })
        })
    }

    fn shows(&self, entry: &Entry) -> bool {
        self.mode == Mode::Tui
            || (entry.depth <= self.max_depth.unwrap_or(usize::MAX)
                && (self.all || entry.depth == 0 || entry.kind == Kind::Directory))
    }
}

pub fn scan(
    options: &Options,
    mut emit: impl FnMut(Entry) -> io::Result<()>,
    mut visit: impl FnMut() -> bool,
) -> io::Result<ScanReport> {
    let mut report = ScanReport::default();
    let mut seen = HashSet::new();
    for operand in &options.paths {
        if options.excluded(operand) {
            continue;
        }
        let physical_root = match physical_root(operand, options.follow) {
            Ok(path) => path,
            Err(error) => {
                report.error(operand.clone(), error);
                continue;
            }
        };
        let report_path = |path: &Path| match path.strip_prefix(&physical_root) {
            Ok(suffix) if suffix.as_os_str().is_empty() => operand.clone(),
            Ok(suffix) => operand.join(suffix),
            Err(_) => path.to_path_buf(),
        };
        let remap_operand = physical_root != *operand;
        let mut walk = WalkDir::new(&physical_root)
            .follow_links(options.follow == Follow::All)
            .follow_root_links(options.follow == Follow::All)
            .into_iter();
        let mut directories = Vec::new();
        let mut root_device = 0;
        while let Some(next) = walk.next() {
            if !visit() {
                return Ok(report);
            }
            let entry = match next {
                Ok(entry) => entry,
                Err(error) => {
                    let path = error.path().map_or_else(|| operand.clone(), report_path);
                    // WalkDir errors can include a physical path. For I/O errors
                    // the reported operand path already supplies that context.
                    match error.io_error() {
                        Some(cause) => report.error(path, cause),
                        None => report.error(path, error),
                    }
                    continue;
                }
            };
            let depth = entry.depth();
            while directories.len() > depth {
                close_directory(&mut directories, options, &mut report, &mut emit)?;
            }
            let display_path = remap_operand.then(|| report_path(entry.path()));
            if options.excluded(display_path.as_deref().unwrap_or_else(|| entry.path())) {
                if entry.file_type().is_dir() {
                    walk.skip_current_dir();
                }
                continue;
            }
            let details = match details(&entry, options) {
                Ok(details) => details,
                Err(error) => {
                    if entry.file_type().is_dir() {
                        walk.skip_current_dir();
                    }
                    report.error(display_path.unwrap_or_else(|| entry.into_path()), error);
                    continue;
                }
            };
            if depth == 0 {
                root_device = details.device;
            }
            let foreign = options.on_one_filesystem() && details.device != root_device;
            let duplicate = !foreign
                && details
                    .identity
                    .is_some_and(|identity| !seen.insert((details.device, identity)));
            if entry.file_type().is_dir() && (foreign || duplicate || details.kind == Kind::Symlink)
            {
                walk.skip_current_dir();
            }
            if foreign || duplicate {
                continue;
            }
            let entry = Entry {
                path: display_path.unwrap_or_else(|| entry.into_path()),
                kind: details.kind,
                depth,
                bytes: details.bytes,
            };
            if entry.kind == Kind::Directory {
                directories.push(entry);
            } else {
                emit_entry(entry, &mut directories, options, &mut report, &mut emit)?;
            }
        }
        while !directories.is_empty() {
            close_directory(&mut directories, options, &mut report, &mut emit)?;
        }
    }
    Ok(report)
}

fn physical_root(path: &Path, follow: Follow) -> io::Result<PathBuf> {
    if follow == Follow::Arguments && fs::symlink_metadata(path)?.is_symlink() {
        path.canonicalize()
    } else {
        Ok(path.to_path_buf())
    }
}

fn close_directory(
    directories: &mut Vec<Entry>,
    options: &Options,
    report: &mut ScanReport,
    emit: &mut impl FnMut(Entry) -> io::Result<()>,
) -> io::Result<()> {
    let entry = directories.pop().expect("directory frame");
    emit_entry(entry, directories, options, report, emit)
}

fn emit_entry(
    entry: Entry,
    directories: &mut [Entry],
    options: &Options,
    report: &mut ScanReport,
    emit: &mut impl FnMut(Entry) -> io::Result<()>,
) -> io::Result<()> {
    if let Some(parent) = directories.last_mut() {
        parent.bytes = parent.bytes.saturating_add(entry.bytes);
    } else {
        report.total_bytes = report.total_bytes.saturating_add(entry.bytes);
    }
    if options.shows(&entry) {
        emit(entry)?;
    }
    Ok(())
}

#[cfg(unix)]
fn details(entry: &DirEntry, options: &Options) -> io::Result<Details> {
    use std::os::unix::fs::MetadataExt;
    let metadata = entry.metadata()?;
    let kind = kind(metadata.file_type());
    let bytes = if options.apparent {
        match kind {
            Kind::File | Kind::Symlink => metadata.len(),
            _ => 0,
        }
    } else {
        metadata.blocks().saturating_mul(512)
    };
    let hardlinked = kind != Kind::Directory && metadata.nlink() > 1;
    Ok(Details {
        kind,
        bytes,
        device: metadata.dev(),
        identity: (!options.count_links && (hardlinked || options.track_all_identities()))
            .then(|| u128::from(metadata.ino())),
    })
}

fn kind(ty: fs::FileType) -> Kind {
    if ty.is_symlink() {
        Kind::Symlink
    } else if ty.is_dir() {
        Kind::Directory
    } else if ty.is_file() {
        Kind::File
    } else {
        Kind::Other
    }
}

#[cfg(windows)]
fn details(entry: &DirEntry, options: &Options) -> io::Result<Details> {
    use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::*;

    let metadata = entry.metadata()?;
    let attributes = metadata.file_attributes();
    let mut kind = kind(metadata.file_type());
    if kind == Kind::Directory
        && attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0
        && options.follow != Follow::All
    {
        kind = Kind::Symlink;
    }
    if options.apparent && options.count_links && !options.on_one_filesystem() {
        // Directory listing metadata already has all the information needed.
        return Ok(Details {
            kind,
            bytes: apparent_bytes(&metadata, kind),
            device: 0,
            identity: None,
        });
    }
    let file = fs::OpenOptions::new()
        .access_mode(FILE_READ_ATTRIBUTES)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
        .custom_flags(
            FILE_FLAG_BACKUP_SEMANTICS
                | if options.follow == Follow::All {
                    0
                } else {
                    FILE_FLAG_OPEN_REPARSE_POINT
                },
        )
        .open(entry.path())?;
    let handle = file.as_raw_handle();
    let standard: FILE_STANDARD_INFO = query(handle, FileStandardInfo)?;
    let bytes = if options.apparent {
        apparent_bytes(&metadata, kind)
    } else if kind == Kind::File
        && attributes & (FILE_ATTRIBUTE_SPARSE_FILE | FILE_ATTRIBUTE_COMPRESSED) != 0
    {
        let compression: FILE_COMPRESSION_INFO = query(handle, FileCompressionInfo)?;
        compression.CompressedFileSize.max(0) as u64
    } else {
        standard.AllocationSize.max(0) as u64
    };
    let hardlinked = kind != Kind::Directory && standard.NumberOfLinks > 1;
    let track_identity = !options.count_links && (hardlinked || options.track_all_identities());
    let (device, id) = if options.on_one_filesystem() || track_identity {
        if let Ok(info) = query::<FILE_ID_INFO>(handle, FileIdInfo) {
            (
                info.VolumeSerialNumber,
                u128::from_le_bytes(info.FileId.Identifier),
            )
        } else {
            let mut info = BY_HANDLE_FILE_INFORMATION::default();
            // The owned handle is live and the API writes one fixed-size record.
            if unsafe { GetFileInformationByHandle(handle, &mut info) } == 0 {
                return Err(io::Error::last_os_error());
            }
            let id = (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow);
            (u64::from(info.dwVolumeSerialNumber), u128::from(id))
        }
    } else {
        (0, 0)
    };
    Ok(Details {
        kind,
        bytes,
        device,
        identity: track_identity.then_some(id),
    })
}

#[cfg(windows)]
fn apparent_bytes(metadata: &fs::Metadata, kind: Kind) -> u64 {
    match kind {
        Kind::File | Kind::Symlink => metadata.len(),
        _ => 0,
    }
}

#[cfg(windows)]
fn query<T: Default>(
    handle: std::os::windows::io::RawHandle,
    class: windows_sys::Win32::Storage::FileSystem::FILE_INFO_BY_HANDLE_CLASS,
) -> io::Result<T> {
    let mut result = T::default();
    // Callers pair each fixed-size Windows information structure with its class.
    let success = unsafe {
        windows_sys::Win32::Storage::FileSystem::GetFileInformationByHandleEx(
            handle,
            class,
            (&mut result as *mut T).cast(),
            std::mem::size_of::<T>() as u32,
        )
    };
    if success == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(result)
    }
}
