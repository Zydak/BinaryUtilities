use std::mem::zeroed;
#[cfg(target_arch = "x86_64")]
use std::sync::OnceLock;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Diagnostics::Debug::{CONTEXT, GetThreadContext};

use windows::Win32::System::Threading::*;

#[cfg(target_arch = "x86_64")]
use windows::Win32::System::Diagnostics::Debug::{
    CONTEXT_CONTROL_AMD64, WOW64_CONTEXT, WOW64_CONTEXT_CONTROL, Wow64GetThreadContext,
};
#[cfg(target_arch = "x86_64")]
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
#[cfg(target_arch = "x86_64")]
use windows::Win32::System::Threading::IsWow64Process;
#[cfg(target_arch = "x86_64")]
use windows::core::{s, w};

#[cfg(target_arch = "x86")]
use windows::Win32::System::Diagnostics::Debug::CONTEXT_CONTROL_X86;

#[cfg(target_arch = "x86_64")]
#[repr(C, align(16))]
struct AlignedContext(CONTEXT);

#[derive(Copy, Clone)]
pub enum ThreadMode {
    Native,
    #[cfg(target_arch = "x86_64")]
    Wow64,
}

#[cfg(target_arch = "x86_64")]
type Wow64SuspendThreadFn = unsafe extern "system" fn(HANDLE) -> u32;

// This is annoying as fuck, when we want to suspend a 32bit process from a 64bit one, we have to call wow64_suspend instead of suspend
// the problem is that wine doesn't implement this function for whatever reason, it just handles suspend. So if this function returns None
// we have to call normal suspend because we're on wine. If it returns normal address then we're on windows
#[cfg(target_arch = "x86_64")]
fn resolve_wow64_suspend_thread() -> Option<Wow64SuspendThreadFn> {
    static FN: OnceLock<Option<Wow64SuspendThreadFn>> = OnceLock::new();
    *FN.get_or_init(|| unsafe {
        let k32 = GetModuleHandleW(w!("kernel32.dll")).ok()?;
        let proc = GetProcAddress(k32, s!("Wow64SuspendThread"))?;
        Some(std::mem::transmute::<
            unsafe extern "system" fn() -> isize,
            Wow64SuspendThreadFn,
        >(proc))
    })
}

impl ThreadMode {
    pub fn detect(process: HANDLE) -> Result<Self, Box<dyn std::error::Error>> {
        #[cfg(target_arch = "x86_64")]
        {
            let mut is_wow64 = Default::default();
            unsafe { IsWow64Process(process, &mut is_wow64) }
                .map_err(|e| format!("IsWow64Process failed: {e}"))?;
            Ok(if is_wow64.as_bool() {
                Self::Wow64
            } else {
                Self::Native
            })
        }

        #[cfg(target_arch = "x86")]
        {
            let _ = process;
            Ok(Self::Native)
        }
    }

    pub fn suspend(self, thread: HANDLE) -> Result<(), Box<dyn std::error::Error>> {
        let prev = match self {
            Self::Native => unsafe { SuspendThread(thread) },
            #[cfg(target_arch = "x86_64")]
            Self::Wow64 => match resolve_wow64_suspend_thread() {
                Some(wow64_suspend) => unsafe { wow64_suspend(thread) },
                None => unsafe { SuspendThread(thread) }, // wine fallback
            },
        };
        if prev == u32::MAX {
            return Err(
                format!("SuspendThread failed: {}", std::io::Error::last_os_error()).into(),
            );
        }
        Ok(())
    }

    pub fn get_ip(self, thread: HANDLE) -> Result<usize, Box<dyn std::error::Error>> {
        #[cfg(target_arch = "x86_64")]
        match self {
            Self::Wow64 => {
                let mut ctx: WOW64_CONTEXT = unsafe { zeroed() };
                ctx.ContextFlags = WOW64_CONTEXT_CONTROL;
                unsafe { Wow64GetThreadContext(thread, &mut ctx) }
                    .map_err(|e| format!("Wow64GetThreadContext failed: {e}"))?;
                Ok(ctx.Eip as usize)
            }
            Self::Native => {
                let mut ctx = AlignedContext(unsafe { zeroed() });
                ctx.0.ContextFlags = CONTEXT_CONTROL_AMD64;
                unsafe { GetThreadContext(thread, &mut ctx.0) }
                    .map_err(|e| format!("GetThreadContext failed: {e}"))?;
                Ok(ctx.0.Rip as usize)
            }
        }

        #[cfg(target_arch = "x86")]
        {
            let mut ctx: CONTEXT = unsafe { zeroed() };
            ctx.ContextFlags = CONTEXT_CONTROL_X86;
            unsafe { GetThreadContext(thread, &mut ctx) }
                .map_err(|e| format!("GetThreadContext failed: {e}"))?;
            Ok(ctx.Eip as usize)
        }
    }
}
