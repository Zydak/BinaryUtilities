pub mod inject;
pub mod memory;
pub mod pe;
pub mod thread_mode;

use std::path::Path;

use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::Threading::{
    CREATE_SUSPENDED, CreateProcessW, PROCESS_INFORMATION, STARTUPINFOW, TerminateProcess,
};
use windows::core::{HSTRING, PWSTR};

use inject::{call_remote_fn, remote_inject_dll, trap_at_oep};
use pe::{find_remote_image_base_and_oep, get_remote_fn_address};

pub struct ChildProcess {
    info: PROCESS_INFORMATION,
}

impl Drop for ChildProcess {
    fn drop(&mut self) {
        if let Err(error) = self.terminate() {
            println!("FAILED TO TERMINATE THE PROCESS! Error: {error}");
        }
    }
}

impl ChildProcess {
    pub fn process_handle(&self) -> HANDLE {
        self.info.hProcess
    }

    pub fn thread_handle(&self) -> HANDLE {
        self.info.hThread
    }

    pub fn terminate(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if !self.info.hProcess.is_invalid() {
            unsafe {
                TerminateProcess(self.info.hProcess, 1)?;
                let _ = CloseHandle(self.info.hThread);
                let _ = CloseHandle(self.info.hProcess);
            }
        }
        Ok(())
    }
}

pub fn create_suspended_process(
    name: &str,
    directory: &str,
) -> Result<ChildProcess, Box<dyn std::error::Error>> {
    let mut startup_info = STARTUPINFOW::default();
    let mut process_info = PROCESS_INFORMATION::default();

    unsafe {
        CreateProcessW(
            &HSTRING::from(name),
            Some(PWSTR::null()),
            None,
            None,
            true,
            CREATE_SUSPENDED, // CREATE_PROTECTED_PROCESS
            None,
            &HSTRING::from(directory),
            &mut startup_info,
            &mut process_info,
        )
        .map_err(|error| format!("CreateProcessW failed with: {error}"))?
    };

    Ok(ChildProcess { info: process_info })
}

pub fn spawn_and_trap_remote_process(
    name: &str,
    directory: &str,
    dll_name: &str,
    init_fn_name: &str,
) -> Result<ChildProcess, Box<dyn std::error::Error>> {
    let child_process = create_suspended_process(name, directory)?;
    let process_handle = child_process.info.hProcess;

    let (_image_base, oep) = find_remote_image_base_and_oep(process_handle)?;

    trap_at_oep(
        child_process.info.hProcess,
        child_process.info.hThread,
        oep,
        || {
            let (dll_base, dll_return) =
                remote_inject_dll(child_process.info.hProcess, Path::new(dll_name))?;
            if dll_return == 0 {
                return Err(format!("Failed to inject DLL! DllMain returned {dll_return}").into());
            }
            let init_va =
                get_remote_fn_address(child_process.info.hProcess, dll_base, init_fn_name)?
                    .ok_or(format!("{init_fn_name} was not found inside {dll_name}!"))?;

            let init_status = call_remote_fn(process_handle, init_va, None)?;
            if init_status != 0 {
                return Err(format!("{init_fn_name} failed with code {init_status}").into());
            }

            Ok(())
        },
    )?;

    return Ok(child_process);
}
