use std::io::{self, Read};

#[cfg(target_os = "linux")]
use super::linux::remote as imp;
#[cfg(target_os = "windows")]
use super::windows::remote as imp;

pub struct ProcessOutput {
    #[cfg(target_os = "windows")]
    inner: imp::ProcessOutput,
}

impl Read for ProcessOutput {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        #[cfg(target_os = "linux")]
        unimplemented!();

        #[cfg(target_os = "windows")]
        return self.inner.read(buf);
    }
}

pub struct ChildProcess {
    #[cfg(target_os = "windows")]
    inner: imp::ChildProcess,
}

impl ChildProcess {
    pub fn take_output(&mut self) -> Option<ProcessOutput> {
        #[cfg(target_os = "linux")]
        unimplemented!();

        #[cfg(target_os = "windows")]
        return self
            .inner
            .take_output()
            .map(|inner| ProcessOutput { inner });
    }

    pub fn inject_at_oep(
        &mut self,
        dll_path: &str,
        init_fn_name: &str,
        argument_bytes: Option<&[u8]>,
    ) -> Result<u32, Box<dyn std::error::Error>> {
        #[cfg(target_os = "linux")]
        unimplemented!();

        #[cfg(target_os = "windows")]
        return self
            .inner
            .inject_at_oep(dll_path, init_fn_name, argument_bytes);
    }

    pub fn wait(&mut self) -> Result<u32, Box<dyn std::error::Error>> {
        #[cfg(target_os = "linux")]
        unimplemented!();

        #[cfg(target_os = "windows")]
        return self.inner.wait();
    }

    pub fn terminate(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        #[cfg(target_os = "linux")]
        unimplemented!();

        #[cfg(target_os = "windows")]
        return self.inner.terminate();
    }
}

pub fn create_suspended_process(
    name: &str,
    directory: &str,
) -> Result<ChildProcess, Box<dyn std::error::Error>> {
    #[cfg(target_os = "linux")]
    unimplemented!();

    #[cfg(target_os = "windows")]
    {
        let inner = imp::create_suspended_process(name, directory)?;
        return Ok(ChildProcess { inner });
    }
}

pub fn create_suspended_process_with_output(
    name: &str,
    directory: &str,
) -> Result<ChildProcess, Box<dyn std::error::Error>> {
    #[cfg(target_os = "linux")]
    unimplemented!();

    #[cfg(target_os = "windows")]
    {
        let inner = imp::create_suspended_process_with_output(name, directory)?;
        return Ok(ChildProcess { inner });
    }
}
