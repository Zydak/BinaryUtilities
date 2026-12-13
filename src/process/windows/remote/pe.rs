use std::ffi::c_void;

#[cfg(target_arch = "x86_64")]
use windows::Wdk::System::Threading::ProcessWow64Information;
use windows::Wdk::System::Threading::{NtQueryInformationProcess, ProcessBasicInformation};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Diagnostics::Debug::{
    IMAGE_DIRECTORY_ENTRY_EXPORT, IMAGE_FILE_HEADER, IMAGE_NT_HEADERS32, IMAGE_NT_HEADERS64,
    IMAGE_NT_OPTIONAL_HDR32_MAGIC, IMAGE_NT_OPTIONAL_HDR64_MAGIC, IMAGE_OPTIONAL_HEADER_MAGIC,
};
use windows::Win32::System::SystemServices::{
    IMAGE_DOS_HEADER, IMAGE_DOS_SIGNATURE, IMAGE_EXPORT_DIRECTORY, IMAGE_NT_SIGNATURE,
};
use windows::Win32::System::Threading::PROCESS_BASIC_INFORMATION;

use super::memory::{read_remote, read_remote_cstr, read_remote_utf16};
use super::thread_mode::ThreadMode;

#[cfg(target_pointer_width = "64")]
const PEB_IMAGE_BASE_OFFSET: usize = 0x10;
#[cfg(target_pointer_width = "32")]
const PEB_IMAGE_BASE_OFFSET: usize = 0x08;

pub enum PeBitness {
    Bit32(IMAGE_NT_HEADERS32),
    Bit64(IMAGE_NT_HEADERS64),
}

pub fn read_remote_nt_headers(
    process: HANDLE,
    image_base: usize,
) -> Result<PeBitness, Box<dyn std::error::Error>> {
    let dos: IMAGE_DOS_HEADER = read_remote(process, image_base)?;
    if dos.e_magic != IMAGE_DOS_SIGNATURE || dos.e_lfanew < 0 {
        return Err("Invlaid Dos Signature".into());
    }

    let nt_addr = image_base + dos.e_lfanew as usize;

    // Validate "PE\0\0" signature
    let sig: u32 = read_remote(process, nt_addr)?;
    if sig != IMAGE_NT_SIGNATURE {
        return Err("Invlaid NT Signature".into());
    }

    // Check OptionalHeader.Magic at nt_addr + 24, identical offset in PE32 and PE32+, dictates
    // whether the process is 32 or 64 bit
    let magic_offset = size_of::<u32>() + size_of::<IMAGE_FILE_HEADER>();
    let magic: IMAGE_OPTIONAL_HEADER_MAGIC = read_remote(process, nt_addr + magic_offset)?;

    match magic {
        IMAGE_NT_OPTIONAL_HDR32_MAGIC => {
            let nt32: IMAGE_NT_HEADERS32 = read_remote(process, nt_addr)?;
            Ok(PeBitness::Bit32(nt32))
        }
        IMAGE_NT_OPTIONAL_HDR64_MAGIC => {
            let nt64: IMAGE_NT_HEADERS64 = read_remote(process, nt_addr)?;
            Ok(PeBitness::Bit64(nt64))
        }
        _ => Err("Invorrect PE32 magic???".into()),
    }
}

pub fn find_remote_image_base_and_oep(
    process: HANDLE,
) -> Result<(usize, usize), Box<dyn std::error::Error>> {
    let mut pbi = PROCESS_BASIC_INFORMATION::default();
    let mut return_len = 0u32;

    unsafe {
        NtQueryInformationProcess(
            process,
            ProcessBasicInformation,
            (&mut pbi as *mut PROCESS_BASIC_INFORMATION).cast::<c_void>(),
            size_of::<PROCESS_BASIC_INFORMATION>() as u32,
            &mut return_len,
        )
        .ok()?;
    }

    if pbi.PebBaseAddress.is_null() {
        return Err("Failed to get PEB Base Address????".into());
    }

    let peb_addr = pbi.PebBaseAddress as usize;
    let image_base: usize = read_remote(process, peb_addr + PEB_IMAGE_BASE_OFFSET)?;

    let headers = read_remote_nt_headers(process, image_base)?;
    let entry_rva = match headers {
        PeBitness::Bit32(header) => header.OptionalHeader.AddressOfEntryPoint,
        PeBitness::Bit64(header) => header.OptionalHeader.AddressOfEntryPoint,
    };

    let oep = image_base + entry_rva as usize;
    Ok((image_base, oep))
}

pub fn get_remote_fn_address(
    process: HANDLE,
    dll_base: usize,
    export_name: &str,
) -> Result<Option<usize>, Box<dyn std::error::Error>> {
    let nt = read_remote_nt_headers(process, dll_base)?;

    let export_dir_entry = match nt {
        PeBitness::Bit32(h) => {
            h.OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_EXPORT.0 as usize]
        }
        PeBitness::Bit64(h) => {
            h.OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_EXPORT.0 as usize]
        }
    };

    if export_dir_entry.VirtualAddress == 0 || export_dir_entry.Size == 0 {
        return Ok(None);
    }

    let export_rva = export_dir_entry.VirtualAddress;
    let export_end = export_rva + export_dir_entry.Size;
    let export_dir: IMAGE_EXPORT_DIRECTORY = read_remote(process, dll_base + export_rva as usize)?;

    let names_base = dll_base + export_dir.AddressOfNames as usize;
    let ordinals_base = dll_base + export_dir.AddressOfNameOrdinals as usize;
    let funcs_base = dll_base + export_dir.AddressOfFunctions as usize;

    for i in 0..export_dir.NumberOfNames as usize {
        let name_rva: u32 = read_remote(process, names_base + i * 4)?;
        let name = read_remote_cstr(process, dll_base + name_rva as usize, 256)?;

        if name == export_name {
            let ordinal: u16 = read_remote(process, ordinals_base + i * 2)?;
            let fn_rva: u32 = read_remote(process, funcs_base + ordinal as usize * 4)?;

            // Guard against forwarded exports
            if fn_rva >= export_rva && fn_rva < export_end {
                return Err(format!(
                    "Export '{export_name}' is forwarded and not directly callable"
                )
                .into());
            }

            return Ok(Some(dll_base + fn_rva as usize));
        }
    }

    Ok(None)
}

fn read_remote_ptr(process: HANDLE, addr: usize, is_64bit: bool) -> Result<usize, String> {
    if is_64bit {
        read_remote::<u64>(process, addr).map(|v| v as usize)
    } else {
        read_remote::<u32>(process, addr).map(|v| v as usize)
    }
}

fn query_peb_basic(process: HANDLE) -> Result<usize, Box<dyn std::error::Error>> {
    let mut pbi = PROCESS_BASIC_INFORMATION::default();
    let mut return_len = 0u32;

    unsafe {
        NtQueryInformationProcess(
            process,
            ProcessBasicInformation,
            (&mut pbi as *mut PROCESS_BASIC_INFORMATION).cast::<c_void>(),
            size_of::<PROCESS_BASIC_INFORMATION>() as u32,
            &mut return_len,
        )
        .ok()?;
    }

    if pbi.PebBaseAddress.is_null() {
        return Err("Failed to get PEB Base Address".into());
    }
    Ok(pbi.PebBaseAddress as usize)
}

#[cfg(target_arch = "x86_64")]
fn query_peb_wow64(process: HANDLE) -> Result<usize, Box<dyn std::error::Error>> {
    let mut wow64_peb: usize = 0;
    let mut return_len = 0u32;

    unsafe {
        NtQueryInformationProcess(
            process,
            ProcessWow64Information,
            (&mut wow64_peb as *mut usize).cast::<c_void>(),
            size_of::<usize>() as u32,
            &mut return_len,
        )
        .ok()?;
    }

    if wow64_peb == 0 {
        return Err("ProcessWow64Information returned null PEB32".into());
    }
    Ok(wow64_peb)
}

// Of course we could use CreateToolhelp32Snapshot to find this like a normal person, but of course wine doesn't handle that function when
// it's called from x64 binary for x86 target. So we have to walk this shit manually
pub fn find_remote_module_base(
    process: HANDLE,
    dll_name: &str,
) -> Result<Option<usize>, Box<dyn std::error::Error>> {
    let (peb_addr, is_64bit) = match ThreadMode::detect(process)? {
        #[cfg(target_arch = "x86_64")]
        ThreadMode::Wow64 => (query_peb_wow64(process)?, false),
        ThreadMode::Native => (query_peb_basic(process)?, cfg!(target_arch = "x86_64")),
    };

    let (ldr_offset, in_mem_list_offset, in_mem_links_offset, dll_base_offset, base_name_offset) =
        if is_64bit {
            (0x18usize, 0x20usize, 0x10usize, 0x30usize, 0x58usize)
        } else {
            (0x0Cusize, 0x14usize, 0x08usize, 0x18usize, 0x2Cusize)
        };
    let unicode_buf_offset = if is_64bit { 8usize } else { 4usize };

    let ldr_addr = read_remote_ptr(process, peb_addr + ldr_offset, is_64bit)?;
    if ldr_addr == 0 {
        return Ok(None);
    }

    let list_head = ldr_addr + in_mem_list_offset;
    let mut link = read_remote_ptr(process, list_head, is_64bit)?;

    for _ in 0..4096 {
        if link == 0 || link == list_head {
            break;
        }

        let entry_addr = link - in_mem_links_offset;
        let dll_base = read_remote_ptr(process, entry_addr + dll_base_offset, is_64bit)?;
        let name_len = read_remote::<u16>(process, entry_addr + base_name_offset)? as usize;
        let name_buf = read_remote_ptr(
            process,
            entry_addr + base_name_offset + unicode_buf_offset,
            is_64bit,
        )?;

        if dll_base != 0 && name_len > 0 && name_buf != 0 {
            let name = read_remote_utf16(process, name_buf, name_len)?;
            if name.eq_ignore_ascii_case(dll_name) {
                return Ok(Some(dll_base));
            }
        }

        link = read_remote_ptr(process, link, is_64bit)?;
    }

    Ok(None)
}
