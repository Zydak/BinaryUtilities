use std::ffi::c_void;

#[link(name = "user32")]
unsafe extern "system" {
    fn MessageBoxW(hwnd: *mut c_void, text: *const u16, caption: *const u16, kind: u32) -> i32;
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Required by Windows so `LoadLibraryW` succeeds (`1` = TRUE, `0` = FALSE).
#[unsafe(no_mangle)]
pub extern "system" fn DllMain(
    _hinst_dll: *mut c_void,
    _fdw_reason: u32,
    _lpv_reserved: *mut c_void,
) -> i32 {
    1
}

/// Signature matches `LPTHREAD_START_ROUTINE` used by `CreateRemoteThread` in `call_remote_fn`.
/// Returns `0` for success (`spawn_and_trap_remote_process` treats non-zero as an error).
#[unsafe(no_mangle)]
pub extern "system" fn mod_init(_param: *mut c_void) -> u32 {
    let text = to_wide("Hello from injected DLL!");
    let caption = to_wide("bin_utils");
    unsafe {
        MessageBoxW(std::ptr::null_mut(), text.as_ptr(), caption.as_ptr(), 0);
    }
    0
}
