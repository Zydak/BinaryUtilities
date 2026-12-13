#[cfg(target_arch = "x86")]
use std::arch::x86::*;
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

pub mod legacy;

fn hex_pair_to_u8(data: &[u8]) -> Result<u8, Box<dyn std::error::Error>> {
    return Ok(u8::from_str_radix(std::str::from_utf8(data)?, 16)?);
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

#[cold]
#[inline(never)]
#[target_feature(enable = "avx2")]
unsafe fn handle_hits_4_avx2(
    code: &[u8],
    wildcard_mask: &[u8],
    pattern_mask: &[u8],
    anchor_first: usize,
    anchor_last: usize,
    i: usize,
    both_0: __m256i,
    both_1: __m256i,
    both_2: __m256i,
    both_3: __m256i,
    output: &mut Vec<usize>,
) {
    let masks = [
        _mm256_movemask_epi8(both_0) as u32,
        _mm256_movemask_epi8(both_1) as u32,
        _mm256_movemask_epi8(both_2) as u32,
        _mm256_movemask_epi8(both_3) as u32,
    ];
    for (chunk_idx, &m) in masks.iter().enumerate() {
        let mut hits = m;
        while hits != 0 {
            let start = i + chunk_idx * 32 + hits.trailing_zeros() as usize;
            let matched = (anchor_first + 1..anchor_last)
                .all(|j| code[start + j] & wildcard_mask[j] == pattern_mask[j]);
            if matched {
                output.push(start);
            }
            hits &= hits - 1;
        }
    }
}

pub fn scan_avx2_double_anchor(code: &[u8], pattern: &[u8]) -> Vec<usize> {
    assert!(is_x86_feature_detected!("avx2"));
    return unsafe { scan_avx2_impl_double_anchor(code, pattern) };
}

#[target_feature(enable = "avx2")]
unsafe fn scan_avx2_impl_double_anchor(code: &[u8], pattern: &[u8]) -> Vec<usize> {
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
        panic!("There is no non wildcard byte wtf are you doing?");
    };
    let anchor_last = wildcard_mask.iter().rposition(|&w| w != 0).unwrap();

    let anchor_first_vec = _mm256_set1_epi8(pattern_mask[anchor_first] as i8);
    let anchor_last_vec = _mm256_set1_epi8(pattern_mask[anchor_last] as i8);
    let last_possible_start = code.len() - pattern_len;

    let verify_all = |start: usize| {
        (0..pattern_len).all(|i| code[start + i] & wildcard_mask[i] == pattern_mask[i])
    };

    let code_plus_first = unsafe { code.as_ptr().add(anchor_first) };
    let code_plus_last = unsafe { code.as_ptr().add(anchor_last) };

    let mut i: usize = 0;
    const PREFETCH_OFFSET: usize = 2048;
    let last_possible_prefetch: usize = code
        .len()
        .saturating_sub(anchor_first.max(anchor_last) + PREFETCH_OFFSET + 128);
    let prefetch_limit: usize = last_possible_prefetch.min(last_possible_start.saturating_sub(128));
    while i < prefetch_limit {
        unsafe {
            _mm_prefetch::<_MM_HINT_T0>(code_plus_first.add(i + PREFETCH_OFFSET) as *const i8);
            _mm_prefetch::<_MM_HINT_T0>(code_plus_first.add(i + PREFETCH_OFFSET + 64) as *const i8);
        }

        let code_first = unsafe { code_plus_first.add(i) };
        let code_last = unsafe { code_plus_last.add(i) };

        let both_0 = _mm256_and_si256(
            _mm256_cmpeq_epi8(
                unsafe { _mm256_loadu_si256(code_first as *const __m256i) },
                anchor_first_vec,
            ),
            _mm256_cmpeq_epi8(
                unsafe { _mm256_loadu_si256(code_last as *const __m256i) },
                anchor_last_vec,
            ),
        );
        let both_1 = _mm256_and_si256(
            _mm256_cmpeq_epi8(
                unsafe { _mm256_loadu_si256(code_first.add(32) as *const __m256i) },
                anchor_first_vec,
            ),
            _mm256_cmpeq_epi8(
                unsafe { _mm256_loadu_si256(code_last.add(32) as *const __m256i) },
                anchor_last_vec,
            ),
        );
        let both_2 = _mm256_and_si256(
            _mm256_cmpeq_epi8(
                unsafe { _mm256_loadu_si256(code_first.add(64) as *const __m256i) },
                anchor_first_vec,
            ),
            _mm256_cmpeq_epi8(
                unsafe { _mm256_loadu_si256(code_last.add(64) as *const __m256i) },
                anchor_last_vec,
            ),
        );
        let both_3 = _mm256_and_si256(
            _mm256_cmpeq_epi8(
                unsafe { _mm256_loadu_si256(code_first.add(96) as *const __m256i) },
                anchor_first_vec,
            ),
            _mm256_cmpeq_epi8(
                unsafe { _mm256_loadu_si256(code_last.add(96) as *const __m256i) },
                anchor_last_vec,
            ),
        );

        let any = _mm256_or_si256(
            _mm256_or_si256(both_0, both_1),
            _mm256_or_si256(both_2, both_3),
        );
        if _mm256_movemask_epi8(any) != 0 {
            unsafe {
                handle_hits_4_avx2(
                    code,
                    &wildcard_mask,
                    &pattern_mask,
                    anchor_first,
                    anchor_last,
                    i,
                    both_0,
                    both_1,
                    both_2,
                    both_3,
                    &mut output,
                );
            }
        }
        i += 128;
    }

    // tail that doesn't fit into SSE2, also finish last 2KBs that won't get prefetched here
    while i <= last_possible_start {
        if verify_all(i) {
            output.push(i);
        }
        i += 1;
    }
    output
}

#[cold]
#[inline(never)]
fn handle_hits_4_sse2(
    code: &[u8],
    wildcard_mask: &[u8],
    pattern_mask: &[u8],
    anchor_first: usize,
    anchor_last: usize,
    i: usize,
    both_0: __m128i,
    both_1: __m128i,
    both_2: __m128i,
    both_3: __m128i,
    output: &mut Vec<usize>,
) {
    let masks = [
        unsafe { _mm_movemask_epi8(both_0) } as u16,
        unsafe { _mm_movemask_epi8(both_1) } as u16,
        unsafe { _mm_movemask_epi8(both_2) } as u16,
        unsafe { _mm_movemask_epi8(both_3) } as u16,
    ];
    for (chunk_idx, &m) in masks.iter().enumerate() {
        let mut hits = m;
        while hits != 0 {
            let start = i + chunk_idx * 16 + hits.trailing_zeros() as usize;
            let matched = (anchor_first + 1..anchor_last)
                .all(|j| code[start + j] & wildcard_mask[j] == pattern_mask[j]);
            if matched {
                output.push(start);
            }
            hits &= hits - 1;
        }
    }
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
        panic!("There is no non wildcard byte wtf are you doing?");
    };
    let anchor_last = wildcard_mask.iter().rposition(|&w| w != 0).unwrap();

    let anchor_first_vec = unsafe { _mm_set1_epi8(pattern_mask[anchor_first] as i8) };
    let anchor_last_vec = unsafe { _mm_set1_epi8(pattern_mask[anchor_last] as i8) };
    let last_possible_start = code.len() - pattern_len;

    let verify_all = |start: usize| {
        (0..pattern_len).all(|i| code[start + i] & wildcard_mask[i] == pattern_mask[i])
    };

    let code_plus_first = unsafe { code.as_ptr().add(anchor_first) };
    let code_plus_last = unsafe { code.as_ptr().add(anchor_last) };

    let mut i: usize = 0;
    const PREFETCH_OFFSET: usize = 2048;
    let last_possible_prefetch: usize = code
        .len()
        .saturating_sub(anchor_first.max(anchor_last) + PREFETCH_OFFSET + 64);
    let prefetch_limit: usize = last_possible_prefetch.min(last_possible_start.saturating_sub(64));
    while i < prefetch_limit {
        unsafe {
            _mm_prefetch::<_MM_HINT_T0>(code_plus_first.add(i + PREFETCH_OFFSET) as *const i8);
        }

        let code_first = unsafe { code_plus_first.add(i) };
        let code_last = unsafe { code_plus_last.add(i) };

        let both_0 = unsafe {
            _mm_and_si128(
                _mm_cmpeq_epi8(
                    _mm_loadu_si128(code_first as *const __m128i),
                    anchor_first_vec,
                ),
                _mm_cmpeq_epi8(
                    _mm_loadu_si128(code_last as *const __m128i),
                    anchor_last_vec,
                ),
            )
        };
        let both_1 = unsafe {
            _mm_and_si128(
                _mm_cmpeq_epi8(
                    _mm_loadu_si128(code_first.add(16) as *const __m128i),
                    anchor_first_vec,
                ),
                _mm_cmpeq_epi8(
                    _mm_loadu_si128(code_last.add(16) as *const __m128i),
                    anchor_last_vec,
                ),
            )
        };
        let both_2 = unsafe {
            _mm_and_si128(
                _mm_cmpeq_epi8(
                    _mm_loadu_si128(code_first.add(32) as *const __m128i),
                    anchor_first_vec,
                ),
                _mm_cmpeq_epi8(
                    _mm_loadu_si128(code_last.add(32) as *const __m128i),
                    anchor_last_vec,
                ),
            )
        };
        let both_3 = unsafe {
            _mm_and_si128(
                _mm_cmpeq_epi8(
                    _mm_loadu_si128(code_first.add(48) as *const __m128i),
                    anchor_first_vec,
                ),
                _mm_cmpeq_epi8(
                    _mm_loadu_si128(code_last.add(48) as *const __m128i),
                    anchor_last_vec,
                ),
            )
        };

        let any =
            unsafe { _mm_or_si128(_mm_or_si128(both_0, both_1), _mm_or_si128(both_2, both_3)) };
        if unsafe { _mm_movemask_epi8(any) } != 0 {
            handle_hits_4_sse2(
                code,
                &wildcard_mask,
                &pattern_mask,
                anchor_first,
                anchor_last,
                i,
                both_0,
                both_1,
                both_2,
                both_3,
                &mut output,
            );
        }
        i += 64;
    }

    // tail that doesn't fit into SSE2, also finish last 2KBs that won't get prefetched here
    while i <= last_possible_start {
        if verify_all(i) {
            output.push(i);
        }
        i += 1;
    }
    output
}

pub fn scan(code: &[u8], pattern: &str) -> Vec<usize> {
    if is_x86_feature_detected!("avx2") {
        return scan_avx2_double_anchor(code, pattern.as_bytes());
    } else {
        return scan_sse2_double_anchor(code, pattern.as_bytes());
    }
}
