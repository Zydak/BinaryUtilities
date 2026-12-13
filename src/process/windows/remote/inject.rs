use std::ffi::c_void;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::Diagnostics::Debug::{FlushInstructionCache, WriteProcessMemory};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, MODULEENTRY32W, Module32FirstW, Module32NextW, TH32CS_SNAPMODULE,
    TH32CS_SNAPMODULE32,
};
use windows::Win32::System::Memory::{
    MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_EXECUTE_READWRITE, PAGE_PROTECTION_FLAGS,
    PAGE_READWRITE, VirtualAllocEx, VirtualFreeEx, VirtualProtectEx,
};
use windows::Win32::System::Threading::{
    CreateRemoteThread, GetExitCodeProcess, GetExitCodeThread, GetProcessId, INFINITE,
    LPTHREAD_START_ROUTINE, ResumeThread, WaitForSingleObject,
};

use super::memory::read_remote;
use super::pe::{find_remote_module_base, get_remote_fn_address};
use super::thread_mode::ThreadMode;

pub fn trap_at_oep<F>(
    process: HANDLE,
    thread: HANDLE,
    oep: usize,
    while_at_oep: F,
) -> Result<(), Box<dyn std::error::Error>>
where
    F: FnOnce() -> Result<(), Box<dyn std::error::Error>>,
{
    let mode = ThreadMode::detect(process)?;
    let original_oep: [u8; 2] = read_remote(process, oep)?;

    let mut old_protect = PAGE_PROTECTION_FLAGS(0);
    unsafe {
        VirtualProtectEx(
            process,
            oep as *const c_void,
            2,
            PAGE_EXECUTE_READWRITE,
            &mut old_protect,
        )
        .map_err(|e| format!("VirtualProtectEx(OEP RWX) failed: {e}"))?;
    }

    let trap: [u8; 2] = [0xEB, 0xFE];
    unsafe {
        WriteProcessMemory(
            process,
            oep as *const c_void,
            trap.as_ptr().cast::<c_void>(),
            2,
            None,
        )
        .map_err(|e| format!("WriteProcessMemory(OEP trap) failed: {e}"))?;
        let _ = FlushInstructionCache(process, Some(oep as *const c_void), 2);
    }

    if unsafe { ResumeThread(thread) } == u32::MAX {
        return Err(format!(
            "ResumeThread failed starting OEP trap: {}",
            std::io::Error::last_os_error()
        )
        .into());
    }

    // i think 10 secs should be way more than enough?
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        if unsafe { WaitForSingleObject(process, 0) } == WAIT_OBJECT_0 {
            let mut exit_code = 0u32;
            let _ = unsafe { GetExitCodeProcess(process, &mut exit_code) };
            return Err(format!(
                "Process exited ({exit_code:#010X}) before reaching OEP {oep:#010X}"
            )
            .into());
        }

        mode.suspend(thread)?;
        let ip = match mode.get_ip(thread) {
            Ok(ip) => ip,
            Err(e) => {
                unsafe { ResumeThread(thread) };
                return Err(e);
            }
        };

        if ip == oep {
            break;
        }

        unsafe { ResumeThread(thread) };
        if std::time::Instant::now() >= deadline {
            return Err(
                format!("Timed out waiting for OEP {oep:#010X} (last IP={ip:#010X})").into(),
            );
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }

    // Thread is now suspended cleanly at OEP. Restore original bytes and protection first.
    let mut _unused = PAGE_PROTECTION_FLAGS(0);
    unsafe {
        WriteProcessMemory(
            process,
            oep as *const c_void,
            original_oep.as_ptr().cast::<c_void>(),
            2,
            None,
        )
        .map_err(|e| format!("WriteProcessMemory(restore OEP) failed: {e}"))?;
        let _ = FlushInstructionCache(process, Some(oep as *const c_void), 2);
        VirtualProtectEx(process, oep as *const c_void, 2, old_protect, &mut _unused)
            .map_err(|e| format!("VirtualProtectEx(restore OEP) failed: {e}"))?;
    }

    // Run the callback while the process is paused at OEP
    let callback_result = while_at_oep();

    // Resume only if callback succeeded, otherwise let the caller handle that shit
    callback_result?;

    if unsafe { ResumeThread(thread) } == u32::MAX {
        return Err(format!(
            "ResumeThread failed after OEP callback: {}",
            std::io::Error::last_os_error()
        )
        .into());
    }

    Ok(())
}

// DO NOT CALL UNDER WINE!!! This shit breaks when calling from x64 on x86 target
pub fn find_remote_module(
    process: HANDLE,
    dll_name: &str,
) -> Result<Option<MODULEENTRY32W>, Box<dyn std::error::Error>> {
    let pid = unsafe { GetProcessId(process) };
    if pid == 0 {
        return Err(format!("GetProcessId failed: {}", std::io::Error::last_os_error()).into());
    }

    let snapshot =
        unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, pid) }
            .map_err(|e| format!("CreateToolhelp32Snapshot failed: {e}"))?;

    let mut entry = MODULEENTRY32W {
        dwSize: size_of::<MODULEENTRY32W>() as u32,
        ..Default::default()
    };

    let mut found = None;
    if unsafe { Module32FirstW(snapshot, &mut entry) }.is_ok() {
        loop {
            let len = entry
                .szModule
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(entry.szModule.len());
            let name = String::from_utf16_lossy(&entry.szModule[..len]);

            if name.eq_ignore_ascii_case(dll_name) {
                found = Some(entry);
                break;
            }

            if unsafe { Module32NextW(snapshot, &mut entry) }.is_err() {
                break;
            }
        }
    }

    let _ = unsafe { CloseHandle(snapshot) };
    Ok(found)
}

pub fn call_remote_fn(
    process: HANDLE,
    remote_fn_va: usize,
    arg_bytes: Option<&[u8]>,
) -> Result<u32, Box<dyn std::error::Error>> {
    // Optionally allocate and write argument payload in the child process
    let remote_arg = if let Some(bytes) = arg_bytes {
        let ptr = unsafe {
            VirtualAllocEx(
                process,
                None,
                bytes.len(),
                MEM_COMMIT | MEM_RESERVE,
                PAGE_READWRITE,
            )
        };
        if ptr.is_null() {
            return Err(
                format!("VirtualAllocEx failed: {}", std::io::Error::last_os_error()).into(),
            );
        }
        if let Err(e) = unsafe {
            WriteProcessMemory(
                process,
                ptr,
                bytes.as_ptr().cast::<c_void>(),
                bytes.len(),
                None,
            )
        } {
            let _ = unsafe { VirtualFreeEx(process, ptr, 0, MEM_RELEASE) };
            return Err(format!("WriteProcessMemory(arg) failed: {e}").into());
        }
        Some(ptr)
    } else {
        None
    };

    let start_routine: LPTHREAD_START_ROUTINE = Some(unsafe {
        std::mem::transmute::<usize, unsafe extern "system" fn(*mut c_void) -> u32>(remote_fn_va)
    });

    let thread_res = unsafe {
        CreateRemoteThread(
            process,
            None,
            0,
            start_routine,
            remote_arg.map(|p| p as *const c_void),
            0,
            None,
        )
    };

    let result = match thread_res {
        Ok(remote_thread) => {
            unsafe { WaitForSingleObject(remote_thread, INFINITE) };
            let mut exit_code = 0u32;
            let code_res = unsafe { GetExitCodeThread(remote_thread, &mut exit_code) }
                .map(|_| exit_code)
                .map_err(|e| format!("GetExitCodeThread failed: {e}").into());
            let _ = unsafe { CloseHandle(remote_thread) };
            code_res
        }
        Err(e) => Err(format!("CreateRemoteThread failed: {e}").into()),
    };

    // Free the temporary argument buffer after the remote function has returned
    if let Some(ptr) = remote_arg {
        let _ = unsafe { VirtualFreeEx(process, ptr, 0, MEM_RELEASE) };
    }

    result
}

// Returns base_address and return code of the DllMain
pub fn remote_inject_dll(
    process: HANDLE,
    dll_path: &Path,
) -> Result<(usize, u32), Box<dyn std::error::Error>> {
    // ALWAYS pass an absolute path so the child does not resolve relative to its own cwd
    let abs_path = std::path::absolute(dll_path)?;
    let dll_name = abs_path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("Invalid DLL filename")?;

    // LoadLibraryW needs the path as null terminated UTF-16 string
    let wide_bytes: Vec<u8> = abs_path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .flat_map(u16::to_le_bytes)
        .collect();

    // Find LoadLibraryW inside the child's kernel32.dll
    let k32_base = find_remote_module_base(process, "kernel32.dll")?
        .ok_or("kernel32.dll not loaded in child process yet")?;

    let load_library_va = get_remote_fn_address(process, k32_base, "LoadLibraryW")?
        .ok_or("LoadLibraryW export not found in child kernel32.dll")?;

    // Execute LoadLibraryW(remote_path_ptr) inside the child and wait for it to return
    let exit_code = call_remote_fn(process, load_library_va, Some(&wide_bytes))?;

    let dll_base = find_remote_module_base(process, dll_name)?.ok_or_else(|| {
        format!(
            "LoadLibraryW failed to load '{}' (check DLL bitness matches child and dependencies exist)",
            abs_path.display()
        )
    })?;

    Ok((dll_base, exit_code))
}
