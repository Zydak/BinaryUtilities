use bin_utils::scanner;

#[cfg(target_arch = "x86")]
use std::arch::x86::*;
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;
use std::hint::black_box;
use std::time::Instant;

fn main() {
    const ITERATIONS: usize = 10;

    let signature = "C0 EB 21 49 83 3F 00 0F 9F C0 EB 18 48 8B 43 30 84 D2 74 08 49 3B 07 0F 9C C0 EB 08 48 C1 E8 3F";

    let code = std::fs::read("PUKEY.exe").expect("Failed to read the file");

    let offset = 0x05B00600;
    let data_size_mb = code.len() as f64 / 1024.0 / 1024.0;
    println!("Data size: {data_size_mb} MB");
    println!("Expected offset: {offset}");

    let start = Instant::now();

    for _ in 0..ITERATIONS {
        let result =
            scanner::legacy::scan_naive(black_box(&code), black_box(&signature.as_bytes()));

        assert_eq!(result, vec![offset]);
        black_box(result);
    }

    let naive_time = start.elapsed();

    let start = Instant::now();

    for _ in 0..ITERATIONS {
        let result = scanner::legacy::scan_mask(black_box(&code), black_box(&signature.as_bytes()));

        assert_eq!(result, vec![offset]);
        black_box(result);
    }

    let masked_time = start.elapsed();

    let start = Instant::now();

    for _ in 0..ITERATIONS {
        let result = scanner::legacy::scan_sse2(black_box(&code), black_box(&signature.as_bytes()));

        assert_eq!(result, vec![offset]);
        black_box(result);
    }

    let sse2_time = start.elapsed();

    let start = Instant::now();

    for _ in 0..ITERATIONS {
        let result = scanner::legacy::scan_sse2_double_anchor(
            black_box(&code),
            black_box(&signature.as_bytes()),
        );

        assert_eq!(result, vec![offset]);
        black_box(result);
    }

    let sse2_double_time = start.elapsed();

    let start = Instant::now();
    if is_x86_feature_detected!("avx2") {
        for _ in 0..ITERATIONS {
            let result =
                scanner::legacy::scan_avx2(black_box(&code), black_box(&signature.as_bytes()));

            assert_eq!(result, vec![offset]);
            black_box(result);
        }
    }
    let avx2_time = start.elapsed();

    let start = Instant::now();
    if is_x86_feature_detected!("avx2") {
        for _ in 0..ITERATIONS {
            let result = scanner::legacy::scan_avx2_double_anchor(
                black_box(&code),
                black_box(&signature.as_bytes()),
            );

            assert_eq!(result, vec![offset]);
            black_box(result);
        }
    }
    let avx2_double_time = start.elapsed();

    let start = Instant::now();

    for _ in 0..ITERATIONS {
        let result =
            scanner::scan_sse2_double_anchor(black_box(&code), black_box(&signature.as_bytes()));

        assert_eq!(result, vec![offset]);
        black_box(result);
    }

    let sse2_double_optimized = start.elapsed();

    let start = Instant::now();

    if is_x86_feature_detected!("avx2") {
        for _ in 0..ITERATIONS {
            let result = scanner::scan_avx2_double_anchor(
                black_box(&code),
                black_box(&signature.as_bytes()),
            );

            assert_eq!(result, vec![offset]);
            black_box(result);
        }
    }

    let avx2_double_optimized = start.elapsed();

    println!("\n--- Results ---");

    let fields = [
        ("Naive", naive_time),
        ("Masked", masked_time),
        ("SSE2", sse2_time),
        ("SSE2 Double Anchor", sse2_double_time),
        ("AVX2", avx2_time),
        ("AVX2 Double Anchor", avx2_double_time),
        ("SSE2 Optimized", sse2_double_optimized),
        ("AVX2 Optimized", avx2_double_optimized),
    ];

    for field_main in &fields {
        println!(
            "{}: {:?} total, {:?} average, throughput: {:.2} GB/s",
            field_main.0,
            field_main.1,
            field_main.1 / ITERATIONS as u32,
            data_size_mb / ((field_main.1 / ITERATIONS as u32).as_micros() as f64 / 1e3)
        );

        for field in &fields {
            println!(
                "Speedup from {}: {:.2}",
                field.0,
                field.1.as_secs_f64() / field_main.1.as_secs_f64()
            );
        }
        println!("");
    }

    if is_x86_feature_detected!("avx2") {
        let mut best = f64::MAX;
        for _ in 0..20 {
            let t = Instant::now();
            let r = unsafe { read_all(black_box(&code)) };
            black_box(r);
            best = best.min(t.elapsed().as_nanos() as f64);
        }
        println!(
            "MAX POSSIBLE SPEED: {:.2} ms, {:.2} GB/s",
            best / 1e6,
            data_size_mb / (best / 1e6)
        );
    }

    let mut best = f64::MAX;
    for _ in 0..20 {
        let t = Instant::now();
        let r = scanner::scan(&code, signature);
        black_box(r);
        best = best.min(t.elapsed().as_nanos() as f64);
    }
    println!(
        "BEST SPEED: {:.2} ms, {:.2} GB/s",
        best / 1e6,
        data_size_mb / (best / 1e6)
    );
}

#[target_feature(enable = "avx2")]
fn read_all(buf: &[u8]) -> __m256i {
    let p = buf.as_ptr();
    let mut a0 = _mm256_setzero_si256();
    let mut a1 = _mm256_setzero_si256();
    let mut a2 = _mm256_setzero_si256();
    let mut a3 = _mm256_setzero_si256();
    let mut i = 0;
    while i + 128 <= buf.len() {
        a0 = _mm256_or_si256(a0, unsafe {
            _mm256_loadu_si256(p.add(i) as *const __m256i)
        });
        a1 = _mm256_or_si256(a1, unsafe {
            _mm256_loadu_si256(p.add(i + 32) as *const __m256i)
        });
        a2 = _mm256_or_si256(a2, unsafe {
            _mm256_loadu_si256(p.add(i + 64) as *const __m256i)
        });
        a3 = _mm256_or_si256(a3, unsafe {
            _mm256_loadu_si256(p.add(i + 96) as *const __m256i)
        });
        i += 128;
    }
    _mm256_or_si256(_mm256_or_si256(a0, a1), _mm256_or_si256(a2, a3))
}
