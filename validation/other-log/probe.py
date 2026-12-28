from pathlib import Path
import random
root=Path(__file__).resolve().parent
p=Path("matcher_rs/benches/suite/varied.rs")
s=p.read_text().replace('''                if runner.selected(suite, &case) {''','''                if family=="compound" && size==32 {
                    for shape in ["short-inert","short-head","short-tail","long-inert","long-head","long-tail"] {
                        let probe=format!("{case}-probe-{shape}");
                        if runner.selected(suite,&probe){
                            measure(runner,suite,&probe,&alphabet,family,size);
                        }
                    }
                }
                if runner.selected(suite, &case) {''')
s=s.replace('''    proof::hash(&mut seed, case.as_bytes());''','''    let (original,probe)=case.split_once("-probe-").unwrap_or((case,""));
    proof::hash(&mut seed, original.as_bytes());''')
s=s.replace('''        let len = [3, 20, 180][row % 3] + text.pick(3);''','''        let len = if probe.is_empty(){[3, 20, 180][row%3]}else if probe.starts_with("short"){4}else{180} + text.pick(3);''')
s=s.replace('''        documents.push(words.join(" "));''','''        let mut doc=words.join(" ");
        if !probe.is_empty(){
            doc.make_ascii_lowercase();
            doc=doc.to_lowercase();
            if probe.starts_with("short"){
                doc.truncate(doc.floor_char_boundary(96));
            }
            let marker=if case.starts_with("ascii-"){"Q"}else{"Ａ"};
            if probe.ends_with("head"){doc.insert_str(0,marker);}
            if probe.ends_with("tail"){doc.push_str(marker);}
            let changed=T::NORMALIZE;
            let test=matcher_rs::Matcher::builder().add_literal(1,changed, "Ａ").build().unwrap();
            let _=test;
        }
        documents.push(doc);''').replace('''            let changed=T::NORMALIZE;
            let test=matcher_rs::Matcher::builder().add_literal(1,changed, "Ａ").build().unwrap();
            let _=test;
''','')
start=s.index('    assert!(\n        stats.matching_docs')
end=s.index('    let fingerprint',start)
s=s[:start]+'''    if probe.is_empty(){
'''+s[start:end]+'''    }
'''+s[end:]
p.write_text(s)
scripts=['ascii','han','cyrillic','mixed']
fixtures=[f'varied/{lang}-compound-32-probe-{width}-{shape}'for lang in scripts for width in ['short','long'] for shape in ['inert','head','tail']]
extra=[f'varied/{lang}-compound-{n}'for lang in scripts for n in (32,2048)] + ['corpus-dev/zh-short-mixed','corpus-dev/bank-compound']
for key,panels,apis in [('ablate',fixtures,['is_match','find','match_ids_into','find_all_into']),('ablate-ext',extra,['is_match','find','match_ids_into','find_all_into','batch_is_match','batch_find','batch_match_ids','batch_find_all'])]:
 entries=[f'{case}/{api}'for case in panels for api in apis]
 random.Random(11477).shuffle(entries)
 (root/(key+".txt")).write_text('\n'.join(entries)+'\n')
