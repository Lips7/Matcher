from pathlib import Path
p=Path('src/toggle/matcher_rs/src')
def sub(path,old,new):
 f=p/path;s=f.read_text(); assert s.count(old)==1,(path,old);f.write_text(s.replace(old,new))
sub('compiler/group.rs','normalized = crate::search::Normalized::build(&keys);','if std::env::var_os("DIAG_ALIASOFF").is_none() { normalized = crate::search::Normalized::build(&keys); }')
sub('search/quads.rs','Self::with_backend(words, folded, simd::Backend::detect()?)','if std::env::var_os("DIAG_QUADSOFF").is_some(){return None;} Self::with_backend(words, folded, simd::Backend::detect()?)')
sub('search/mod.rs','let index = PrefixIndex::build(words)?;','if std::env::var_os("DIAG_PREFIXOFF").is_some(){return None;} let index = PrefixIndex::build(words)?;')
sub('search/mod.rs','skip: pair::PairFilter::build(words).filter(|filter| filter.selective()),','skip: if std::env::var_os("DIAG_SKIPOFF").is_some(){None}else{pair::PairFilter::build(words).filter(|filter|filter.selective() || std::env::var_os("DIAG_SKIPON").is_some())},')
for k in ['base','aliasoff','quadsoff','prefixoff','skipoff','skipon']:
 f=Path('diag-'+k);f.write_text('#!/bin/bash\nexport DIAG_'+k.upper()+'=1\nexec "$(dirname "$0")/diag-toggle" "$@"\n')
 f.chmod(0o700)
