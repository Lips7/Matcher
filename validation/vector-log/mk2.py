exec(open(__file__.replace("mk2","mk1")).read())
replace("search/batch.rs","""        let mut bytes: [&[u8]; 4] = [&[]; 4];""","""        let mut bytes: [&[u8]; 4] = [&[]; 4];
        let mut ceiling = if ORDERED { usize::MAX } else { 32 };""")
replace("search/batch.rs","""            let mut pos = 0;""","""            let len = len.min(ceiling);
            let mut pos = 0;""")
replace("search/batch.rs","""            for bytes in &mut bytes {
                if !bytes.is_empty() {
                    *bytes = &bytes[pos..];
                }
            }""","""            for bytes in &mut bytes {
                if !bytes.is_empty() {
                    *bytes = &bytes[pos..];
                }
            }
            if !ORDERED && pos == ceiling {
                let mut skipped = 0;
                for i in 0..4 {
                    let pre = bytes[i].len();
                    if pre >= 96 {
                        self.try_skip(texts[ids[i]], &mut bytes[i], &mut cursors[i]);
                        skipped += pre - bytes[i].len();
                    }
                }
                if skipped < 128 {
                    ceiling = usize::MAX;
                }
            }""")
