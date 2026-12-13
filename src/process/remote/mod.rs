#[cfg(target_os = "windows")]
use super::windows::remote as imp;

pub struct ChildProcess {
    #[cfg(target_os = "windows")]
    inner: imp::ChildProcess,
}

impl ChildProcess {
    pub fn terminate(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        #[cfg(target_os = "windows")]
        return self.inner.terminate();

        #[cfg(not(target_os = "windows"))]
        unimplemented!("process::remote::ChildProcess is only implemented for Windows")
    }
}

pub fn create_suspended_process(
    name: &str,
    directory: &str,
) -> Result<ChildProcess, Box<dyn std::error::Error>> {
    #[cfg(target_os = "windows")]
    {
        let inner = imp::create_suspended_process(name, directory)?;
        return Ok(ChildProcess { inner });
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = (name, directory);
        unimplemented!("process::remote::create_suspended_process is only implemented for Windows")
    }
}

pub fn spawn_and_trap_remote_process(
    name: &str,
    directory: &str,
    dll_name: &str,
    init_fn_name: &str,
) -> Result<ChildProcess, Box<dyn std::error::Error>> {
    let child_inner = imp::spawn_and_trap_remote_process(name, directory, dll_name, init_fn_name)?;
    return Ok(ChildProcess { inner: child_inner });
}
