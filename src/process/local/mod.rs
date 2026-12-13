#[derive(Debug)]
pub struct Section {
    pub name: String,
    pub data: &'static [u8],
}

pub fn get_sections(module_name: Option<&str>) -> Result<Vec<Section>, Box<dyn std::error::Error>> {
    #[cfg(target_os = "windows")]
    return super::windows::local::get_sections(module_name);

    #[cfg(not(target_os = "windows"))]
    {
        let _ = module_name;
        unimplemented!("process::local::get_sections is only implemented for Windows")
    }
}
