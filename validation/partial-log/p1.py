from pathlib import Path
src=Path('matcher_rs/src/search')
p=src/'simd/mod.rs'
s=p.read_text().replace('    let mut pos = 0;', '''    if bytes.len() < size && bytes.len() > P::EXTRA {
        const MASK: [u8; 128] = {
            let mut m = [0; 128];
            let mut i = 0;
            while i < 64 {
                m[i] = 255;
                i += 1;
            }
            m
        };
        let n = bytes.len() - P::EXTRA;
        let mut padded = [0; 69];
        padded[..bytes.len()].copy_from_slice(bytes);
        probe.candidates::<V>(&padded[..size]).and(V::load(&MASK[64-n..])).visit(0,&mut visit)?;
        return ControlFlow::Continue(n);
    }
    let mut pos = 0;''')
p.write_text(s)
p=src/'window.rs'
p.write_text(p.read_text().replace('&& bytes.len() >= 64','&& bytes.len() >= 16'))
p=src/'filter.rs'
p.write_text(p.read_text().replace('text.len() < 64','text.len() < 16'))
