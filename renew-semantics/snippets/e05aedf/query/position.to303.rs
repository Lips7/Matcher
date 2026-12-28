            input = &text[skip..];
            head = false;
        }
        // A deletion such as ™ → tm can supply earlier or unique evidence
        // in the ordinary view. Retain the compact facts and add only the
        // missing view, including any vetoes.
        if !covers {
            let raw = if positions {
                PositionView::Full(
                    Transform::NORMALIZE.projected_with(text, &mut scratch.projection),
                )
            } else {
                PositionView::Deferred(
                    Transform::NORMALIZE.apply_with(text, &mut scratch.projection.text),
                )
            };
            let result = self.scan_joined::<WITNESS>(group, &raw, scratch, goal);
            raw.recycle(scratch);
            result?;
        }
        ControlFlow::Continue(true)
    }

    fn scan_joined<const WITNESS: bool>(
        &self,
        group: &Group,
        view: &PositionView<'_, '_>,
        scratch: &mut Scratch,
        goal: Goal,
    ) -> ControlFlow<usize> {
        let positions = matches!(goal, Goal::First | Goal::Positions);
        let mut first = matches!(goal, Goal::First);
        let mut projected_gaps = match view {
            PositionView::Full(p) => Some(p.gap_test()),
            _ => None,
        };
        let mut id_gaps = scratch.gaps.gap_test();
        scratch.patterns.begin(0);
        group.index.evidence(view.text(), WITNESS, |pattern, span| {
            // A contiguous hit settles both scopes. Until then the
            // first gapped hit settles just the DELETE subscribers.
            let key = 2 * pattern;
            if scratch.patterns.contains(key) {
                return ControlFlow::Continue(());
            }
            let gap = match view {
                PositionView::Packed(_, offsets) => {
                    usize::from(offsets[span.end - 1] - offsets[span.start]) + 1 != span.len()
                }
                PositionView::Deferred(_) => id_gaps(&span),
                _ => projected_gaps.as_mut().is_some_and(|test| test(&span)),
            };
            if !scratch.patterns.mark_growing(key + usize::from(gap)) {
                return ControlFlow::Continue(());
            }
            let targets = group.targets[pattern]
                .iter()
                .filter(|t| !gap || t.allows_gap);
            if !positions {
                for target in targets {
                    scratch.ids.notify(self, target.fact, WITNESS)?;
                }
                return ControlFlow::Continue(());
            }
            // The first event always sets a fresh bit. A single copied
            // run preserves strict order and the first subscriber wins ties.
            let winner = if std::mem::take(&mut first)
                && !gap
                && group
                    .index
                    .dfa()
                    .is_some_and(|dfa| dfa.first_starts_earliest(pattern))
                && (matches!(view, PositionView::Packed(..)) || view.projected().copied(&span))
            {
                group.direct_hit(&self.facts, pattern)
            } else {
                None
            };
            let source = view.original(span, &mut |_| unreachable!());
            for target in targets {
                scratch
                    .ranges
                    .entry_or_default(target.fact)
                    .add((source.start, source.end), source.end);
                if let Some(id) = winner {
                    return ControlFlow::Break(id.0);
                }
            }
            ControlFlow::Continue(())
        })
    }

    pub(crate) fn first(&self, text: &str, scratch: &mut Scratch) -> Option<Match> {
        let rules = self.general_rules();
        // Every proof spans at least one occurrence. The earliest occurrence
        // already wins if its first subscriber is unconditional. Equal spans
        // share one pattern and subscribers follow ascending rule ID order.
        if let Some(group) = self.direct_majority_identity(text) {
            let hit = group.index.earliest_pattern(text)?;
            let (start, end) = (hit.start, hit.end);
            if let Some(id) = group.direct_hit(&self.facts, hit.pattern) {
                return Some(Match {
                    start,
                    end,
                    id: rules[id.0].id(),
                });
