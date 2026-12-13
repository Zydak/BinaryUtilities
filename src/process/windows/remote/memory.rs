use std::ffi::c_void;
use std::mem::zeroed;

use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Diagnostics::Debug::ReadProcessMemory;

pub fn read_remote<T: Copy>(process: HANDLE, addr: usize) -> Result<T, String> {
    let mut val: T = unsafe { zeroed() };
    unsafe {
        ReadProcessMemory(
            process,
            addr as *const c_void,
            &mut val as *mut T as *mut c_void,
            size_of::<T>(),
            None,
        )
    }
    .map_err(|e| {
        format!(
            "ReadProcessMemory({addr:#010X}, {}) failed: {e}",
            size_of::<T>()
        )
    })?;
    Ok(val)
}

pub fn read_remote_cstr(
    process: HANDLE,
    mut addr: usize,
    max_len: usize,
) -> Result<String, Box<dyn std::error::Error>> {
    let mut out = Vec::new();
    while out.len() < max_len {
        let to_page_end = 0x1000 - (addr & 0xFFF);
        let chunk_len = to_page_end.min(64).min(max_len - out.len());
        let mut buf = [0u8; 64];

        unsafe {
            ReadProcessMemory(
                process,
                addr as *const c_void,
                buf.as_mut_ptr().cast::<c_void>(),
                chunk_len,
                None,
            )
            .map_err(|e| format!("ReadProcessMemory(cstr @ {addr:#x}) failed: {e}"))?;
        }

        if let Some(nul) = buf[..chunk_len].iter().position(|&b| b == 0) {
            out.extend_from_slice(&buf[..nul]);
            break;
        }
        out.extend_from_slice(&buf[..chunk_len]);
        addr += chunk_len;
    }

    Ok(String::from_utf8_lossy(&out).into_owned())
}

pub fn read_remote_utf16(
    process: HANDLE,
    addr: usize,
    byte_len: usize,
) -> Result<String, Box<dyn std::error::Error>> {
    if byte_len == 0 || addr == 0 {
        return Ok(String::new());
    }
    let capped_len = byte_len.min(1024);
    let mut bytes = vec![0u8; capped_len];
    unsafe {
        ReadProcessMemory(
            process,
            addr as *const c_void,
            bytes.as_mut_ptr().cast::<c_void>(),
            capped_len,
            None,
        )
        .map_err(|e| format!("ReadProcessMemory(utf16 @ {addr:#x}) failed: {e}"))?;
    }
    let words: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .take_while(|&w| w != 0)
        .collect();
    Ok(String::from_utf16_lossy(&words))
}
