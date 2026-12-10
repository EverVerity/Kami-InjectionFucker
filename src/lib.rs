//! kami_core — High-speed zero-dependency Rust hybrid core for Kami-InjectionFucker.
//! Provides case-insensitive ASCII + UTF-16LE memory buffer scanning over C FFI and SHA-256 verification.

use std::slice;

/// Case-insensitive ASCII substring search over a raw memory slice.
pub fn find_ascii_ci(haystack: &[u8], needle_lower: &[u8]) -> Option<usize> {
    let n = needle_lower.len();
    if n == 0 || haystack.len() < n {
        return None;
    }
    let first = needle_lower[0];
    let limit = haystack.len() - n;
    for i in 0..=limit {
        if haystack[i].to_ascii_lowercase() == first {
            let mut matched = true;
            for j in 1..n {
                if haystack[i + j].to_ascii_lowercase() != needle_lower[j] {
                    matched = false;
                    break;
                }
            }
            if matched {
                return Some(i);
            }
        }
    }
    None
}

/// Case-insensitive UTF-16LE substring search over a raw memory slice (Windows JVM string pools).
pub fn find_utf16le_ci(haystack: &[u8], needle_lower_ascii: &[u8]) -> Option<usize> {
    let n = needle_lower_ascii.len();
    let byte_len = n * 2;
    if n == 0 || haystack.len() < byte_len {
        return None;
    }
    let first = needle_lower_ascii[0];
    let limit = haystack.len() - byte_len;
    for i in 0..=limit {
        if haystack[i].to_ascii_lowercase() == first && haystack[i + 1] == 0 {
            let mut matched = true;
            for j in 1..n {
                let off = i + j * 2;
                if haystack[off].to_ascii_lowercase() != needle_lower_ascii[j] || haystack[off + 1] != 0 {
                    matched = false;
                    break;
                }
            }
            if matched {
                return Some(i);
            }
        }
    }
    None
}

/// C FFI entry point for hybrid Python/ctypes integration:
/// Returns byte offset (>= 0) of first ASCII or UTF-16LE match, or -1 if not found.
#[no_mangle]
pub unsafe extern "C" fn kami_scan_buffer(
    buf_ptr: *const u8,
    buf_len: usize,
    pat_ptr: *const u8,
    pat_len: usize,
) -> isize {
    if buf_ptr.is_null() || pat_ptr.is_null() || buf_len == 0 || pat_len == 0 {
        return -1;
    }
    let haystack = slice::from_raw_parts(buf_ptr, buf_len);
    let needle = slice::from_raw_parts(pat_ptr, pat_len);
    if let Some(off) = find_ascii_ci(haystack, needle) {
        return off as isize;
    }
    if let Some(off) = find_utf16le_ci(haystack, needle) {
        return off as isize;
    }
    -1
}
