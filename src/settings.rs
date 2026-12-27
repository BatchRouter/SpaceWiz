use std::fs::{File, OpenOptions};
use std::io;
use std::path::PathBuf;

use wiz_base::folders;

pub(crate) fn config_directory() -> Option<PathBuf> {
    // Linux keeps the lower-case name. A changed name would lose people's settings.
    let name = if cfg!(any(windows, target_os = "macos")) {
        "SpaceWiz"
    } else {
        "spacewiz"
    };
    Some(folders::base(folders::Base::Local)?.join(name))
}

pub(crate) fn local_file_options() -> OpenOptions {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT;
        options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    options
}

pub(crate) fn require_regular_file(file: &File) -> io::Result<()> {
    if file.metadata()?.is_file() {
        Ok(())
    } else {
        Err(io::Error::other("the settings store needs a regular file"))
    }
}
