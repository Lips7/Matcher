from pathlib import Path
p=Path('matcher_rs/build.rs')
s=p.read_text()
a=s.index('        let mut prefix = [0u64;')
b=s.index('        masks.push_str',a)
s=s[:a]+'''        let mut first=[0u8;256];
        let next: [u8;64]=std::array::from_fn(|i| 1 << (i/8));
        for (code,&mask) in scalar_mask.iter().enumerate() {
            if mask&bits==0 {continue}
            let ch=char::from_u32(code as u32).unwrap();
            let mut bytes=[0;4];
            ch.encode_utf8(&mut bytes);
            first[bytes[0] as usize] |= if ch.is_ascii(){u8::MAX}else{next[(bytes[1]&63) as usize]};
        }
'''+s[b:]
p.write_text(s)
