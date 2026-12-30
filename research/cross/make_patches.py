from pathlib import Path
import difflib
target='matcher_rs/src/query/literals/first.rs'
orig=(Path('../../twentysixth/draft')/target).read_text()
def save(name,source):
    diff=''.join(difflib.unified_diff(orig.splitlines(True),source.splitlines(True),fromfile='a/'+target,tofile='b/'+target))
    Path(name+'.patch').write_text('diff --git a/'+target+' b/'+target+'\n'+diff)
plain=orig.replace('self.index.earliest_pattern(prefix)','self.index.plain_first(prefix)')
save('plain',plain)
def shorter(src):
    return src.replace('Index, MIN_BLOCK_BYTES, NormalizeScan','Index, NormalizeScan').replace('''            // Prove the earliest match before checking the entire input
            // for normalization keys. A stream index reaching this point
            // already proved ASCII. Longer inputs already tried the prefix.
            if group.pipeline == Transform::NORMALIZE
                && (MIN_BLOCK_BYTES..LONG_PREFIX_THRESHOLD).contains(&text.len())
                && group.stream_index().is_none()
                && !text.is_ascii()
''','''            // An early hit can avoid checking the tail for normalization
            // keys. A miss repeats at most one prefix of work.
            // Stream groups reaching this point already proved ASCII.
            if group.pipeline == Transform::NORMALIZE
                && (2 * PREFIX_BYTES..LONG_PREFIX_THRESHOLD).contains(&text.len())
                && group.stream_index().is_none()
''')
def ascii_cap(src):
    return src.replace('''            let limit = start.saturating_add(self.index.max_pattern_len().saturating_mul(4));
            &text[..text.floor_char_boundary(limit)]''','''            let width = self.index.max_pattern_len();
            // Each ASCII scalar contributes at least one byte. Edits before
            // the incumbent start cannot reduce that contribution.
            let end = start.saturating_add(width).min(text.len());
            if text.as_bytes()[start..end].is_ascii() {
                return &text[..end];
            }
            &text[..text.floor_char_boundary(start.saturating_add(width.saturating_mul(4)))]''')
save('short',shorter(orig))
save('ascii',ascii_cap(orig))
save('plain-short',shorter(plain))
save('joint',ascii_cap(shorter(plain)))
def adaptive(src):
    begin=src.index("            // Prove the earliest match before checking")
    end=src.index("            if group.ascii_folded",begin)
    return (src[:begin]+"""            // A prior source hit suggests a cut one pattern width past
            // its start. A contraction can move that boundary. Verify the
            // projected prefix before discarding any part of the tail.
            if group.pipeline == Transform::NORMALIZE
                && text.len() < LONG_PREFIX_THRESHOLD
                && group.stream_index().is_none()
            {
                let cut = match &best {
                    Some((prior, _)) => text.ceil_char_boundary(
                        prior
                            .start
                            .saturating_add(group.index.max_pattern_len())
                            .max(prior.end)
                            .min(PREFIX_BYTES),
                    ),
                    None if text.len() >= 2 * PREFIX_BYTES => PREFIX_BYTES,
                    _ => text.len(),
                };
                if cut < text.len() && settled_prefix_literal(group, text, cut, &mut best) {
                    continue;
                }
            }
"""+src[end:]).replace('Index, MIN_BLOCK_BYTES, NormalizeScan','Index, NormalizeScan')
save('adaptive',adaptive(plain))
target='matcher_rs/tests/unit/compiler/plain.rs'
orig=(Path('../../twentysixth/draft')/target).read_text()
save('regress',orig+Path('regress.rs').read_text())

target='matcher_rs/src/query/literals/first.rs'
orig=(Path('../../twentysixth/draft')/target).read_text()
marker='''    let max_len = group.index.max_pattern_len();
    let _: ControlFlow<()> = group.index.occurrences(&view.text, |pattern, span| {'''
new='''    if group.pipeline == Transform::NORMALIZE {
        // The first projected start also has the earliest source start.
        // Only offsets in the same source scalar can tie it. A tied start
        // loses after the scalar containing this candidate's last byte.
        let Some(hit) = group.index.plain_first(&view.text) else {
            return;
        };
        let source = view.original(hit.start..hit.end);
        if best.as_ref().is_some_and(|(prior, _)| prior.start < source.start) {
            return;
        }
        let end = view.owner_end(hit.end);
        let head = hit.start + view.text[hit.start..].chars().next().unwrap().len_utf8();
        if end == hit.end && view.owner_end(head) == head {
            consider_first(best, source, group.first_subscriber(hit.pattern).0);
            return;
        }
        let window = &view.text[hit.start..end];
        let _: ControlFlow<()> = group.index.occurrences(window, |pattern, span| {
            let range = view.original(hit.start + span.start..hit.start + span.end);
            consider_first(best, range, group.first_subscriber(pattern).0);
            ControlFlow::Continue(())
        });
        return;
    }
'''
assert orig.count(marker)==1
save('backmap',orig.replace(marker,new+marker))
target='matcher_rs/src/views/projection.rs'
orig=(Path('../../twentysixth/draft')/target).read_text()
marker='    pub(crate) fn original(&self, range: Range<usize>) -> Range<usize> {'
new='''    // At a complete output scalar boundary, return the end of all
    // output belonging to that same source scalar.
    pub(crate) fn owner_end(&self, end: usize) -> usize {
        let i = self.spans.partition_point(|span| span.view_end < end);
        match self.spans.get(i) {
            Some(span) if !span.copied => span.view_end,
            _ => end,
        }
    }

'''
assert orig.count(marker)==1
save('owner',orig.replace(marker,new+marker))
f=Path('backmap.patch')
f.write_text(f.read_text()+Path('owner.patch').read_text())
Path('owner.patch').unlink()
