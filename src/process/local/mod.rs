#[cfg(target_os = "linux")]
use super::linux::local as imp;
#[cfg(target_os = "windows")]
use super::windows::local as imp;

#[derive(Debug)]
pub struct Section {
    pub name: String,
    pub data: &'static [u8],
}

pub fn get_sections(module_name: Option<&str>) -> Result<Vec<Section>, Box<dyn std::error::Error>> {
    #[cfg(target_os = "linux")]
    unimplemented!();

    #[cfg(target_os = "windows")]
    return imp::get_sections(module_name);
}
