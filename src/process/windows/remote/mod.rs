pub mod inject;
pub mod memory;
pub mod pe;
pub mod thread_mode;

use std::fs::File;
use std::io::{self, Read};
use std::os::windows::io::FromRawHandle;

use windows::Win32::Foundation::{
    CloseHandle, HANDLE, HANDLE_FLAG_INHERIT, HANDLE_FLAGS, SetHandleInformation,
};
use windows::Win32::Security::SECURITY_ATTRIBUTES;
use windows::Win32::System::Pipes::CreatePipe;
use windows::Win32::System::Threading::{
    CREATE_SUSPENDED, CreateProcessW, GetExitCodeProcess, INFINITE, PROCESS_INFORMATION,
    STARTF_USESTDHANDLES, STARTUPINFOW, TerminateProcess, WaitForSingleObject,
};
use windows::core::{HSTRING, PWSTR};

use inject::{call_remote_fn, remote_inject_dll, trap_at_oep};
use pe::{find_remote_image_base_and_oep, get_remote_fn_address};

pub struct ProcessOutput {
    file: File,
}

impl Read for ProcessOutput {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.file.read(buf)
    }
}

pub struct ChildProcess {
    info: PROCESS_INFORMATION,
    output: Option<ProcessOutput>,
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

    pub fn take_output(&mut self) -> Option<ProcessOutput> {
        self.output.take()
    }

    fn close_handles(&mut self) {
        unsafe {
            if !self.info.hThread.is_invalid() {
                let _ = CloseHandle(self.info.hThread);
                self.info.hThread = HANDLE::default();
            }
            if !self.info.hProcess.is_invalid() {
                let _ = CloseHandle(self.info.hProcess);
                self.info.hProcess = HANDLE::default();
            }
        }
    }

    pub fn terminate(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if !self.info.hProcess.is_invalid() {
            unsafe {
                TerminateProcess(self.info.hProcess, 1)?;
            }
        }
        self.close_handles();
        Ok(())
    }

    pub fn wait(&mut self) -> Result<u32, Box<dyn std::error::Error>> {
        if self.info.hProcess.is_invalid() {
            return Err("Process handle is invalid or already waited".into());
        }
        unsafe { WaitForSingleObject(self.info.hProcess, INFINITE) };
        let mut exit_code = 0u32;
        let res = unsafe { GetExitCodeProcess(self.info.hProcess, &mut exit_code) };
        self.close_handles();
        res?;
        Ok(exit_code)
    }

    pub fn inject_at_oep(
        &mut self,
        dll_path: &str,
        init_fn_name: &str,
        argument_bytes: Option<&[u8]>,
    ) -> Result<u32, Box<dyn std::error::Error>> {
        let process_handle = self.info.hProcess;
        let (_image_base, oep) = find_remote_image_base_and_oep(process_handle)?;

        let mut init_status = 0;
        trap_at_oep(process_handle, self.info.hThread, oep, || {
            let (dll_base, dll_return) = remote_inject_dll(process_handle, dll_path)?;
            if dll_return == 0 {
                return Err(format!("Failed to inject DLL! DllMain returned {dll_return}").into());
            }
            let init_va = get_remote_fn_address(process_handle, dll_base, init_fn_name)?
                .ok_or_else(|| format!("{init_fn_name} was not found inside {}!", dll_path))?;

            init_status = call_remote_fn(process_handle, init_va, argument_bytes)?;
            Ok(())
        })?;

        return Ok(init_status);
    }
}

fn create_suspended_process_internal(
    name: &str,
    directory: &str,
    capture_output: bool,
) -> Result<ChildProcess, Box<dyn std::error::Error>> {
    let (read_pipe, write_pipe) = if capture_output {
        let mut read = HANDLE::default();
        let mut write = HANDLE::default();
        let sa = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: std::ptr::null_mut(),
            bInheritHandle: true.into(),
        };
        unsafe {
            CreatePipe(&mut read, &mut write, Some(&sa), 0)
                .map_err(|e| format!("CreatePipe failed with: {e}"))?;
            if let Err(e) = SetHandleInformation(read, HANDLE_FLAG_INHERIT.0, HANDLE_FLAGS(0)) {
                let _ = CloseHandle(read);
                let _ = CloseHandle(write);
                return Err(format!("SetHandleInformation failed with: {e}").into());
            }
        }
        (Some(read), Some(write))
    } else {
        (None, None)
    };

    let mut startup_info = STARTUPINFOW {
        cb: size_of::<STARTUPINFOW>() as u32,
        ..Default::default()
    };
    if let Some(write) = write_pipe {
        startup_info.dwFlags = STARTF_USESTDHANDLES;
        startup_info.hStdOutput = write;
        startup_info.hStdError = write;
    }

    let mut process_info = PROCESS_INFORMATION::default();
    let create_res = unsafe {
        CreateProcessW(
            &HSTRING::from(name),
            Some(PWSTR::null()),
            None,
            None,
            capture_output,
            CREATE_SUSPENDED,
            None,
            &HSTRING::from(directory),
            &startup_info,
            &mut process_info,
        )
    };

    if let Some(write) = write_pipe {
        unsafe {
            let _ = CloseHandle(write);
        }
    }

    if let Err(error) = create_res {
        if let Some(read) = read_pipe {
            unsafe {
                let _ = CloseHandle(read);
            }
        }
        return Err(format!("CreateProcessW failed with: {error}").into());
    }

    let output = read_pipe.map(|read| ProcessOutput {
        file: unsafe { File::from_raw_handle(read.0 as _) },
    });

    Ok(ChildProcess {
        info: process_info,
        output,
    })
}

pub fn create_suspended_process(
    name: &str,
    directory: &str,
) -> Result<ChildProcess, Box<dyn std::error::Error>> {
    create_suspended_process_internal(name, directory, false)
}

pub fn create_suspended_process_with_output(
    name: &str,
    directory: &str,
) -> Result<ChildProcess, Box<dyn std::error::Error>> {
    create_suspended_process_internal(name, directory, true)
}
