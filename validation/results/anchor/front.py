from pathlib import Path
p=Path('matcher_rs/src/compiler/anchors.rs')
s=p.read_text().replace('        for segments in segments.chunk_by','        let mut early_witness = false;\n        for segments in segments.chunk_by').replace('''            // The first positive is already satisfied''','''            early_witness |= positive == segments.len();
            // The first positive is already satisfied''').replace('        let mut early_witness = false;\n        for (id, offsets)','        for (id, offsets)').replace('                early_witness = true;\n','')
p.write_text(s)
p=Path('matcher_rs/src/query/anchors.rs')
s=p.read_text().replace('let witness = output.is_none();','let witness = output.is_none() && plan.early_witness;',1).replace('.group_ids(view, witness && plan.early_witness, scan);','.group_ids(view, witness, scan);')
p.write_text(s)
