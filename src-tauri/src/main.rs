#![windows_subsystem = "windows"]

use std::env;

fn main() {
    #[cfg(windows)]
    {
        if !is_running_as_admin() {
            relaunch_as_admin();
            return;
        }
    }

    mhxy_toolbox_lib::run();
}

#[cfg(windows)]
fn is_running_as_admin() -> bool {
    use windows::Win32::Foundation::*;
    use windows::Win32::Security::*;
    use windows::Win32::System::Threading::*;

    unsafe {
        let mut token_handle: HANDLE = HANDLE::default();
        let process = GetCurrentProcess();

        if OpenProcessToken(process, TOKEN_QUERY, &mut token_handle).is_ok() {
            let mut elevation: TOKEN_ELEVATION = std::mem::zeroed();
            let mut return_length: u32 = 0;

            let result = GetTokenInformation(
                token_handle,
                TokenElevation,
                Some(&mut elevation as *mut _ as *mut std::ffi::c_void),
                std::mem::size_of::<TOKEN_ELEVATION>() as u32,
                &mut return_length,
            );
            return result.is_ok() && elevation.TokenIsElevated != 0;
        }
        false
    }
}

#[cfg(windows)]
extern "system" {
    fn ShellExecuteW(
        hwnd: *const std::ffi::c_void,
        lpOperation: *const u16,
        lpFile: *const u16,
        lpParameters: *const u16,
        lpDirectory: *const u16,
        nShowCmd: i32,
    ) -> isize;
}

#[cfg(windows)]
fn relaunch_as_admin() {
    unsafe {
        let exe_path = env::current_exe().unwrap();
        let exe_wide: Vec<u16> = exe_path
            .to_string_lossy()
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();

        let runas: Vec<u16> = "runas\0".encode_utf16().collect();
        let params: Vec<u16> = "\0".encode_utf16().collect();

        // SW_SHOWNORMAL = 1
        let result = ShellExecuteW(
            std::ptr::null(),
            runas.as_ptr(),
            exe_wide.as_ptr(),
            params.as_ptr(),
            std::ptr::null(),
            1,
        );

        if result <= 32 {
            eprintln!("Failed to elevate: {}", result);
        }
    }
}
