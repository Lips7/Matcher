from pathlib import Path
p=Path('matcher_rs/src/compiler/input.rs')
s=p.read_text().replace('''pub(super) enum InputPlan {''','''pub(super) enum InputPlan {
    JointFold(Box<Group>),''').replace('''    #[inline]
    pub(crate) fn joined_index''','''    #[inline]
    pub(crate) fn joint_fold(&self) -> Option<&Group> {
        let InputPlan::JointFold(group) = &self.input else { return None; };
        Some(group)
    }

    #[inline]
    pub(crate) fn joined_index''')
p.write_text(s)
p=Path('matcher_rs/src/compiler/mod.rs')
s=p.read_text().replace('''        let mut groups = Vec::with_capacity(pipelines.len());''','''        let fold = if pipelines.len() == 2
            && !literal_exists
            && rules.iter().zip(&parsed).all(|(r,terms)| {
                r.transform == Transform::NORMALIZE ||
                (r.transform == Transform::NONE && terms.iter().flat_map(|s|s.alternatives.iter())
                    .all(|t| !crate::views::may_change(&t.literal, Transform::NORMALIZE.bits())))
            })
        {
            let (group, _) = Group::build(Transform::NORMALIZE, (0..rules.len()).collect(),
                    &source, true, None, &mut layout, None)?;
            pipelines.clear();
            Some(Box::new(group))
        } else {None};
        let mut groups = Vec::with_capacity(pipelines.len());''').replace('''        let input = if groups.iter().all(|g| g.local_anchors().is_some()) {''','''        let input = if let Some(group) = fold {
            InputPlan::JointFold(group)
        } else if groups.iter().all(|g| g.local_anchors().is_some()) {''')
p.write_text(s)
p=Path('matcher_rs/src/query/position.rs')
s=p.read_text().replace('''        let view = Transform::NORMALIZE.projected_with(text, &mut scratch.projection);
        let positions = matches!(goal, Goal::First | Goal::Positions);
        let witness = matches!(goal, Goal::Witness);''','''        let positions = matches!(goal, Goal::First | Goal::Positions);
        let witness = matches!(goal, Goal::Witness);
        let probe = witness && text.len() >= 4*crate::search::MAX_OVERLAP_PATTERN && !text.is_ascii();
        let mut prefix = probe;
        loop {
        let input = if prefix { &text[..text.floor_char_boundary(2*crate::search::MAX_OVERLAP_PATTERN)] } else {text};
        let transform = if !input.is_ascii() && !crate::views::may_change(input, Transform::NORMALIZE.bits()) {
            Transform::NONE
        } else {Transform::NORMALIZE};
        let view = transform.projected_with(input, &mut scratch.projection);''').replace('''                if target.guard != UNCONDITIONAL && target.guard & boundary::class(haystack, range) == 0 { continue; }''','''                if target.guard != UNCONDITIONAL && ((prefix && range.end == haystack.len()) || target.guard & boundary::class(haystack, range) == 0) { continue; }''').replace('''        found?;
        for (fact, proof)''','''        found?;
        if !prefix {break;}
        scratch.ids.clear();
        prefix = false;
        }
        for (fact, proof)''')
p.write_text(s)
