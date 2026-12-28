from pathlib import Path
g=Path('matcher_rs/src/compiler/group.rs')
s=g.read_text()
needle='        let distinct_conditions ='
assert s.count(needle)==1
s=s.replace(needle,'''        if joint {
            assert_eq!(layout.max_fanout(), max_fanout);
            let action = if super::plan::prefer_joint(source,max_fanout) { "keep" } else { "discard" };
            let bytes: usize = literals.iter().map(|t| t.len()).sum();
            print!("\\t{action}\\t{max_fanout}\\t{posting_count}\\t{distinct}\\t{bytes}");
        }
''' + needle)
g.write_text(s)
b=Path('matcher_rs/benches/suite')
varied=(b/'varied.rs').read_text().split('    let (matcher, ns, digest) = runner.build_timed')[0]+'    super::account(suite, case, kind, &rules);\n}\n'
decisions=(b/'decisions.rs').read_text()
decisions=decisions[:decisions.index('        let (matcher, ns, digest)')]+'        super::account("decisions",name,RuleKind::Expression,&rules);\n'+decisions[decisions.index('    };\n    let raw'):]
mixed=(b/'workloads.rs').read_text().split('                let mut documents')[0]+'''                super::account("mixed-rules",&case,RuleKind::Expression,&rules);
            }
        }
    }
}
'''
shapes=(b/'shapes.rs').read_text().split('    let (matcher, ns, digest)')[0]+'    super::account("literal-shape",case,RuleKind::Literal,rules);\n}\n'
batch=(b/'../batch/fixtures.rs').read_text()
batch=batch.replace('            let m = dict.build();','''            super::account("batch", "fixture", dict.kind, rules);
            let m = dict.build();''')
src=Path(__file__).with_name('driver.rs').read_text()
for name,r in [('varied',varied),('decisions',decisions),('mixed',mixed),('shapes',shapes),('batch',batch)]:
    src+=f'mod {name} {{\n{r}\n}}\n'
Path('matcher_rs/examples/fanout.rs').write_text(src)
