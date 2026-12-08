use std::arch::x86_64::{
    __m128i, __m256i, _mm_and_si128, _mm_cmpeq_epi8, _mm_loadu_si128, _mm_movemask_epi8, _mm_set1_epi8, _mm256_and_si256, _mm256_cmpeq_epi8, _mm256_loadu_si256, _mm256_movemask_epi8,
};

fn hex_pair_to_u8(data: &[u8]) -> Result<u8, Box<dyn std::error::Error>> {
    return Ok(u8::from_str_radix(std::str::from_utf8(data)?, 16)?);
}

pub fn scan_naive(code: &[u8], pattern: &[u8]) -> Option<usize> {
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

pub fn scan_mask(code: &[u8], pattern: &[u8]) -> Option<usize> {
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

pub fn scan_sse2(code: &[u8], pattern: &[u8]) -> Option<usize> {
    if pattern.is_empty() || code.is_empty() {
        return None;
    }

    let (wildcard_mask, pattern_mask) = parse_pattern(pattern);
    let pattern_len = pattern_mask.len();
    if pattern_len > code.len() {
        return None;
    }

    // first non wildcard byte
    let Some(anchor) = wildcard_mask.iter().position(|&w| w != 0) else {
        return scan_mask(code, pattern);
    };

    let anchor_vec = unsafe { _mm_set1_epi8(pattern_mask[anchor] as i8) };
    let last_possible_start = code.len() - pattern_len;

    let verify = |start: usize| (0..pattern_len).all(|i| code[start + i] & wildcard_mask[i] == pattern_mask[i]);

    let mut i = 0;
    while i + 16 < last_possible_start {
        let code_block = unsafe { _mm_loadu_si128(code.as_ptr().add(i + anchor) as *const __m128i) };
        let mut hits_vec = unsafe { _mm_movemask_epi8(_mm_cmpeq_epi8(code_block, anchor_vec)) } as u32;

        while hits_vec != 0 {
            let start = i + hits_vec.trailing_zeros() as usize;
            if verify(start) {
                return Some(start);
            }
            hits_vec &= hits_vec - 1;
        }
        i += 16;
    }

    // tail that doesn't fit into SSE2
    while i <= last_possible_start {
        if verify(i) {
            return Some(i);
        }
        i += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(test)]
    mod tests {
        use super::*;

        const CODE: [u8; 20] = [0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x31, 0xC0, 0x90, 0x90, 0x90, 0x90, 0x90, 0xAA, 0xFF, 0xE9, 0x50, 0x89, 0xE5, 0xFF];

        fn test_all(code: &[u8], signature: &str, expected: Option<usize>) {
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

            if is_x86_feature_detected!("sse2") {
                assert_eq!(
                    scan_sse2(code, &signature.as_bytes()),
                    expected,
                    "SSE2 scanner failed"
                );
            }
        }

        #[test]
        fn test_exact_match() {
            test_all(&CODE, "83 EC 10", Some(3));
        }

        #[test]
        fn test_wildcard_match() {
            test_all(&CODE, "83 EC ?? 31 C0", Some(3));
        }

        #[test]
        fn test_no_match() {
            test_all(&CODE, "AA BB CC", None);
        }

        #[test]
        fn test_pattern_too_large() {
            test_all(&CODE, "AA BB CC DD EE FF AA BB CC DD", None);
        }

        #[test]
        fn test_empty_pattern() {
            test_all(&CODE, "", None);
        }
    }
}
