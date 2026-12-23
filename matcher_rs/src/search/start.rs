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
        let shared = (literals.len() >= 1_024)
            .then(|| shared_unicode_prefix(literals))
            .flatten();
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

    #[cfg(feature = "diagnostics")]
    pub(super) fn heap_bytes(&self) -> usize {
        match self {
            Self::Shared(finder) => {
                let bytes = finder.needle().len();
                #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
                let bytes = bytes + size_of_val(&**finder);
                bytes
            }
            _ => 0,
        }
    }

    #[inline]
    pub(super) fn offset(&self, text: &str) -> Option<usize> {
        match self {
            Start::Shared(prefix) if text.len() >= 8_192 => prefix.find(text.as_bytes()),
            Start::NonAscii => ascii_prefix(text).map(|(offset, _)| offset),
            Start::Shared(prefix) if !prefix.needle()[0].is_ascii() => {
                ascii_prefix(text).map(|(offset, _)| offset)
            }
            _ => Some(0),
        }
    }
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

fn shared_unicode_prefix(literals: &[&str]) -> Option<Finder<'static>> {
    let (first, rest) = literals.split_first()?;
    let mut common_bytes = first.len();
    for literal in rest {
        common_bytes = common_bytes.min(
            first
                .bytes()
                .zip(literal.bytes())
                .take_while(|(left, right)| left == right)
                .count(),
        );
        if common_bytes == 0 {
            return None;
        }
    }
    while !first.is_char_boundary(common_bytes) {
        common_bytes -= 1;
    }
    let prefix = &first[..common_bytes];
    (prefix.len() >= 3 && !prefix.is_ascii()).then(|| Finder::new(prefix).into_owned())
}

#[cfg(test)]
#[path = "../../tests/unit/search/start.rs"]
mod tests;
