#[cfg(windows)]
fn main() {
    let dll_path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/target/i686-pc-windows-gnu/debug/test_dll.dll"
    );

    let _child = bin_utils::process::remote::spawn_and_trap_remote_process(
        "GoldVeinLauncher.exe",
        ".",
        dll_path,
        "mod_init",
    )
    .unwrap();

    println!("Injected!");
    // `_child` stays alive until you press Enter, then Drop terminates it
    let _ = std::io::stdin().read_line(&mut String::new());
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Windows only");
}
