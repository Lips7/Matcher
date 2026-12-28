#[test]
#[cfg(any(target_arch="x86",target_arch="x86_64"))]
fn critical_complete_witnesses(){
    use super::{Windows,pairs};
    use crate::search::{Patterns,simd::Backend};
    let mut seed=173535;
    let mut next=|m:usize|{seed=(seed as u32).wrapping_mul(1664525).wrapping_add(1013904223);(seed>>8) as usize%m};
    for cpu in Backend::supported(){
      let mut completed=0;
      let mut fallback=0;
      let mut partial=0;
      let mut counts=std::collections::BTreeMap::new();
      for n in [17,31,43,64,89,128,192] {
        if n>3*cpu.rows(){continue}
        for triples in [false,true] {
          let mut words:Vec<String>=["AAAAA","a界💡","中文","abc\0","abcd","abcde","abcdefg","abcdefghi", "💡","b💡","🇫🇷", "álpha", "長〜い〜長いテスト"].into_iter().map(String::from).collect();
          if triples {words.extend(["abc","界","\0\0\0"].into_iter().map(String::from));}
          let alpha=b"abcdefghXYZ%&()_-0123456789";
          for _ in words.len()..n{
            let mut s=String::new();
            for _ in 0..4+next(61){s.push(alpha[next(alpha.len())] as char);}
            words.push(s);
          }
          let mut text=String::new();
          let ends:Vec<u32>=words.iter().map(|s| {text.push_str(s); text.len() as u32}).collect();
          let patterns=Patterns{text:&text,ends:&ends};
          let words:Vec<_>=words.iter().map(String::as_str).collect();
          let Some(mut w)=Windows::build(&words,None) else {continue};
          w.pairs=pairs::build(&w.entries,cpu);
          let Some(p)=&w.pairs else {continue};
          *counts.entry(p.backend.rows()).or_insert(0)+=1;
          let reference=aho_corasick::AhoCorasick::new(&words).unwrap();
          for i in 0..600{
            let k=i%words.len();
            let mut s=String::new();
            let n=if i<170 {i} else {next(300)};
            for _ in 0..n{
              let letters=['a','_','b','A','界','ö','c','Z','💡','д','\0','💯'];
              s.push(letters[next(letters.len())]);
              if s.len()>=n{break;}
            }
            let mut doc=s[..s.floor_char_boundary(n)].to_owned();
            match next(9) {
              0=>doc=words[k].to_owned()+&doc,
              1=>doc.insert_str(doc.floor_char_boundary(n/2),words[k]),
              2=>doc.push_str(words[k]),
              3=>doc.push_str(&format!("AAAA-AAAA-AAAA-AAAA-{}",words[k])),
              4=>doc=doc.replace("界","界abcde"),
              5=>doc=doc.replace("💡","Á"),
              6=>doc=doc.replace("💯","💡é"),
              _=>(),
            }
            let actual=w.any(patterns,&doc);
            let matches:Vec<_>=reference.find_overlapping_iter(doc.as_bytes()).map(|m|(m.start(),m.end(),m.pattern().as_usize())).collect();
            let wanted=matches.iter().min().copied();
            match actual {
              Ok(Some(id))=>assert!(doc.contains(words[id])),
              Ok(None)=>assert!(matches.is_empty(),"{doc} {matches:?}"),
              Err(from)=>{
                assert!(doc.is_char_boundary(from));
                assert!(wanted.is_none_or(|(start,_,_)|start>=from),"late restart {from} {wanted:?} {doc:?}");
                fallback+=1;
              }
            }
            match w.first(patterns,&doc,false) {
              Ok(x)=>assert_eq!(x.map(|h|(h.start,h.end,h.pattern)),wanted,"first {doc:?}"),
              Err(from)=>assert!(wanted.is_none_or(|(start,_,_)|start>=from),"first {from} {wanted:?} {doc:?}"),
            }
            let mut got=Vec::new();
            if let Err(from)=w.scan(patterns,&doc,|h|{got.push((h.start,h.end,h.pattern)); usize::MAX}){
               assert!(doc.is_char_boundary(from));
               got.extend(matches.iter().copied().filter(|&(start,_,_)|start>=from));
            }
            got.sort_unstable();got.dedup();
            let mut expected=matches; expected.sort_unstable();
            assert_eq!(got,expected);
            completed+=1;
            if (32..67).contains(&doc.len()){partial+=1}
          }
        }
      }
      eprintln!("cpu rows {} mul {} ready {:?} cases {completed} fallbacks {fallback} 32..67 bytes {partial}",cpu.rows(),cpu.multiplier(),counts);
      assert!(completed>0);
    }
}
