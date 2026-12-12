use std::ptr;
use std::slice;
use windows::Win32::System::Diagnostics::Debug::IMAGE_SECTION_HEADER;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::SystemServices::{
    IMAGE_DOS_HEADER, IMAGE_DOS_SIGNATURE, IMAGE_NT_SIGNATURE,
};

#[cfg(target_pointer_width = "32")]
use windows::Win32::System::Diagnostics::Debug::IMAGE_NT_HEADERS32 as ImageNtHeaders;
#[cfg(target_pointer_width = "64")]
use windows::Win32::System::Diagnostics::Debug::IMAGE_NT_HEADERS64 as ImageNtHeaders;
use windows::core::HSTRING;

#[derive(Debug)]
pub struct Section {
    pub name: String,
    pub data: &'static [u8],
}

pub fn get_text_section(
    module_name: Option<&str>,
) -> Result<Vec<Section>, Box<dyn std::error::Error>> {
    let mut sections_out = Vec::new();
    unsafe {
        let base = if let Some(name) = module_name {
            GetModuleHandleW(&HSTRING::from(name))?.0 as *const u8
        } else {
            GetModuleHandleW(None)?.0 as *const u8
        };
        if base.is_null() {
            return Err("Invalid modue handle".into());
        }

        let dos_header = &*(base as *const IMAGE_DOS_HEADER);
        if dos_header.e_magic != IMAGE_DOS_SIGNATURE || dos_header.e_lfanew < 0 {
            return Err("Invalid DOS header".into());
        }

        let nt_headers = &*(base.add(dos_header.e_lfanew as usize) as *const ImageNtHeaders);
        if nt_headers.Signature != IMAGE_NT_SIGNATURE {
            return Err("Invalid NTHEADERS".into());
        }

        let section_count = nt_headers.FileHeader.NumberOfSections as usize;
        let optional_header_size = nt_headers.FileHeader.SizeOfOptionalHeader as usize;

        let first_section = ptr::addr_of!(nt_headers.OptionalHeader)
            .cast::<u8>()
            .add(optional_header_size)
            .cast::<IMAGE_SECTION_HEADER>();

        let sections = slice::from_raw_parts(first_section, section_count);

        for section in sections {
            let section_size = section.Misc.VirtualSize as usize;

            if section_size == 0 {
                continue;
            }

            let name_len = section.Name.iter().position(|&b| b == 0).unwrap_or(8);
            let section_name = String::from_utf8_lossy(&section.Name[..name_len]).into_owned();
            let section_va = base.add(section.VirtualAddress as usize);
            let section_data = slice::from_raw_parts(section_va, section_size);

            sections_out.push(Section {
                name: section_name,
                data: section_data,
            });
        }
    }

    return Ok(sections_out);
}
