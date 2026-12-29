"""All available archived natural-cjk comparisons to ends10 in this round."""
from audit import Binary,suffix,compare,suffix_sites,output,N,n,Path,cells
base=Binary("ends10")
scan='<matcher_rs::compiler::Compiled>::scan_folded::<false, false>'
visit='<matcher_rs::search::InStartOrder>::visit::<usize>'
symbols=[suffix,visit]
refs=[base.body(s)[1] for s in symbols]
def crossings(name,code):
    found=[]
    for pc,bs,text,ref in code:
        off=pc-code[0][0]
        if off in (0x1bc,0x23e):
            assert text.startswith('jne' if off==0x1bc else 'jmp')
            found.append((name,hex(off),text,bs.hex(),hex(pc),hex(pc+len(bs)-1),int(pc//64!=(pc+len(bs)-1)//64)))
    assert len(found)==2
    return found

branches=crossings('ends10',refs[0])
rows=[]
for digests in sorted(N.glob('*/runs/natural-cjk-*.digests')):
    if '-batch-' in digests.name or '-aa.' in digests.name: continue
    files=digests.read_text().splitlines()
    if files[0].split()[0]!=base.digest:continue
    sample=digests.stem.removeprefix('natural-cjk-')
    worker=Binary(sample)
    assert worker.digest==files[1].split()[0]
    group=[digests.parent.parent.name,sample]
    for sym,ref in zip(symbols,refs):
        meta,code=worker.body(sym)
        if sym==suffix:branches.extend(crossings(sample,code))
        group.extend([meta[0],meta[2],meta[3],meta[4],compare(ref,code)[0]])
    kinds=sorted({c[2] for c in suffix_sites(worker,worker.body(scan)[1])})
    group.append(','.join(kinds))
    for suffix2 in ['','-batch']:
        path=digests.parent/('natural-cjk'+suffix2+'-'+sample+'.tsv')
        if not path.exists():
            group+=['-']*4
            continue
        assert path.with_suffix('.digests').read_text().splitlines()[:2]==files[:2]
        plan={}
        drift=n.drift(n.read(digests.parent/('natural-cjk'+suffix2+'-aa.tsv'),plan=plan))
        sample_data=n.read(path,plan=plan)
        for label in ['ja','zh','ko','selected']:
            if label=='selected':
                keys={k for k in sample_data if k.replace('/batch_','/').removesuffix('_into') in {c.removesuffix('_into') for c in cells}}
            else:keys={k for k in sample_data if k.startswith('external/'+label+'-')}
            assert len(keys)==(4 if label=='selected' else 72)
            cpu=n.summarize({k:sample_data[k] for k in keys},drift)[2]
            group.append(f'{cpu:+.2%}')
    rows.append(group)
output('controls.tsv','run variant suffix suffixSize suffixMod64 suffixBind suffixShape visit visitSize visitMod64 visitBind visitShape scanCalls ja zh ko selected batchJA batchZH batchKO selectedBatch',rows)
output('branches.tsv','variant offset asm bytes firstByte lastByte split',branches)
