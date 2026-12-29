"""Generated clocks only. Do not call any profile worker."""
import contextlib, csv, io, json, os, tempfile
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch
import kit

plan=kit.read_plan()
rows={r['fixture']:r for r in plan}
def fake(cmd,**kwargs):
    assert Path(cmd[2])==kit.PERF/'native_pair.py'
    assert Path(cmd[3])==Path(cmd[4])==kit.WORKER
    cpu,pairs,blocks=map(int,(cmd[7],cmd[9],cmd[11]))
    cells=cmd[14:]
    assert len(cells)==12
    with Path(cmd[5]).open('x') as out:
        print('cell cpu passes units_per_pass proof block slot side cpu_ns wall_ns pair'.replace(' ','\t'),file=out)
        for cell in cells:
            r=rows[cell.split('/')[1]]
            assert kwargs['env']['MATCHER_BENCH_DATA']==str(kit.SCRATCH/r['data'])
            for p in range(pairs):
                for b in range(blocks):
                    for i,s in enumerate(('0110','1001')[(p+b)%2]):
                        ns=800
                        if s=='1':
                            if '@rows,batch:' in cell:ns=900
                            if '@batch,reuse:' in cell:ns=600
                        work=ns*int(r['docs'])*(p+1)
                        print(cell,cpu,p+1,r['docs'],r['proof'],p*blocks+b,i,s,work,work*2,p,sep='\t',file=out)

args=SimpleNamespace(cpus=str(min(os.sched_getaffinity(0))),pairs=2,blocks=4,ms=3)
with tempfile.TemporaryDirectory(dir=kit.HERE) as tmp, contextlib.redirect_stdout(io.StringIO()):
    folder=Path(tmp)
    with patch.object(kit,'check'), patch.object(kit.subprocess,'run',side_effect=fake) as mock:
        kit.run(folder,args)
        kit.run(folder,args)
        assert mock.call_count==40
        kit.analyze(folder)
    with (folder/'summary.tsv').open() as f:
        for r in csv.DictReader(f,delimiter='\t'):
            own=r['mode']=='owned'
            for clock in ('cpu','wall'):
                for v in ('median','docs','unit'):
                    assert float(r[clock+'_'+v+'_pct'])==(12.5 if own else -25.0)
                assert float(r[clock+'_aa_p90_pct'])==0
            assert int(r['increases' if own else 'reductions'])==int(r['cells'])
    cfg=json.loads((folder/'config.json').read_text())
    r=plan[0];cpu=cfg['cpu'][r['fixture']]
    path=folder/(r['fixture']+'.tsv')
    original=path.read_text()
    for bad in [original.replace(r['proof'],'bad',1),original.replace('\t'+r['docs']+'\t','\t0\t',1),original[:original.rfind('\n',0,-1)]+'\n']:
        path.write_text(bad)
        try:kit.load(path,r,cfg,cpu)
        except AssertionError:pass
        else:raise ValueError('invalid workload accepted')
print('PASS synthetic run, resume, both weighting schemes, signs, proof, units and incomplete blocks')
