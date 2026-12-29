pub(super) const SMALL_DICTIONARY: usize = 100;
const ASCII_DFA_TRANSITION_BYTES: usize = 32 << 20;
// This auxiliary table competes with an already compiled scalar trie.
// Larger tables also lose locality when scanning independent lanes.
pub(super) const AUX_DFA_TRANSITION_BYTES: usize = 2 << 20;
const MAX_DFA_TRANSITION_BYTES: usize = 10 * 1_024 * 1_024;

pub(super) enum Plan {
    Auto,
    Dfa(Box<super::Dfa>),
    Charwise(Option<char>),
    Bytewise,
}

// The row builder knows the exact shared-prefix count and compressed
// alphabet. Admit a table before allocating its rows and keep that build.
fn direct(words: &[&str], folded: bool, budget: usize) -> Option<Plan> {
    super::Dfa::with_budget(words, folded, budget).map(|dfa| Plan::Dfa(Box::new(dfa)))
}

pub(super) fn select(literals: &[&str]) -> Plan {
    if literals.len() <= 1 {
        return Plan::Auto;
    }
    if literals.len() <= SMALL_DICTIONARY {
        return direct(literals, false, MAX_DFA_TRANSITION_BYTES).unwrap_or(Plan::Auto);
    }
    if literals[0].as_bytes().first().is_some_and(u8::is_ascii) {
        if literals.iter().all(|s| s.is_ascii()) && has_disjoint_literals(literals) {
            return direct(literals, false, ASCII_DFA_TRANSITION_BYTES).unwrap_or(Plan::Bytewise);
        }
        if let Some(dfa) = direct(literals, false, MAX_DFA_TRANSITION_BYTES) {
            return dfa;
        }
        // Sorted UTF-8 puts non-ASCII starts last. A mixed dictionary
        // outside the DFA budget benefits from one transition per scalar.
        return if literals
            .last()
            .is_some_and(|s| s.as_bytes().first().is_some_and(|b| !b.is_ascii()))
            && has_disjoint_literals(literals)
        {
            let split = literals.partition_point(|s| s.as_bytes()[0].is_ascii());
            let tail = &literals[split..];
            if dense_initials(tail)
                && scalar_eligible(tail)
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
    if literals.len() >= 128 && literals.len() <= u32::MAX as usize && scalar_eligible(literals) {
        if disjoint_characters(literals) || has_disjoint_literals(literals) {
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
        if !literal.bytes().any(|byte| byte.is_ascii_alphabetic())
            || literal.bytes().any(|byte| byte.is_ascii_uppercase())
        {
            return false;
        }
        bytes = bytes.saturating_add(literal.len());
        if literals.len() <= 64 && bytes > 512 {
            return false;
        }
        // The DFA folds only ASCII letters. Non-ASCII bytes in the
        // same word stay exact and do not count toward start diversity.
        let first = literal.as_bytes()[0];
        if first.is_ascii() {
            starts |= 1u128 << first;
        }
    }
    starts.count_ones() >= 4
}

pub(super) fn folded_plan(literals: &[&str]) -> Option<Plan> {
    direct(literals, true, MAX_DFA_TRANSITION_BYTES)
        .or_else(|| (literals.len() <= 64).then_some(Plan::Auto))
}

pub(super) fn dense_initials(literals: &[&str]) -> bool {
    literals
        .chunk_by(|a, b| a.chars().next() == b.chars().next())
        .nth(super::double_array::MIN_STREAM_DENSE_INITIALS - 1)
        .is_some()
}

fn scalar_eligible(literals: &[&str]) -> bool {
    for literal in literals {
        if literal.len() > u32::MAX as usize {
            return false;
        }
        let Some(first) = literal.chars().next() else {
            return false;
        };
        if first.is_ascii() {
            return false;
        }
        let mut chars = 0usize;
        let mut wide = 0usize;
        for ch in literal.chars() {
            if ch as u32 > 0xffff {
                return false;
            }
            chars += 1;
            wide += usize::from(!ch.is_ascii());
        }
        if wide < chars.div_ceil(2) {
            return false;
        }
    }
    true
}

// Unrelated Unicode characters often share a leading UTF-8 byte. Look for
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

#[cfg(test)]
#[path = "../../tests/unit/search/plan.rs"]
mod tests;
