use pattern_scanner::scanner;

use std::hint::black_box;
use std::time::Instant;

fn main() {
    const DATA_SIZE: usize = 8 * 1024 * 1024;
    const ITERATIONS: usize = 5;

    let signature = "48 8B 45 ?? 48 89 45 ?? 48 83 EC 20";

    let mut code = vec![0u8; DATA_SIZE];
    let mut seed: u64 = 123456789;

    for byte in code.iter_mut() {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;

        *byte = seed as u8;
    }

    let offset = DATA_SIZE - 32;

    let sample: [u8; 12] = [
        0x48, 0x8B, 0x45, 0x11, 0x48, 0x89, 0x45, 0x22, 0x48, 0x83, 0xEC, 0x20,
    ];

    code[offset..offset + sample.len()].copy_from_slice(&sample);

    println!("Buffer size: {} MiB", DATA_SIZE / 1024 / 1024);
    println!("Expected offset: {offset}");

    let start = Instant::now();

    for _ in 0..ITERATIONS {
        let result = scanner::scan_naive(black_box(&code), black_box(&signature.as_bytes()));

        assert_eq!(result, Some(offset));
        black_box(result);
    }

    let naive_time = start.elapsed();

    let start = Instant::now();

    for _ in 0..ITERATIONS {
        let result = scanner::scan_mask(black_box(&code), black_box(&signature.as_bytes()));

        assert_eq!(result, Some(offset));
        black_box(result);
    }

    let pattern_time = start.elapsed();

    let mut sse2_time = pattern_time; // just fucking whatever so the borrow checker is happy
    if is_x86_feature_detected!("sse2") {
        let start = Instant::now();

        for _ in 0..ITERATIONS {
            let result = scanner::scan_sse2(black_box(&code), black_box(&signature.as_bytes()));

            assert_eq!(result, Some(offset));
            black_box(result);
        }

        sse2_time = start.elapsed();
    }

    println!("\n--- Results ---");

    println!(
        "Naive:\t\t{:?} total, {:?} average",
        naive_time,
        naive_time / ITERATIONS as u32
    );

    println!(
        "Pre-parsed:\t{:?} total, {:?} average",
        pattern_time,
        pattern_time / ITERATIONS as u32
    );

    println!(
        "Speedup: {:.2}x",
        naive_time.as_secs_f64() / pattern_time.as_secs_f64()
    );

    if is_x86_feature_detected!("sse2") {
        println!(
            "SSE2:\t\t{:?} total, {:?} average",
            sse2_time,
            sse2_time / ITERATIONS as u32
        );

        println!(
            "Speedup from naive: {:.2}x\nSpeedup from pattern: {:.2}x",
            naive_time.as_secs_f64() / sse2_time.as_secs_f64(),
            pattern_time.as_secs_f64() / sse2_time.as_secs_f64()
        );
    } else {
        println!("SSE2 UNSUPPORTED!");
    }
}
