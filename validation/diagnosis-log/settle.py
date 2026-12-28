from pathlib import Path
p=Path("matcher_rs/src/query/literals/first.rs")
t=p.read_text()
old="""            if group.pipeline != Transform::NONE
                && text.len() >= 16 * 1024"""
assert t.count(old)==1
p.write_text(t.replace(old,"""            if (4 * PREFIX_BYTES..16 * 1024).contains(&text.len())
                && group.pipeline == Transform::NORMALIZE
                && !group.single_literal_proof()
                && settled_prefix_literal(group, text, PREFIX_BYTES, &mut best)
            {
                continue;
            }
"""+old))
