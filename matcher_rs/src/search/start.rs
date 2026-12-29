use memchr::memmem::Finder;

pub(crate) enum Start {
    Any,
    NonAscii,
    // The x86 Finder includes wide SIMD state. Keep the smaller ARM finder
    // inline to avoid an extra allocation and indirection on long scans.
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    Shared(Box<Finder<'static>>),
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    Shared(Finder<'static>),
}

impl Start {
    pub(super) fn new(literals: &[&str]) -> Self {
        let shared = shared_prefix(literals);
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        let shared = shared.map(Box::new);
        match shared {
            Some(prefix) => Start::Shared(prefix),
            None if !literals.is_empty()
                && literals
                    .iter()
                    .all(|s| s.as_bytes().first().is_some_and(|b| !b.is_ascii())) =>
            {
                Start::NonAscii
            }
            None => Start::Any,
        }
    }

    #[inline]
    pub(super) fn offset(&self, text: &str) -> Option<usize> {
        match self {
            Start::NonAscii => ascii_prefix(text).map(|(offset, _)| offset),
            Start::Shared(prefix) if !prefix.needle()[0].is_ascii() => {
                if text.len() >= 8192 {
                    prefix.find(text.as_bytes())
                } else {
                    ascii_prefix(text).map(|(offset, _)| offset)
                }
            }
            Start::Shared(prefix) if text.len() >= 128 => {
                // A missing initial rules out the input more cheaply than
                // a substring search. Pay for the latter only after a hit.
                let bytes = text.as_bytes();
                if bytes.starts_with(prefix.needle()) {
                    return Some(0);
                }
                let base = memchr::memchr(prefix.needle()[0], bytes)?;
                prefix.find(&bytes[base..]).map(|pos| base + pos)
            }
            _ => Some(0),
        }
    }
}

// Use the same block size as ascii_prefix. A short ASCII label or
// punctuation before the first non-ASCII word should not hide a useful
// vector scan. On short rows leave the ASCII check to the DFA.
#[inline]
pub(super) fn non_ascii_near_start(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.first().is_some_and(|b| !b.is_ascii())
        || bytes
            .first_chunk::<64>()
            .is_some_and(|block| !block.is_ascii())
}

// All patterns start with a non-ASCII scalar. Skipped ASCII blocks end on
// UTF-8 boundaries, so the original byte offsets remain valid.
#[inline]
pub(super) fn ascii_prefix(text: &str) -> Option<(usize, &str)> {
    let bytes = text.as_bytes();
    if bytes.first().is_none_or(|byte| !byte.is_ascii()) {
        return (!bytes.is_empty()).then_some((0, text));
    }
    let (blocks, remainder) = bytes.as_chunks::<64>();
    let mut offset = 0;
    for block in blocks {
        if !block.is_ascii() {
            return Some((offset, &text[offset..]));
        }
        offset += block.len();
    }
    (!remainder.is_ascii()).then(|| (offset, &text[offset..]))
}

fn shared_prefix(literals: &[&str]) -> Option<Finder<'static>> {
    let (first, rest) = literals.split_first()?;
    // Reject disjoint endpoints before inspecting the rest of the dictionary.
    // Folded ASCII plans require at least four different initial bytes.
    let head = first.as_bytes().get(..3)?;
    if (!head.is_ascii() && literals.len() < 1024) || !rest.last()?.as_bytes().starts_with(head) {
        return None;
    }
    let mut common_bytes = first.len();
    for literal in rest {
        common_bytes = common_bytes.min(
            first
                .bytes()
                .zip(literal.bytes())
                .take_while(|(left, right)| left == right)
                .count(),
        );
        if common_bytes < 3 {
            return None;
        }
    }
    let prefix = &first[..first.floor_char_boundary(common_bytes)];
    (prefix.len() >= 3).then(|| Finder::new(prefix).into_owned())
}

#[cfg(test)]
#[path = "../../tests/unit/search/start.rs"]
mod tests;
