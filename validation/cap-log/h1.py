from pathlib import Path
p=Path('matcher_rs/src/search/batch.rs')
s=p.read_text().replace('pub(crate) enum BatchAction', '''const MIN_VECTOR: usize = 2 * super::MAX_OVERLAP_PATTERN;

pub(crate) enum BatchAction''').replace('if text.len() > PREFIX', 'if text.len() >= MIN_VECTOR').replace('if CAP == 0 {\n                texts[row].len()', 'if CAP == 0 || texts[row].len()<MIN_VECTOR {\n                texts[row].len()')
s=s.replace('texts[row].len().min(CAP)','CAP')
p.write_text(s)
