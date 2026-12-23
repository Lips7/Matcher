pub(super) const SMALL_DICTIONARY: usize = 100;
const ASCII_DFA_TRANSITION_BYTES: usize = 32 << 20;
const MAX_DFA_PATTERNS: usize = 32_768;
const MAX_DFA_TRANSITION_BYTES: usize = 10 * 1_024 * 1_024;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Plan {
    Auto,
    Dfa,
    Charwise(Option<char>),
    Bytewise,
}

pub(super) fn select(literals: &[&str]) -> Plan {
    // Small dictionaries can use the same lane scans as larger DFAs.
    if literals.len() <= SMALL_DICTIONARY {
        return if literals.len() > 1 && dfa_fits(literals, false) {
            Plan::Dfa
        } else {
            Plan::Auto
        };
    }
    if literals[0].as_bytes().first().is_some_and(u8::is_ascii) {
        let bytewise = || {
            literals.len() <= u32::MAX as usize
                && literals
                    .iter()
                    .all(|s| !s.is_empty() && s.len() <= u32::MAX as usize)
                && has_disjoint_literals(literals)
        };
        if literals.len() >= 16_384 && literals.iter().all(|s| s.is_ascii()) && bytewise() {
            if literals.len() <= MAX_DFA_PATTERNS
                && transitions_fit(literals, false, ASCII_DFA_TRANSITION_BYTES)
            {
                return Plan::Dfa;
            }
            return Plan::Bytewise;
        }
        if literals.len() <= MAX_DFA_PATTERNS && dfa_fits(literals, false) {
            return Plan::Dfa;
        }
        // Sorted UTF-8 puts non-ASCII starts last. A mixed dictionary
        // outside the DFA budget benefits from one transition per CJK scalar.
        return if literals
            .last()
            .is_some_and(|s| s.as_bytes().first().is_some_and(|b| !b.is_ascii()))
            && bytewise()
        {
            let split = literals.partition_point(|s| s.as_bytes()[0].is_ascii());
            let tail = &literals[split..];
            if dense_initials(tail)
                && cjk_eligible(tail)
                && literals[..split].iter().all(|s| s.is_ascii())
            {
                Plan::Charwise(None)
            } else {
                Plan::Bytewise
            }
        } else {
            Plan::Auto
        };
    }
    if literals.len() >= 128 && literals.len() <= u32::MAX as usize && cjk_eligible(literals) {
        if has_disjoint_literals(literals) || disjoint_characters(literals) {
            return Plan::Charwise(None);
        }
        if dense_initials(literals)
            && let Some(last) = literals[0].chars().next_back()
            && !last.is_ascii()
            && literals.iter().all(|s| s.ends_with(last))
        {
            return Plan::Charwise(Some(last));
        }
    }
    Plan::Auto
}

pub(super) fn ascii_fold_eligible(literals: &[&str]) -> bool {
    if literals.len() < 4 {
        return false;
    }
    let mut bytes = 0usize;
    let mut starts = 0u128;
    for literal in literals {
        if !literal.is_ascii()
            || !literal.bytes().any(|byte| byte.is_ascii_alphabetic())
            || literal.bytes().any(|byte| byte.is_ascii_uppercase())
        {
            return false;
        }
        bytes = bytes.saturating_add(literal.len());
        if literals.len() <= 64 && bytes > 512 {
            return false;
        }
        starts |= 1u128 << literal.as_bytes()[0];
    }
    starts.count_ones() >= 4
}

pub(super) fn folded_plan(literals: &[&str]) -> Option<Plan> {
    if literals.len() <= MAX_DFA_PATTERNS && dfa_fits(literals, true) {
        Some(Plan::Dfa)
    } else {
        (literals.len() <= 64).then_some(Plan::Auto)
    }
}

// Aho-Corasick byte classes split at each used byte and the preceding byte.
// Counting the suffix after each shared prefix bounds new trie states even in
// arbitrary order. Case folding adds both ASCII letter classes.
fn dfa_fits(literals: &[&str], folded: bool) -> bool {
    transitions_fit(literals, folded, MAX_DFA_TRANSITION_BYTES)
}
fn transitions_fit(literals: &[&str], folded: bool, limit: usize) -> bool {
    let mut boundaries = [false; 256];
    let mut states = 4usize;
    let mut previous: &[u8] = &[];
    for literal in literals {
        if literal.is_empty() {
            return false;
        }
        let bytes = literal.as_bytes();
        let shared = previous
            .iter()
            .zip(bytes)
            .take_while(|(a, b)| a == b)
            .count();
        let Some(next) = states.checked_add(bytes.len() - shared) else {
            return false;
        };
        states = next;
        previous = bytes;
        for &byte in &bytes[shared..] {
            let mut mark = |byte| {
                let b = usize::from(byte);
                if b > 0 {
                    boundaries[b - 1] = true;
                }
                boundaries[b] = true;
            };
            mark(byte);
            if folded && byte.is_ascii_lowercase() {
                mark(byte.to_ascii_uppercase());
            }
        }
    }
    let stride = (boundaries.iter().filter(|&&set| set).count() + 1).next_power_of_two();
    states
        .checked_mul(stride)
        .and_then(|n| n.checked_mul(size_of::<u32>()))
        .is_some_and(|bytes| bytes <= limit)
}

pub(super) fn dense_initials(literals: &[&str]) -> bool {
    literals
        .chunk_by(|a, b| a.chars().next() == b.chars().next())
        .nth(super::double_array::MIN_STREAM_DENSE_INITIALS - 1)
        .is_some()
}

fn cjk_eligible(literals: &[&str]) -> bool {
    for literal in literals {
        if literal.len() > u32::MAX as usize {
            return false;
        }
        let Some(first) = literal.chars().next() else {
            return false;
        };
        if !is_cjk(first) {
            return false;
        }
        let mut chars = 0usize;
        let mut cjk = 0usize;
        for ch in literal.chars() {
            if ch as u32 > 0xffff {
                return false;
            }
            chars += 1;
            cjk += usize::from(is_cjk(ch));
        }
        if cjk < chars.div_ceil(2) {
            return false;
        }
    }
    true
}

// Unrelated CJK characters often share a leading UTF-8 byte. Look for
// four literals with no shared scalar before relying on byte filtering.
fn disjoint_characters(literals: &[&str]) -> bool {
    let mut used = std::collections::HashSet::new();
    let mut count = 0;
    for literal in literals {
        if literal.chars().any(|c| used.contains(&c)) {
            continue;
        }
        count += 1;
        if count == 4 {
            return true;
        }
        used.extend(literal.chars());
    }
    false
}

fn has_disjoint_literals(literals: &[&str]) -> bool {
    four_disjoint(literals.iter().copied())
        || four_disjoint(
            literals
                .iter()
                .copied()
                .filter(|literal| literal.len() <= 6),
        )
}

// Four disjoint byte sets cannot be covered by a prefilter using at most
// three bytes. The greedy proof may decline a suitable dictionary safely.
fn four_disjoint<'a>(literals: impl Iterator<Item = &'a str>) -> bool {
    let mut used = [0u64; 4];
    let mut count = 0;
    for literal in literals {
        let mut bytes = [0u64; 4];
        for &byte in literal.as_bytes() {
            bytes[usize::from(byte / 64)] |= 1 << (byte % 64);
        }
        if bytes.iter().zip(used).all(|(a, b)| a & b == 0) {
            count += 1;
            if count == 4 {
                return true;
            }
            for (a, b) in used.iter_mut().zip(bytes) {
                *a |= b;
            }
        }
    }
    false
}

fn is_cjk(ch: char) -> bool {
    matches!(ch, '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}'
        | '\u{3040}'..='\u{30ff}' | '\u{ac00}'..='\u{d7af}')
}

#[cfg(test)]
#[path = "../../tests/unit/search/plan.rs"]
mod tests;
