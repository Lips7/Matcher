// Append to matcher_rs/tests/unit/query/frontier.rs in a private test checkout.
#[test]
#[ignore]
fn long_start_oracle() {
    const LEFT: &[usize]=&[0,1,2,3,4,11,31,59,60,61,62,63,64,65,88,96,103,111,115,116,117,118,119,120,121,122,123,124,125,126,127,128,129,130,133,137,250,251,252,253,254,255,256,4091,4092,4093,4094,4095,4096];
    const EDGES: &[&str]=&[" ",".","","x","™","⾒","ß","Ａ","㍿","🪐","𐐀","İ","_", "，","K","a","中"];
    let mut seed=0xece6af02039b1dc1u64;
    let mut draw=|limit:usize| {seed^=seed<<13; seed^=seed>>7; seed^=seed<<17; seed as usize %limit};
    let mut checks=0;
    let mut active=0;
    let mut passed=0;
    let mut matched=0;
    let mut raw_guards=0;
    let mut remapped=0;
    let mut barrier=0;
    let mut admitted=0;
    let mut scratch=Scratch::new();
    let mut all=Vec::new();
    let mut shapes=[0;12];
    let mut winners=[0;12];
    const DICTS:usize=256;
    for dict in 0..DICTS {
        let family=dict%4;
        let n=[12,24,64,128][(dict/4)%4];
        let mut words=Vec::new();
        let mut rows=Vec::new();
        let mut kinds=Vec::new();
        let mut head=Vec::new();
        let mut second=Vec::new();
        for i in 0..n {
            let c=char::from_u32(0x5300+((dict*17+i)%1300) as u32).unwrap();
            let leading=["a","b","e","t","o","y","z","q","s","m","v"][draw(11)];
            let raw=i%2==0;
            let (a,b)=match family {
                0 => (format!("{leading}{i}"), format!("m{i}k")),
                1 => if raw { (format!("ß{i}"), format!("Ｚ{i}")) } else { (format!("ss{i}"),format!("z{i}")) },
                2 => (format!("見{c}"), format!("明{c}")),
                _ => if raw { (format!("Ж{c}"),format!("Ж{c}Ж")) } else { (format!("ж{c}"),format!("ж{c}ж")) },
            };
            let kind=if i<2 {0} else if i==2 {2} else if i==3 {4}
                    else if i%12==0 {9} else if i%12==1 {10} else {1+draw(8)};
            let mut kind=kind;
            if family==2 && !raw && matches!(kind,0|1|10) {kind=4;}
            if i==3 && family==2 { kind=5; }
            let rule=match kind {
                0=>format!(r"\b{a}\b"),
                1=>format!(r"\b{a}\b~{b}"),
                2=>format!("{a}&{b}"),
                3=>format!("{a}~{b}"),
                4=>format!("{a}{{2,}}"),
                5=>format!("{a}|{b}~{b}{b}"),
                6=>format!("{b}&{a}"),
                7=>format!("{a}|{b}{a}&{b}"),
                8=>format!("{a}~{b}"),
                9=>format!("{a}{{2}}"),
                _=>format!(r"{a}~\b{b}\b"),
            };
            if raw && matches!(kind,0|1|10){raw_guards+=1;}
            words.push(rule);
            head.push(a);
            second.push(b);
            kinds.push(kind);
        }
        for (i,w) in words.iter().enumerate(){
            rows.push((if i%2==0{Transform::NONE}else{Transform::NORMALIZE},w.as_str()));
        }
        let c=compile(&rows);
        let group=c.joint_fold().or_else(||c.remapped());
        admitted+=usize::from(group.is_some_and(|g|g.starts.is_some()));
        remapped+=usize::from(c.remapped().is_some());
        barrier+=usize::from(group.is_some_and(|g|g.normalization_check.is_some()));
        for j in 0..64 {
            let i=if j<4 {j} else {draw(n)};
            let kind=kinds[i];
            shapes[kind]+=1;
            let at=if j<15 {draw(52)} else {LEFT[j-15]};
            let edge=if j<4 {" "} else {EDGES[draw(EDGES.len())]};
            let other=EDGES[draw(EDGES.len())];
            let a=&head[i];
            let b=&second[i];
            let alt=a.replace('見',"⾒").replace('ж',"Ж").replace('ß',"ss").to_uppercase();
            let mut text=".".repeat(at);
            text.push_str(edge);
            match j%8 {
                0=>text.push_str(a),
                1=>text.push_str(&alt),
                2=>text.push_str(&format!("{a}{a}{a}")),
                3=>text.push_str(b),
                4=>text.push_str(&format!("{a} {b}")),
                5=>text.push_str(&format!("{b}{a}")),
                6=>text.push_str(&format!("{a} {a}")),
                _=>text.push_str(&format!("{alt} {a}")),
            }
            text.push_str(other);
            for _ in 0..draw(8) {
                let idx=draw(n);
                text.push(' ');
                text.push_str(&head[idx]);
            }
            let filler=if draw(8)==0 {"™Ａ豈ß⾒𐐀"}else{"."};
            let length=4096+draw(128);
            if length>text.len() { text.push_str(&filler.repeat((length-text.len()).div_ceil(filler.len()))); }
            if j%3!=0 {text.push_str(b);}
            if j%5!=0 {text.push_str(a);}
            if j%7==0 {text.push_str(&alt);}
            all.clear();
            c.append_find_all(&text,&mut all);
            let expected=all.iter().min_by_key(|m|(m.start,m.end,m.id)).copied();
            let single=c.find(&text);
            assert_eq!(single,expected,"dict={dict} row={j} rule={:?} at={at} head={:?}",words[i],&text[..text.floor_char_boundary(195)]);
            checks+=1;
            matched+=usize::from(single.is_some());
            if let Some(g)=group && g.starts.is_some() && !(g.requires_non_ascii && text.is_ascii()){
                active+=1;
                if let Some(hit)=g.check_starts(&text,&mut scratch) {
                    assert_eq!(Some(hit),expected,"direct probe dict={dict} row={j}");
                    passed+=1;
                    winners[kinds[hit.id as usize]]+=1;
                }
            }
        }
    }
    println!("Dictionaries {DICTS} admitted {admitted} remapped {remapped} barrier {barrier} raw guards {raw_guards}");
    println!("Rows {checks} matches {matched} attempted {active} early {passed}");
    println!("Injected {shapes:?} resolved {winners:?}");
    assert!(admitted>128 && passed>2000 && remapped>40 && barrier>20);
}
