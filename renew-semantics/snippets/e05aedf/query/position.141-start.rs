        text: &str,
        scratch: &mut Scratch,
        mut goal: Goal,
    ) -> ControlFlow<usize, bool> {
        let positions = matches!(goal, Goal::First | Goal::Positions);
        // A short prefix gives witnesses a chance to finish before
        // projecting the entire input. Overlap is safe for presence-only
        // facts, including vetoes. Long queries keep their block plans.
        const PREFIX: usize = 2 * crate::search::MAX_OVERLAP_PATTERN;
        let width = group.index.max_pattern_len();
        let split = WITNESS && text.len() > PREFIX && width <= crate::search::MAX_OVERLAP_PATTERN;
        let mut covers = true;
        let mut input = text;
        let mut head = split;
        loop {
            let source = if head {
                &input[..input.floor_char_boundary(PREFIX)]
            } else {
                input
            };
            let pipeline = crate::views::ASCII_STAGES;
            let compact = if let Some((flat, offsets)) =
                scratch.projection.compact_offsets(pipeline, source)
            {
                PositionView::Packed(flat, offsets)
            } else if !pipeline.compact_normalized(source) {
                // A non-ASCII prefix may leave an ASCII suffix on targets
                // without an offset projector. Restart with separate views.
                if split && !head {
                    scratch.start();
                }
                return ControlFlow::Continue(false);
            } else if positions || head {
                PositionView::Full(Projected::compact_normalized(
                    source,
                    &mut scratch.projection,
                    &mut covers,
                ))
            } else {
                PositionView::Deferred(Transform::compact_with_gaps(
                    source,
                    &mut scratch.projection.text,
                    &mut covers,
                    |gap| scratch.gaps.insert(gap),
                ))
            };
            // A remaining ordinary scan may supply an earlier proof.
            if positions && !covers {
                goal = Goal::Positions;
            }
            let result = self.scan_joined::<WITNESS>(group, &compact, scratch, goal);
            let next =
                (head && result.is_continue()).then(|| compact.overlap_start(width, source.len()));
