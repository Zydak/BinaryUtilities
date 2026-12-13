#[cfg(target_arch = "x86")]
use std::arch::x86::*;
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

fn hex_pair_to_u8(data: &[u8]) -> Result<u8, Box<dyn std::error::Error>> {
    return Ok(u8::from_str_radix(std::str::from_utf8(data)?, 16)?);
}

fn parse_pattern_single(pattern: &[u8]) -> Vec<u16> {
    let mut output: Vec<u16> = Vec::new();

    let mut pattern_cursor = 0;
    while pattern_cursor < pattern.len() {
        if pattern[pattern_cursor] == b' ' {
            pattern_cursor += 1;
            continue;
        }

        if pattern[pattern_cursor] == b'?' {
            output.push(0xFF + 1);

            if pattern[pattern_cursor + 1] == b'?' {
                pattern_cursor += 1;
            }

            pattern_cursor += 1;
            continue;
        }

        let value = hex_pair_to_u8(&pattern[pattern_cursor..=pattern_cursor + 1]).unwrap();
        output.push(value as u16);
        pattern_cursor += 2;
    }

    return output;
}

pub fn scan_naive(code: &[u8], pattern: &[u8]) -> Vec<usize> {
    let mut output: Vec<usize> = Vec::new();
    if pattern.len() <= 0 || code.len() <= 0 {
        return output;
    }

    // First pre process the pattern
    let pattern_bytes: Vec<u16> = parse_pattern_single(pattern);

    'code: for code_cursor in 0..code.len() {
        let mut pattern_cursor = 0;
        while pattern_cursor < pattern_bytes.len() {
            // Wildcard, match anything
            if pattern_bytes[pattern_cursor] == 0xFF + 1 {
                pattern_cursor += 1;
                continue;
            }
            if code[code_cursor + pattern_cursor] != pattern_bytes[pattern_cursor] as u8 {
                // Didn't match, continue the outer loop
                continue 'code;
            }
            pattern_cursor += 1;
        }
        // Found a match! push it's index to the output
        output.push(code_cursor);
    }
    return output;
}

fn parse_pattern_split(pattern: &[u8]) -> (Vec<u8>, Vec<u8>) {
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

pub fn scan_mask(code: &[u8], pattern: &[u8]) -> Vec<usize> {
    let mut output = Vec::new();
    if pattern.len() <= 0 || code.len() <= 0 {
        return output;
    }

    let (wildcard_mask, pattern_mask) = parse_pattern_split(&pattern);

    if pattern_mask.len() > code.len() {
        return output;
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
        output.push(code_cursor);
        code_cursor += 1;
    }

    return output;
}

pub fn scan_sse2(code: &[u8], pattern: &[u8]) -> Vec<usize> {
    let mut output = Vec::new();
    if pattern.is_empty() || code.is_empty() {
        return output;
    }

    let pattern_bytes = parse_pattern_single(pattern);
    let pattern_len = pattern_bytes.len();
    if pattern_len > code.len() {
        return output;
    }

    // first non wildcard byte
    let Some(anchor) = pattern_bytes.iter().position(|&w| w != 0xFF + 1) else {
        return scan_mask(code, pattern);
    };

    let anchor_vec = unsafe { _mm_set1_epi8(pattern_bytes[anchor] as i8) };
    let last_possible_start = code.len() - pattern_len;

    let verify_rest = |start: usize| {
        (anchor + 1..pattern_len)
            .all(|i| pattern_bytes[i] == 0xFF + 1 || code[start + i] == pattern_bytes[i] as u8)
    };

    let verify_full = |start: usize| {
        (0..pattern_len)
            .all(|i| pattern_bytes[i] == 0xFF + 1 || code[start + i] == pattern_bytes[i] as u8)
    };

    let mut i = 0;
    while i + 16 < last_possible_start {
        let code_block =
            unsafe { _mm_loadu_si128(code.as_ptr().add(i + anchor) as *const __m128i) };
        let mut hits_vec =
            unsafe { _mm_movemask_epi8(_mm_cmpeq_epi8(code_block, anchor_vec)) } as u32;

        while hits_vec != 0 {
            let start = i + hits_vec.trailing_zeros() as usize;
            if verify_rest(start) {
                output.push(start);
            }
            hits_vec &= hits_vec - 1;
        }
        i += 16;
    }

    // tail that doesn't fit into SSE2
    while i <= last_possible_start {
        if verify_full(i) {
            output.push(i);
        }
        i += 1;
    }
    output
}

pub fn scan_sse2_double_anchor(code: &[u8], pattern: &[u8]) -> Vec<usize> {
    let mut output = Vec::new();
    if pattern.is_empty() || code.is_empty() {
        return output;
    }

    let (wildcard_mask, pattern_mask) = parse_pattern_split(pattern);
    let pattern_len = pattern_mask.len();
    if pattern_len > code.len() {
        return output;
    }

    // first non wildcard byte
    let Some(anchor_first) = wildcard_mask.iter().position(|&w| w != 0) else {
        return scan_mask(code, pattern);
    };
    let anchor_last = wildcard_mask.iter().rposition(|&w| w != 0).unwrap();

    let first_anchor_vec = unsafe { _mm_set1_epi8(pattern_mask[anchor_first] as i8) };
    let last_anchor_vec = unsafe { _mm_set1_epi8(pattern_mask[anchor_last] as i8) };
    let last_possible_start = code.len() - pattern_len;

    let verify_rest = |start: usize| {
        (anchor_first + 1..anchor_last)
            .all(|i| code[start + i] & wildcard_mask[i] == pattern_mask[i])
    };
    let verify_all = |start: usize| {
        (0..pattern_len).all(|i| code[start + i] & wildcard_mask[i] == pattern_mask[i])
    };

    let mut i = 0;
    while i + 16 < last_possible_start {
        let first_code_block =
            unsafe { _mm_loadu_si128(code.as_ptr().add(i + anchor_first) as *const __m128i) };
        let last_code_block =
            unsafe { _mm_loadu_si128(code.as_ptr().add(i + anchor_last) as *const __m128i) };

        let first_eq = unsafe { _mm_cmpeq_epi8(first_code_block, first_anchor_vec) };
        let last_eq = unsafe { _mm_cmpeq_epi8(last_code_block, last_anchor_vec) };

        let mut hits = unsafe { _mm_movemask_epi8(_mm_and_si128(first_eq, last_eq)) } as u32;

        while hits != 0 {
            let start = i + hits.trailing_zeros() as usize;
            if verify_rest(start) {
                output.push(start);
            }
            hits &= hits - 1;
        }
        i += 16;
    }

    // tail that doesn't fit into SSE2
    while i <= last_possible_start {
        if verify_all(i) {
            output.push(i);
        }
        i += 1;
    }
    output
}

pub fn scan_avx2(code: &[u8], pattern: &[u8]) -> Vec<usize> {
    assert!(
        is_x86_feature_detected!("avx2"),
        "Your CPU doesn't support AVX2"
    );
    return unsafe { scan_avx2_impl(code, pattern) };
}

#[target_feature(enable = "avx2")]
pub fn scan_avx2_impl(code: &[u8], pattern: &[u8]) -> Vec<usize> {
    let mut output = Vec::new();
    if pattern.is_empty() || code.is_empty() {
        return output;
    }

    let (wildcard_mask, pattern_mask) = parse_pattern_split(pattern);
    let pattern_len = pattern_mask.len();
    if pattern_len > code.len() {
        return output;
    }

    // first non wildcard byte
    let Some(anchor) = wildcard_mask.iter().position(|&w| w != 0) else {
        return scan_mask(code, pattern);
    };

    let anchor_vec = _mm256_set1_epi8(pattern_mask[anchor] as i8);
    let last_possible_start = code.len() - pattern_len;

    let verify_rest = |start: usize| {
        (anchor + 1..pattern_len).all(|i| code[start + i] & wildcard_mask[i] == pattern_mask[i])
    };
    let verify_all = |start: usize| {
        (0..pattern_len).all(|i| code[start + i] & wildcard_mask[i] == pattern_mask[i])
    };

    let mut i = 0;
    while i + 32 < last_possible_start {
        let code_block =
            unsafe { _mm256_loadu_si256(code.as_ptr().add(i + anchor) as *const __m256i) };
        let mut hits_vec = _mm256_movemask_epi8(_mm256_cmpeq_epi8(code_block, anchor_vec)) as u32;

        while hits_vec != 0 {
            let start = i + hits_vec.trailing_zeros() as usize;
            if verify_rest(start) {
                output.push(start);
            }
            hits_vec &= hits_vec - 1;
        }
        i += 32;
    }

    // tail that doesn't fit into SSE2
    while i <= last_possible_start {
        if verify_all(i) {
            output.push(i);
        }
        i += 1;
    }
    output
}

pub fn scan_avx2_double_anchor(code: &[u8], pattern: &[u8]) -> Vec<usize> {
    assert!(
        is_x86_feature_detected!("avx2"),
        "Your CPU doesn't support AVX2"
    );
    return unsafe { scan_avx2_impl_double_anchor(code, pattern) };
}

#[target_feature(enable = "avx2")]
pub fn scan_avx2_impl_double_anchor(code: &[u8], pattern: &[u8]) -> Vec<usize> {
    let mut output = Vec::new();
    if pattern.is_empty() || code.is_empty() {
        return output;
    }

    let (wildcard_mask, pattern_mask) = parse_pattern_split(pattern);
    let pattern_len = pattern_mask.len();
    if pattern_len > code.len() {
        return output;
    }

    // first non wildcard byte
    let Some(anchor_first) = wildcard_mask.iter().position(|&w| w != 0) else {
        return scan_mask(code, pattern);
    };
    let anchor_last = wildcard_mask.iter().rposition(|&w| w != 0).unwrap();

    let anchor_first_vec = _mm256_set1_epi8(pattern_mask[anchor_first] as i8);
    let anchor_last_vec = _mm256_set1_epi8(pattern_mask[anchor_last] as i8);
    let last_possible_start = code.len() - pattern_len;

    let verify_rest = |start: usize| {
        (anchor_first + 1..anchor_last)
            .all(|i| code[start + i] & wildcard_mask[i] == pattern_mask[i])
    };
    let verify_all = |start: usize| {
        (0..pattern_len).all(|i| code[start + i] & wildcard_mask[i] == pattern_mask[i])
    };

    let mut i = 0;
    while i + 32 < last_possible_start {
        let first_code_block =
            unsafe { _mm256_loadu_si256(code.as_ptr().add(i + anchor_first) as *const __m256i) };
        let last_code_block =
            unsafe { _mm256_loadu_si256(code.as_ptr().add(i + anchor_last) as *const __m256i) };

        let first_eq = _mm256_cmpeq_epi8(first_code_block, anchor_first_vec);
        let last_eq = _mm256_cmpeq_epi8(last_code_block, anchor_last_vec);
        let both = _mm256_and_si256(first_eq, last_eq);

        let mut hits = _mm256_movemask_epi8(both) as u32;

        while hits != 0 {
            let start = i + hits.trailing_zeros() as usize;
            if verify_rest(start) {
                output.push(start);
            }
            hits &= hits - 1;
        }
        i += 32;
    }

    // tail that doesn't fit into SSE2
    while i <= last_possible_start {
        if verify_all(i) {
            output.push(i);
        }
        i += 1;
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(test)]
    mod tests {
        use super::*;

        const CODE: [u8; 20] = [
            0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x31, 0xC0, 0x90, 0x90, 0x90, 0x90, 0x90, 0xAA,
            0xFF, 0xE9, 0x50, 0x89, 0xE5, 0xFF,
        ];

        fn test_all(code: &[u8], signature: &str, expected: Vec<usize>) {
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

            assert_eq!(
                scan_sse2(code, &signature.as_bytes()),
                expected,
                "SSE2 scanner failed"
            );

            assert_eq!(
                scan_sse2_double_anchor(code, &signature.as_bytes()),
                expected,
                "SSE2 scanner failed"
            );

            if is_x86_feature_detected!("avx2") {
                assert_eq!(
                    scan_avx2(code, &signature.as_bytes()),
                    expected,
                    "SSE2 scanner failed"
                );
            }

            if is_x86_feature_detected!("avx2") {
                assert_eq!(
                    scan_avx2_double_anchor(code, &signature.as_bytes()),
                    expected,
                    "SSE2 scanner failed"
                );
            }
        }

        #[test]
        fn test_exact_match() {
            test_all(&CODE, "83 EC 10", vec![3]);
        }

        #[test]
        fn test_wildcard_match() {
            test_all(&CODE, "83 EC ?? 31 C0", vec![3]);
        }

        #[test]
        fn test_no_match() {
            test_all(&CODE, "AA BB CC", vec![]);
        }

        #[test]
        fn test_pattern_too_large() {
            test_all(&CODE, "AA BB CC DD EE FF AA BB CC DD", vec![]);
        }

        #[test]
        fn test_empty_pattern() {
            test_all(&CODE, "", vec![]);
        }
    }
}
