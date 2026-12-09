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

        assert_eq!(result, vec![offset]);
        black_box(result);
    }

    let naive_time = start.elapsed();

    let start = Instant::now();

    for _ in 0..ITERATIONS {
        let result = scanner::scan_mask(black_box(&code), black_box(&signature.as_bytes()));

        assert_eq!(result, vec![offset]);
        black_box(result);
    }

    let masked_time = start.elapsed();

    let start = Instant::now();

    for _ in 0..ITERATIONS {
        let result = scanner::scan_sse2(black_box(&code), black_box(&signature.as_bytes()));

        assert_eq!(result, vec![offset]);
        black_box(result);
    }

    let sse2_time = start.elapsed();

    let start = Instant::now();

    for _ in 0..ITERATIONS {
        let result = scanner::scan_sse2_double_anchor(black_box(&code), black_box(&signature.as_bytes()));

        assert_eq!(result, vec![offset]);
        black_box(result);
    }

    let sse2_double_time = start.elapsed();

    let mut avx2_time = masked_time; // just fucking whatever so the borrow checker is happy
    if is_x86_feature_detected!("avx2") {
        let start = Instant::now();

        for _ in 0..ITERATIONS {
            let result = scanner::scan_avx2(black_box(&code), black_box(&signature.as_bytes()));

            assert_eq!(result, vec![offset]);
            black_box(result);
        }

        avx2_time = start.elapsed();
    }

    let mut avx2_double_time = masked_time; // just fucking whatever so the borrow checker is happy
    if is_x86_feature_detected!("avx2") {
        let start = Instant::now();

        for _ in 0..ITERATIONS {
            let result = scanner::scan_avx2_double_anchor(black_box(&code), black_box(&signature.as_bytes()));

            assert_eq!(result, vec![offset]);
            black_box(result);
        }

        avx2_double_time = start.elapsed();
    }

    println!("\n--- Results ---");

    println!(
        "Naive: {:?} total, {:?} average",
        naive_time,
        naive_time / ITERATIONS as u32
    );

    println!(
            "Speedup from naive: {:.2}x\nSpeedup from masked: {:.2}x\nSpeedup from SSE2: {:.2}x\nSpeedup from SSE2 Double: {:.2}x\nSpeedup from AVX2: {:.2}x\nSpeedup from AVX2 Double: {:.2}x",
            naive_time.as_secs_f64() / naive_time.as_secs_f64(),
            masked_time.as_secs_f64() / naive_time.as_secs_f64(),
            sse2_time.as_secs_f64() / naive_time.as_secs_f64(),
            sse2_double_time.as_secs_f64() / naive_time.as_secs_f64(),
            avx2_time.as_secs_f64() / naive_time.as_secs_f64(),
            avx2_double_time.as_secs_f64() / naive_time.as_secs_f64()
        );

    println!(
        "\nMasked: {:?} total, {:?} average",
        masked_time,
        masked_time / ITERATIONS as u32
    );

    println!(
            "Speedup from naive: {:.2}x\nSpeedup from masked: {:.2}x\nSpeedup from SSE2: {:.2}x\nSpeedup from SSE2 Double: {:.2}x\nSpeedup from AVX2: {:.2}x\nSpeedup from AVX2 Double: {:.2}x",
            naive_time.as_secs_f64() / masked_time.as_secs_f64(),
            masked_time.as_secs_f64() / masked_time.as_secs_f64(),
            sse2_time.as_secs_f64() / masked_time.as_secs_f64(),
            sse2_double_time.as_secs_f64() / masked_time.as_secs_f64(),
            avx2_time.as_secs_f64() / masked_time.as_secs_f64(),
            avx2_double_time.as_secs_f64() / masked_time.as_secs_f64()
        );

    println!(
        "\nSSE2: {:?} total, {:?} average",
        sse2_time,
        sse2_time / ITERATIONS as u32
    );

    println!(
            "Speedup from naive: {:.2}x\nSpeedup from masked: {:.2}x\nSpeedup from SSE2: {:.2}x\nSpeedup from SSE2 Double: {:.2}x\nSpeedup from AVX2: {:.2}x\nSpeedup from AVX2 Double: {:.2}x",
            naive_time.as_secs_f64() / sse2_time.as_secs_f64(),
            masked_time.as_secs_f64() / sse2_time.as_secs_f64(),
            sse2_time.as_secs_f64() / sse2_time.as_secs_f64(),
            sse2_double_time.as_secs_f64() / sse2_time.as_secs_f64(),
            avx2_time.as_secs_f64() / sse2_time.as_secs_f64(),
            avx2_double_time.as_secs_f64() / sse2_time.as_secs_f64()
        );

    println!(
        "\nSSE2 DOUBLE: {:?} total, {:?} average",
        sse2_double_time,
        sse2_double_time / ITERATIONS as u32
    );

    println!(
            "Speedup from naive: {:.2}x\nSpeedup from masked: {:.2}x\nSpeedup from SSE2: {:.2}x\nSpeedup from SSE2 Double: {:.2}x\nSpeedup from AVX2: {:.2}x\nSpeedup from AVX2 Double: {:.2}x",
            naive_time.as_secs_f64() / sse2_double_time.as_secs_f64(),
            masked_time.as_secs_f64() / sse2_double_time.as_secs_f64(),
            sse2_time.as_secs_f64() / sse2_double_time.as_secs_f64(),
            sse2_double_time.as_secs_f64() / sse2_double_time.as_secs_f64(),
            avx2_time.as_secs_f64() / sse2_double_time.as_secs_f64(),
            avx2_double_time.as_secs_f64() / sse2_double_time.as_secs_f64()
        );

    if is_x86_feature_detected!("avx2") {
        println!(
            "\nAVX2: {:?} total, {:?} average",
            avx2_time,
            avx2_time / ITERATIONS as u32
        );

        println!(
            "Speedup from naive: {:.2}x\nSpeedup from masked: {:.2}x\nSpeedup from SSE2: {:.2}x\nSpeedup from SSE2 Double: {:.2}x\nSpeedup from AVX2: {:.2}x\nSpeedup from AVX2 Double: {:.2}x",
            naive_time.as_secs_f64() / avx2_time.as_secs_f64(),
            masked_time.as_secs_f64() / avx2_time.as_secs_f64(),
            sse2_time.as_secs_f64() / avx2_time.as_secs_f64(),
            sse2_double_time.as_secs_f64() / avx2_time.as_secs_f64(),
            avx2_time.as_secs_f64() / avx2_time.as_secs_f64(),
            avx2_double_time.as_secs_f64() / avx2_time.as_secs_f64()
        );
    } else {
        println!("AVX2 UNSUPPORTED!");
    }

    if is_x86_feature_detected!("avx2") {
        println!(
            "\nAVX2 DOUBLE: {:?} total, {:?} average",
            avx2_double_time,
            avx2_double_time / ITERATIONS as u32
        );

        println!(
            "Speedup from naive: {:.2}x\nSpeedup from masked: {:.2}x\nSpeedup from SSE2: {:.2}x\nSpeedup from SSE2 Double: {:.2}x\nSpeedup from AVX2: {:.2}x\nSpeedup from AVX2 Double: {:.2}x",
            naive_time.as_secs_f64() / avx2_double_time.as_secs_f64(),
            masked_time.as_secs_f64() / avx2_double_time.as_secs_f64(),
            sse2_time.as_secs_f64() / avx2_double_time.as_secs_f64(),
            sse2_double_time.as_secs_f64() / avx2_double_time.as_secs_f64(),
            avx2_time.as_secs_f64() / avx2_double_time.as_secs_f64(),
            avx2_double_time.as_secs_f64() / avx2_double_time.as_secs_f64()
        );
    } else {
        println!("AVX2 UNSUPPORTED!");
    }
}
