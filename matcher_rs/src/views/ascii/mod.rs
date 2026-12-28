#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
#[path = "wasm.rs"]
mod arch;
#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
#[path = "neon.rs"]
mod arch;
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[path = "x86/mod.rs"]
mod arch;

#[inline]
pub(crate) fn ascii_uppercase(text: &str) -> Option<bool> {
    text.is_ascii().then(|| ascii_has_uppercase(text))
}

#[inline]
fn ascii_has_uppercase(text: &str) -> bool {
    #[cfg(any(
        all(target_arch = "aarch64", target_feature = "neon"),
        target_arch = "x86",
        target_arch = "x86_64",
        all(target_arch = "wasm32", target_feature = "simd128")
    ))]
    if text.len() >= 64 {
        return arch::has_uppercase(text.as_bytes());
    }
    ascii_has_uppercase_swar(text)
}

pub(super) fn ascii_has_uppercase_swar(text: &str) -> bool {
    debug_assert!(text.is_ascii());
    // Add 0x80 - 'A' and 0x80 - ('Z' + 1) in each byte. A high bit
    // appears only for A..=Z. ASCII bytes are at most 0x7f, so neither
    // addition carries into the next byte.
    const HIGH: u64 = 0x8080_8080_8080_8080;
    const LOWER: u64 = 0x3f3f_3f3f_3f3f_3f3f;
    const UPPER: u64 = 0x2525_2525_2525_2525;
    let (chunks, remainder) = text.as_bytes().as_chunks::<8>();
    for &chunk in chunks {
        let word = u64::from_ne_bytes(chunk);
        if ((word + LOWER) & !(word + UPPER) & HIGH) != 0 {
            return true;
        }
    }
    remainder.iter().any(u8::is_ascii_uppercase)
}

#[cfg(any(
    all(target_arch = "aarch64", target_feature = "neon"),
    target_arch = "x86",
    target_arch = "x86_64",
    all(target_arch = "wasm32", target_feature = "simd128")
))]
const DELETE_SHUFFLES: [[u8; 8]; 256] = {
    let mut table = [[255; 8]; 256];
    let mut mask = 0;
    while mask < 256 {
        let mut lane = 0;
        let mut kept = 0;
        while lane < 8 {
            if mask & (1 << lane) != 0 {
                table[mask][kept] = lane as u8;
                kept += 1;
            }
            lane += 1;
        }
        mask += 1;
    }
    table
};

#[cfg(any(
    all(target_arch = "aarch64", target_feature = "neon"),
    target_arch = "x86",
    target_arch = "x86_64",
    all(target_arch = "wasm32", target_feature = "simd128")
))]
#[inline]
fn report_runs(offset: usize, mask: u8, keep: &mut impl FnMut(usize, usize)) {
    let mut remaining = u16::from(mask);
    while remaining != 0 {
        let start = remaining.trailing_zeros() as usize;
        let width = (remaining >> start).trailing_ones() as usize;
        keep(offset + start, offset + start + width);
        remaining &= !(((1u16 << width) - 1) << start);
    }
}

// The mapping decides which bytes survive. The kernel owns compaction,
// including the scalar tail and the optional source coordinates.
pub(super) fn compact<const RUNS: bool, T>(
    text: &str,
    keep: impl Fn(u8) -> bool,
    _alnum: bool,
    take: impl FnOnce() -> (String, T),
    mut keep_run: impl FnMut(&mut T, usize, usize),
) -> Option<(String, T)> {
    // Removing arbitrary bytes preserves UTF-8 only for ASCII input.
    assert!(text.is_ascii());
    let first = text.bytes().position(|byte| !keep(byte))?;
    let (output, mut state) = take();
    let mut bytes = output.into_bytes();
    bytes.clear();
    bytes.reserve(text.len());
    bytes.extend_from_slice(&text.as_bytes()[..first]);
    if RUNS && first != 0 {
        keep_run(&mut state, 0, first);
    }
    let mut written = first;
    let rest = &text.as_bytes()[first + 1..];
    let offset = first + 1;
    #[cfg(any(
        all(target_arch = "aarch64", target_feature = "neon"),
        target_arch = "x86",
        target_arch = "x86_64",
        all(target_arch = "wasm32", target_feature = "simd128")
    ))]
    let (rest, offset) = if _alnum && text.len() >= 128 && arch::can_compact() {
        let (blocks, tail) = rest.as_chunks::<8>();
        // SAFETY: the ISA is available and the output has space for
        // the entire input. Each block writes at most eight bytes.
        written += unsafe {
            arch::compact_alnum::<RUNS>(blocks, bytes.as_mut_ptr().add(written), |start, end| {
                keep_run(&mut state, offset + start, offset + end);
            })
        };
        (tail, offset + blocks.len() * 8)
    } else {
        (rest, offset)
    };
    let mut run_start = None;
    for (index, &byte) in rest.iter().enumerate() {
        let retained = keep(byte);
        // SAFETY: capacity covers the input, and written never exceeds
        // the number of processed bytes.
        unsafe { bytes.as_mut_ptr().add(written).write(byte) }
        written += usize::from(retained);
        if RUNS {
            if retained {
                run_start.get_or_insert(offset + index);
            } else if let Some(start) = run_start.take() {
                keep_run(&mut state, start, offset + index);
            }
        }
    }
    if RUNS && let Some(start) = run_start {
        keep_run(&mut state, start, offset + rest.len());
    }
    // SAFETY: all retained ASCII bytes have been initialized without gaps.
    unsafe {
        bytes.set_len(written);
        Some((String::from_utf8_unchecked(bytes), state))
    }
}
