//! Launch-at-login via the HKCU Run key — the Windows counterpart of
//! uvie-mac's `LaunchAtLoginManager` (SMAppService).

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;

use windows::core::{w, PCWSTR};
use windows::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
    KEY_SET_VALUE, REG_SZ,
};

const RUN_KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const VALUE_NAME: PCWSTR = w!("UVie");

pub const BACKGROUND_ARG: &str = "--background";

fn login_command(exe: &OsStr) -> Vec<u16> {
    // The Run key holds a command line, not just a path.
    "\"".encode_utf16()
        .chain(exe.encode_wide())
        .chain("\" ".encode_utf16())
        .chain(BACKGROUND_ARG.encode_utf16())
        .chain([0])
        .collect()
}

/// Add or remove the HKCU Run entry for this exe.
pub fn set_launch_at_login(enable: bool) -> windows::core::Result<()> {
    let command = if enable {
        let exe = std::env::current_exe().map_err(|_| windows::core::Error::from_thread())?;
        Some(login_command(exe.as_os_str()))
    } else {
        None
    };
    unsafe {
        let mut key = HKEY::default();
        RegOpenKeyExW(HKEY_CURRENT_USER, RUN_KEY, Some(0), KEY_SET_VALUE, &mut key).ok()?;
        let result = if let Some(command) = command {
            let bytes = std::slice::from_raw_parts(command.as_ptr().cast(), command.len() * 2);
            RegSetValueExW(key, VALUE_NAME, Some(0), REG_SZ, Some(bytes))
        } else {
            RegDeleteValueW(key, VALUE_NAME)
        };
        let _ = RegCloseKey(key);
        result.ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_key_quotes_paths_and_keeps_background_flag_separate() {
        let command = login_command(OsStr::new(r"C:\Program Files\UVie\uvie-win.exe"));
        assert_eq!(
            String::from_utf16(&command).unwrap(),
            "\"C:\\Program Files\\UVie\\uvie-win.exe\" --background\0"
        );
    }
}
