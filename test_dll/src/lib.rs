use std::ffi::c_void;

#[link(name = "user32")]
unsafe extern "system" {
    fn MessageBoxW(hwnd: *mut c_void, text: *const u16, caption: *const u16, kind: u32) -> i32;
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

// just return 1, windows api is fucked up and 0 means failure, everything else is success
#[unsafe(no_mangle)]
pub extern "system" fn DllMain(
    _hinst_dll: *mut c_void,
    _fdw_reason: u32,
    _lpv_reserved: *mut c_void,
) -> i32 {
    1
}

// Just spawn a message box and return success
#[unsafe(no_mangle)]
pub extern "system" fn mod_init(_param: *mut c_void) -> u32 {
    let text = to_wide("Hello from injected DLL!");
    let caption = to_wide("bin_utils");
    unsafe {
        MessageBoxW(std::ptr::null_mut(), text.as_ptr(), caption.as_ptr(), 0);
    }
    0
}
