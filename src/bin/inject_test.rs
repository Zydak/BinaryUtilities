#[cfg(windows)]
fn main() {
    let dll_path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/target/i686-pc-windows-gnu/debug/test_dll.dll"
    );

    let mut child =
        bin_utils::process::remote::create_suspended_process("GoldVeinLauncher.exe", ".").unwrap();

    let init_ret = child.inject_at_oep(dll_path, "mod_init", None).unwrap();
    if init_ret != 0 {
        println!("INIT_MOD RETURNED NON ZERO!!!");
    }

    println!("Injected!");
    let _ = std::io::stdin().read_line(&mut String::new());
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Windows only");
}
