from pathlib import Path
p=Path("matcher_rs/src/query/scratch.rs")
s=p.read_text().replace("    live: u32,", """    live: u32,
    // Prefix proofs only need another pass if a complete rule might
    // escape both its initial nomination and its last-fact check.
    pub(super) revisit: bool,""").replace("        self.live = 0;", """        self.live = 0;
        self.revisit = false;""")
s=s.replace("""                    self.waiting[slot] = (need, id);
                    self.live |= 1 << slot;
                }""","""                    self.revisit |= self.live & (1 << slot) != 0;
                    self.waiting[slot] = (need, id);
                    self.live |= 1 << slot;
                } else {
                    self.revisit = true;
                }""")
assert s.count('self.revisit')==3
p.write_text(s)
p=Path("matcher_rs/src/query/position.rs")
s=p.read_text().replace("""            if let Some(id) = scratch
                .ids
                .matching_indices(self)
                .find(|&id| !rules[id].has_negative)""","""            if scratch.ids.revisit
                && let Some(id) = scratch
                    .ids
                    .matching_indices(self)
                    .find(|&id| !rules[id].has_negative)""")
assert s.count('scratch.ids.revisit')==1
p.write_text(s)
