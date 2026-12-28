            if text.len() < crate::search::MIN_BLOCK_BYTES
                && let Some(group) = self.witness_index(text)
            {
                return self.joined_views::<true>(group, text, scratch, goal);
            }
        } else if let Some(group) = self.joined_index(text) {
            return self.joined_views::<false>(group, text, scratch, goal);
