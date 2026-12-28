from pathlib import Path
p=Path("matcher_rs/src/views/mapping/mod.rs")
s=p.read_text().replace('''pub(crate) fn may_change(text: &str, bits: u16) -> bool {
    let text = untested(text, bits);''','''pub(crate) fn may_change(text: &str, bits: u16) -> bool {
    changed_suffix(text, bits).is_some()
}

pub(super) fn changed_suffix(text: &str, bits: u16) -> Option<&str> {
    let text = untested(text, bits);''').replace('''                    return true;
                }
            }
            offset += 8;''','''                    return Some(&text[i..]);
                }
            }
            offset += 8;''').replace('rest.chars().any(|ch| scalar_mask(ch) & bits != 0)','rest.char_indices().find(|&(_,ch)| scalar_mask(ch) & bits != 0).map(|(i,_)|&rest[i..])')
p.write_text(s)
p=Path("matcher_rs/src/views/projection.rs")
s=p.read_text().replace('''    pub(crate) fn compact_normalized(''','''    // The index handles ASCII case on borrowed text. If a non-ASCII key
    // forces a projection, its position also proves that simple ASCII
    // lowercasing is sufficient for the entire preceding prefix.
    pub(crate) fn folded(text:&'a str,buffer:&mut ProjectionBuffer)->Self {
        if text.is_ascii() {return Self::new(text);}
        let Some(suffix)=super::mapping::changed_suffix(text,super::flags::NON_ASCII_NORMALIZE_KEY) else {
            return Self::new(text);
        };
        let offset=text.len()-suffix.len();
        let (mut output,mut spans)=buffer.take(text.len(),&NORMALIZE);
        output.push_str(&text[..offset]);
        output.make_ascii_lowercase();
        append_edits(Transform::NONE,&mut spans,&mut output,suffix,offset,projected_edits(suffix,&NORMALIZE));
        Self{text:Cow::Owned(output),spans}
    }

    pub(crate) fn compact_normalized(''')
p.write_text(s)
p=Path('matcher_rs/src/query/position.rs')
s=p.read_text()
i=s.index('            let borrow = if group.ascii_folded')
j=s.index('            let found = group.index.evidence',i)
s=s[:i]+'''            let view = if group.ascii_folded {
                Projected::folded(input,&mut scratch.projection)
            }else {
                let pipeline=if !input.is_ascii() && !crate::views::may_change(input,group.pipeline.bits()){Transform::NONE}else{group.pipeline};
                pipeline.projected_with(input,&mut scratch.projection)
            };
'''+s[j:]
s=s.replace('''            let pipeline = group.pipeline_for(text, mask);
            let pipeline = mask.map_or(pipeline, |m| pipeline.active_suffix(m));''','''            let folded = group.ascii_folded && text.len() <= crate::views::CACHE_BYTES && stage.is_none();
            let pipeline = if folded {Transform::NONE} else {group.pipeline_for(text, mask)};
            let pipeline = mask.map_or(pipeline, |m| pipeline.active_suffix(m));''').replace('''            let view = if expression
                && text.len() <= 64''','''            let view = if folded {PositionView::Full(Projected::folded(text,&mut scratch.projection))} else if expression
                && text.len() <= 64''')
assert s.count('let folded = group.ascii_folded')==1
p.write_text(s)
