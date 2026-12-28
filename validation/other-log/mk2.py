from pathlib import Path
import subprocess
def base(path):return subprocess.check_output(['git','show',f'HEAD:{path}']).decode()
p=Path("matcher_rs/build.rs")
s=base(p).replace('    fs::write(\n        out.join("transform_scalar_mask.bin"),','''    let mut masks=String::from("match bits {");
    let norm=T::NORMALIZE.bits();
    let del=T::DELETE.bits();
    for bits in [norm, del,norm|del,flags::NON_ASCII_FOLD, T::DIACRITIC.bits(),T::CONFUSABLE.bits(),T::VARIANT.bits(), T::DIGIT.bits(),T::EMOJI.bits(),norm|T::DIACRITIC.bits(),norm|T::VARIANT.bits(), norm|del|T::VARIANT.bits()] {
        let mut prefix=[0u64;256];
        for (code,&mask) in scalar_mask.iter().enumerate() {
            if mask&bits==0 {continue}
            let ch=char::from_u32(code as u32).unwrap();
            let mut bytes = [0u8;4];
            ch.encode_utf8(&mut bytes);
            prefix[bytes[0] as usize] |= if ch.is_ascii(){u64::MAX}else{1u64<<(bytes[1]&63)};
        }
        let mut first=[0u8;256];let mut next=[1u8;64];
        let mut groups=[0u64;7];
        let mut items=prefix.into_iter().enumerate().filter(|&(_,mask)|mask!=0).collect::<Vec<_>>();
        items.sort_by_key(|&(_,mask)|std::cmp::Reverse(mask.count_ones()));
        for (lead,mask) in items {
            if mask==u64::MAX {first[lead]=1;continue}
            let index=groups.iter().enumerate().min_by_key(|&(_,m)|(m^mask).count_ones()).unwrap().0;
            first[lead]=2<<index;
            groups[index]|=mask;
        }
        for (i,group) in groups.into_iter().enumerate(){
            for (j,item) in next.iter_mut().enumerate(){
                if group&(1u64<<j)!=0 {*item|=2<<i;}
            }
        }
        masks.push_str(&format!("{bits} => Some(&Masks {{first:{first:?},next:{next:?}}}),\\n"));
    }
    masks.push_str("_=>None}");
    fs::write(out.join("transform_prefix.rs"), masks).unwrap();
    fs::write(
        out.join("transform_scalar_mask.bin"),''')
p.write_text(s)
p=Path("matcher_rs/src/views/mapping/mod.rs")
s=base(p).replace('''pub(crate) fn may_change(text: &str, bits: u16) -> bool {
    text.chars().any(|ch| scalar_mask(ch) & bits != 0)
}''','''struct Masks {
    first:[u8;256],
    next:[u8;64],
}

#[cfg(any(target_arch="x86",target_arch="x86_64"))]
#[target_feature(enable="avx512vbmi,avx512bw,avx512f")]
unsafe fn candidates(table:&Masks, window:&[u8;65])->u64{
    #[cfg(target_arch="x86")]
    use std::arch::x86::*;
    #[cfg(target_arch="x86_64")]
    use std::arch::x86_64::*;
    unsafe {
        let load=|p:*const u8|_mm512_loadu_si512(p.cast());
        let first = window.as_ptr();
        let table_start=table.first.as_ptr();
        let a = load(first);
        let b = load(first.add(1));
        let x=_mm512_permutex2var_epi8(load(table_start),a,load(table_start.add(64)));
        let y=_mm512_permutexvar_epi8(a,load(table_start.add(192)));
        let z=_mm512_permutexvar_epi8(b,load(table.next.as_ptr()));
        let lead=_mm512_mask_mov_epi8(x,_mm512_movepi8_mask(a),_mm512_maskz_mov_epi8(_mm512_cmpge_epu8_mask(a,_mm512_set1_epi8(-64)),y));
        _mm512_test_epi8_mask(lead,z)
    }
}

#[inline]
fn tables(bits:u16)->Option<&'static Masks>{
    #[cfg(any(target_arch="x86",target_arch="x86_64"))]
    if std::is_x86_feature_detected!("avx512vbmi") && std::is_x86_feature_detected!("avx512bw") && std::is_x86_feature_detected!("avx512f") {
        return include!(concat!(env!("OUT_DIR"), "/transform_prefix.rs"));
    }
    None
}

#[inline]
fn changes(text: &str, bits:u16) -> impl Iterator<Item=(usize,char,u16)> + '_ {
    let mut cursor=0;
    let mut pending=0u64;
    let mut table = if text.len()>=128 {tables(bits)}else{None};
    std::iter::from_fn(move || {
        loop {
            if pending!=0 {
                let slot=pending.trailing_zeros() as usize;
                pending &= pending-1;
                let start=cursor-64+slot;
                let ch=text[start..].chars().next().unwrap();
                let mask=scalar_mask(ch)&bits;
                if mask!=0 {return Some((start,ch,mask));}
            } else if let Some(t)=table {
                #[cfg(any(target_arch="x86",target_arch="x86_64"))]
                if let Some(window)=text.as_bytes()[cursor..].first_chunk::<65>() {
                    pending=unsafe{candidates(t,window)};
                    if pending.count_ones()<=16 {
                        cursor+=64;
                        continue;
                    }
                    pending=0;
                }
                table=None;
                cursor=text.ceil_char_boundary(cursor);
            } else {
                let mut chars=text[cursor..].chars();
                let (ch,mask)=chars.find_map(|ch|{
                    let mask=scalar_mask(ch)&bits;
                    (mask!=0).then_some((ch,mask))
                })?;
                cursor=text.len()-chars.as_str().len();
                return Some((cursor-ch.len_utf8(),ch,mask));
            }
        }
    })
}

pub(crate) fn may_change(text: &str, bits: u16) -> bool {
    if text.len() >= 128 {return changes(text,bits).next().is_some();}
    text.chars().any(|ch| scalar_mask(ch) & bits != 0)
}''')
s=s.replace('''    text[left..right]
        .char_indices()
        .filter_map(move |(start, ch)| {''','''    changes(&text[left..right], stage.keys.bits())
        .filter_map(move |(start, ch, _)| {''')
p.write_text(s)
