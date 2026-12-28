"""Track bytes presented to the index and point at which the proof returned."""
from pathlib import Path
p=Path('matcher_rs/src/query/position.rs')
s=p.read_text()
s=s.replace("            let found = group.index.evidence(&view.text, witness, |pattern, span| {", """            let mut visited=0;
            let mut last=0;
            let found = group.index.evidence(&view.text, witness, |pattern, span| {
                visited+=1;
                last=span.end;""",1)
s=s.replace("            view.recycle(&mut scratch.projection);\n            found?;", """            eprintln!("TRACE {} {} {} {} {} {} {} {}",input.len(),view.text.len(),matches!(view.text,Cow::Owned(_)),visited,last,found.is_break(),prefix,group.ascii_folded);
            view.recycle(&mut scratch.projection);
            found?;""",1)
p.write_text(s)
