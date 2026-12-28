impl Compiled {
    // Other views can change offsets and require cross-group tie breaking.
    pub(crate) fn direct_majority_identity(&self, text: &str) -> Option<&Group> {
        self.direct_majority()
            .filter(|group| group.search_pipeline(text) == Transform::NONE)
    }

    pub(crate) fn direct_majority(&self) -> Option<&Group> {
        let [group] = self.groups.as_slice() else {
            return None;
        };
        matches!(
            group.plan,
            GroupPlan::Expressions {
                direct_majority: true,
                ..
            }
        )
        .then_some(group)
    }
}

impl Group {
    #[inline]
    pub(crate) fn search_pipeline(&self, text: &str) -> Transform {
        self.pipeline_for(text, None)
    }

    #[inline]
    pub(crate) fn pipeline_for(&self, text: &str, mask: Option<u16>) -> Transform {
        if self.romanized_tokens().is_some()
            || (self.ascii_folded && text.is_ascii())
            || (self.emoji_inert && !crate::views::emoji_deletion(text))
        {
            Transform::NONE
        } else if let Some(check) = self.normalization_check
            && (check == 0
                || mask.filter(|m| *m != u16::MAX).map_or_else(
                    || text.is_ascii() || !crate::views::may_change(text, check),
                    |m| m & check == 0,
                ))
        {
            // No term contains an edited scalar or its nonempty ASCII
            // replacement. Deletion can still join the surrounding runs.
            self.pipeline & Transform::DELETE
        } else {
            self.pipeline
        }
    }
}

fn delete_inert(text: &str, mask: Option<u16>) -> bool {
    mask.map_or_else(
        || Transform::unchanged_by_delete(text),
        |m| m & Transform::DELETE.bits() == 0,
    )
}

impl Compiled {
    // A witness can be conclusive in a prefix. Only use compact evidence
    // when coverage can be checked during the transform itself.
    pub(crate) fn witness_index(&self, text: &str) -> Option<&Group> {
        let group = match &self.input {
            InputPlan::DeleteCovers(0)
                if self.groups[1].pipeline == crate::views::ASCII_STAGES
                    && self.groups[1].presence_only =>
            {
                &self.groups[1]
            }
            InputPlan::Identity(views) if views.join_check == Some(0) => &views.merged,
            _ => return None,
        };
        if text.len() <= MAX_IDENTITY_BYTES && Transform::unchanged_by_delete(text) {
            return None;
        }
        Some(group)
    }

    #[inline]
    pub(crate) fn joined_index(&self, text: &str) -> Option<&Group> {
        let InputPlan::Identity(views) = &self.input else {
            return None;
        };
        let check = views.join_check?;
        if text.len() <= MAX_IDENTITY_BYTES && Transform::unchanged_by_delete(text)
            || check != 0 && crate::views::may_change(text, check)
        {
            return None;
        }
        Some(&views.merged)
    }

    #[inline]
    pub(crate) fn input_groups(&self, text: &str, mask: Option<u16>, early: bool) -> &[Group] {
        match &self.input {
            // Witness queries can often finish before a whole-input check.
            InputPlan::DeleteCovers(marks) if !early => {
                // Prefer the raw view when a short input needs no deletions.
                // Otherwise one compact scan can still cover both views.
                if text.len() <= MAX_IDENTITY_BYTES && delete_inert(text, mask) {
                    &self.groups[..1]
                } else if crate::views::delete_covers(text, self.groups[0].pipeline, *marks) {
                    &self.groups[1..]
                } else {
                    &self.groups
                }
            }
            InputPlan::Filter(filter) if !filter.possible(text) => &[],
            InputPlan::Identity(views) => {
                // Shared views use all bits set when no source mask was computed.
                let unchanged = |bits| {
                    mask.filter(|&m| m != u16::MAX)
                        .map_or_else(|| !crate::views::may_change(text, bits), |m| m & bits == 0)
                };
                if text.len() <= MAX_IDENTITY_BYTES && unchanged(views.bits) {
                    std::slice::from_ref(&views.merged)
                } else if let Some(ascii) = &views.ascii
                    && text.is_ascii()
                {
                    ascii
                } else if let Some(plan) = &views.reduced
                    // A witness or first literal can finish in a prefix.
                    // Do not decode the entire input just to select a plan.
                    && (!early || text.len() < 4096)
                    && unchanged(plan.check)
                {
                    &plan.groups
                } else {
                    &self.groups
                }
            }
            _ => &self.groups,
        }
    }

    pub(crate) fn query_groups<'a>(
        &'a self,
        text: &str,
        mask: Option<u16>,
        early: bool,
    ) -> impl Iterator<Item = &'a Group> {
        let groups = self.input_groups(text, mask, early);
        Self::active_groups(groups, text, mask)
    }

    // A pair with identical subscriptions has no local proof or prefix
    // plan. Consume its compact expression group before entering the
    // regular loop. Only a conflicting edit requires the ordinary group.
    pub(crate) fn remaining_groups(
        &self,
        text: &str,
        mask: Option<u16>,
        early: bool,
        consume: impl FnOnce(&Group, &mut bool),
    ) -> &[Group] {
        if !early
            && matches!(self.input, InputPlan::DeleteCovers(0))
            && !self.literal_queries()
            && self.groups[1].pipeline.compact_normalized(text)
        {
            let mut covers = true;
            consume(&self.groups[1], &mut covers);
            &self.groups[..usize::from(!covers)]
        } else {
            self.input_groups(text, mask, early)
        }
    }

    pub(crate) fn active_groups<'a>(
        groups: &'a [Group],
        text: &str,
        mask: Option<u16>,
    ) -> impl Iterator<Item = &'a Group> {
        let mut delete_unchanged = None;
        groups.iter().filter(move |group| {
            let pipeline = group.pipeline;
