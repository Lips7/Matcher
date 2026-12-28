from pathlib import Path
p=Path('matcher_rs/src/compiler/group.rs')
s=p.read_text()
before='        // The identity plan may have the same expression dictionary'
assert before in s
p.write_text(s.replace(before, '''        // Local fault injection only, after the proposal populated the fact layout.
        if joint {
            return Err(MatcherError::AutomatonBuild {
                reason: "injected joint failure".to_owned(),
            });
        }
'''+before))
