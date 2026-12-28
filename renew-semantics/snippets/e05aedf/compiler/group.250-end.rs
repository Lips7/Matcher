            };
            Self {
                pipeline,
                has_companion,
                ascii_folded,
                // A folded ASCII index already has a cheap identity check.
                // A raw prefix can also prove a direct hit when every
                // scalar in the indexed words survives all stages.
                stable_terms: direct_majority
                    && !ascii_folded
                    && pipeline != Transform::NONE
                    && !pipeline.spaced()
                    && literals
                        .iter()
                        .all(|word| !crate::views::may_change(word, pipeline.bits())),
                normalization_check: normalization_barriers.then(|| pipeline.non_ascii_changes()),
                emoji_inert: unguarded && crate::views::emoji_inert(pipeline, &literals),
                plan,
                dictionary,
            }
        };
        let paired = companion.map(|other| bind(other, Arc::clone(&dictionary)));
        Ok((bind(pipeline, dictionary), paired))
    }
}

fn build_index(
    pipeline: Transform,
    literals: &[&str],
    rules: &[usize],
    metadata: &[CompiledRule],
    literal_only: bool,
) -> Result<(Index, bool), MatcherError> {
    if pipeline == Transform::NORMALIZE
        && NORMALIZE_ASCII_FOLD_SAFE
        && rules
            .iter()
            .all(|&id| metadata[id].transform == Transform::NORMALIZE)
        && let Some(index) = Index::build_ascii_folded(literals)?
    {
        return Ok((index, true));
    }
    let probe = literal_only && literals.len() == 1 && pipeline != Transform::NONE;
    let index = Index::build(literals, probe)?;
    Ok((index, false))
}

#[cfg(test)]
#[path = "../../tests/unit/compiler/group.rs"]
mod tests;
