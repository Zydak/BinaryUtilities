use std::hint::black_box;
use std::time::Instant;

fn main() {
    const DATA_SIZE: usize = 8 * 1024 * 1024;
    const ITERATIONS: usize = 5;

    let signature = "48 8B 45 ?? 48 89 45 ?? 48 83 EC 20";

    // Generate deterministic pseudo-random data.
    let mut code = vec![0u8; DATA_SIZE];
    let mut seed: u64 = 123456789;

    for byte in code.iter_mut() {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;

        *byte = seed as u8;
    }

    // Insert our signature near the end.
    let offset = DATA_SIZE - 32;

    let sample: [u8; 12] = [
        0x48, 0x8B, 0x45, 0x11, 0x48, 0x89, 0x45, 0x22, 0x48, 0x83, 0xEC, 0x20,
    ];

    code[offset..offset + sample.len()].copy_from_slice(&sample);

    println!("Buffer size: {} MiB", DATA_SIZE / 1024 / 1024);
    println!("Expected offset: {offset}");

    // Benchmark naive scanner.
    let start = Instant::now();

    for _ in 0..ITERATIONS {
        let result = scan_naive(black_box(&code), black_box(&signature.as_bytes()));

        assert_eq!(result, Some(offset));
        black_box(result);
    }

    let naive_time = start.elapsed();

    // Benchmark pre-parsed scanner.
    let start = Instant::now();

    for _ in 0..ITERATIONS {
        let result = scan_mask(black_box(&code), black_box(&signature.as_bytes()));

        assert_eq!(result, Some(offset));
        black_box(result);
    }

    let pattern_time = start.elapsed();

    println!("\n--- Results ---");

    println!(
        "Naive:      {:?} total, {:?} average",
        naive_time,
        naive_time / ITERATIONS as u32
    );

    println!(
        "Pre-parsed: {:?} total, {:?} average",
        pattern_time,
        pattern_time / ITERATIONS as u32
    );

    println!(
        "Speedup: {:.2}x",
        naive_time.as_secs_f64() / pattern_time.as_secs_f64()
    );
}

fn hex_pair_to_u8(data: &[u8]) -> Result<u8, Box<dyn std::error::Error>> {
    return Ok(u8::from_str_radix(std::str::from_utf8(data)?, 16)?);
}

fn scan_naive(code: &[u8], pattern: &[u8]) -> Option<usize> {
    if pattern.len() <= 0 || code.len() <= 0 {
        return None;
    }

    'code: for code_cursor in 0..code.len() {
        let mut pattern_cursor = 0;
        let mut match_index = 0;
        while pattern_cursor < pattern.len() {
            if pattern[pattern_cursor] == b' ' {
                pattern_cursor += 1;
                continue;
            }

            if pattern[pattern_cursor] == b'?' {
                if pattern[pattern_cursor + 1] == b'?' {
                    pattern_cursor += 1;
                }
                pattern_cursor += 1;
                match_index += 1;
                continue;
            }

            let pair = &pattern[pattern_cursor..=pattern_cursor + 1];
            let value = hex_pair_to_u8(pair).unwrap();
            if code[code_cursor + match_index] != value {
                continue 'code;
            }
            match_index += 1;
            pattern_cursor += 2;
        }
        return Some(code_cursor);
    }
    return None;
}

fn parse_pattern(pattern: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let mut wildcard_mask: Vec<u8> = Vec::new();
    let mut pattern_mask: Vec<u8> = Vec::new();

    let mut pattern_cursor = 0;
    while pattern_cursor < pattern.len() {
        if pattern[pattern_cursor] == b' ' {
            pattern_cursor += 1;
            continue;
        }

        if pattern[pattern_cursor] == b'?' {
            wildcard_mask.push(0);
            pattern_mask.push(0);

            if pattern[pattern_cursor + 1] == b'?' {
                pattern_cursor += 1;
            }

            pattern_cursor += 1;
            continue;
        }

        let value = hex_pair_to_u8(&pattern[pattern_cursor..=pattern_cursor + 1]).unwrap();
        pattern_mask.push(value);
        wildcard_mask.push(0xFF);
        pattern_cursor += 2;
    }

    return (wildcard_mask, pattern_mask);
}

fn scan_mask(code: &[u8], pattern: &[u8]) -> Option<usize> {
    if pattern.len() <= 0 || code.len() <= 0 {
        return None;
    }

    let (wildcard_mask, pattern_mask) = parse_pattern(&pattern);

    if pattern_mask.len() > code.len() {
        return None;
    }

    let mut code_cursor = 0;
    'code: while code_cursor <= code.len() - pattern_mask.len() {
        let mut pattern_cursor = 0;
        while pattern_cursor < pattern_mask.len() {
            if (code[code_cursor + pattern_cursor] & wildcard_mask[pattern_cursor])
                != pattern_mask[pattern_cursor]
            {
                code_cursor += 1;
                continue 'code;
            }
            pattern_cursor += 1;
        }
        return Some(code_cursor);
    }

    return None;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(test)]
    mod tests {
        use super::*;

        const CODE: [u8; 9] = [0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x31, 0xC0, 0x90];

        fn test_both(code: &[u8], signature: &str, expected: Option<usize>) {
            // Naive implementation
            assert_eq!(
                scan_naive(code, &signature.as_bytes()),
                expected,
                "Naive scanner failed"
            );

            assert_eq!(
                scan_mask(code, &signature.as_bytes()),
                expected,
                "Pre-parsed scanner failed"
            );
        }

        #[test]
        fn test_exact_match() {
            test_both(&CODE, "83 EC 10", Some(3));
        }

        #[test]
        fn test_wildcard_match() {
            test_both(&CODE, "83 EC ?? 31 C0", Some(3));
        }

        #[test]
        fn test_no_match() {
            test_both(&CODE, "AA BB CC", None);
        }

        #[test]
        fn test_pattern_too_large() {
            test_both(&CODE, "AA BB CC DD EE FF AA BB CC DD", None);
        }

        #[test]
        fn test_empty_pattern() {
            test_both(&CODE, "", None);
        }
    }
}
