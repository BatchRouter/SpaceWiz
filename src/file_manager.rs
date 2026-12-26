#[cfg(windows)]
use std::io;
use std::path::Path;

#[cfg(windows)]
pub fn open_storage_settings() -> Result<(), String> {
    show_settings("ms-settings:storagesense")
}

#[cfg(windows)]
pub(crate) fn show_settings(uri: &str) -> Result<(), String> {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::System::Com::{
        COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize,
    };
    use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};

    let uri: Vec<u16> = uri.encode_utf16().chain(Some(0)).collect();
    // SAFETY: the worker owns this COM initialization, the URI is terminated,
    // and ShellExecuteW opens the fixed Settings protocol on the same thread.
    let status = unsafe {
        let initial = CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32);
        if initial < 0 {
            return Err(format!(
                "Could not initialize Windows Settings — {}",
                io::Error::from_raw_os_error(initial)
            ));
        }
        let result = ShellExecuteW(
            null_mut(),
            windows_sys::w!("open"),
            uri.as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        );
        CoUninitialize();
        result as isize
    };
    if status <= 32 {
        return Err(format!(
            "Could not open Windows Settings (shell error {status})."
        ));
    }
    Ok(())
}

pub fn reveal(path: &Path, directory: bool) -> Result<(), String> {
    if directory {
        wiz_base::reveal::folder(path)
    } else {
        wiz_base::reveal::file(path)
    }
    .map_err(|error| {
        format!(
            "Could not show {} in the file manager — {error}",
            path.display()
        )
    })
}
