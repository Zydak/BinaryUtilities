use std::time::Duration;

use bin_utils::process::{local, remote};

fn main() {
    let sections = local::get_sections(None).unwrap();

    for section in sections {
        println!("{}", section.name);
    }

    let mut process = remote::create_suspended_process("GoldVeinLauncher.exe", ".").unwrap();

    std::thread::sleep(Duration::from_millis(1000));

    process.terminate().unwrap();
}
