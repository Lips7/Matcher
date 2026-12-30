"""Snapshot the static route estimates and independent AA costs. No executable runs."""
from collections import Counter
from hashlib import sha256
from pathlib import Path
import csv
import statistics
import sys

HERE = Path(__file__).resolve().parent
BASE = Path(sys.argv[1]).resolve() if len(sys.argv)>1 else HERE.parent
ROOT = BASE.parent
sys.path.insert(0, str(BASE/'costs'))
import weights


def load(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter='\t'))


def save(name, fields, rows):
    with (HERE/name).open('w') as f:
        w=csv.writer(f,delimiter='\t',lineterminator='\n')
        w.writerow(fields.split())
        w.writerows(rows)


def prepare():
    primary = BASE/'costs/weights.tsv'
    assert weights.sha(primary)=='3f1b221dc0c0dac426f078c36d5fa81f5ae2262b98f4db889b55e138bd7b8a07'
    fixed = {(r['panel'],r['cell']):r for r in load(primary)}
    assert len(fixed)==3096
    refs=['twelfth/contracts','twelfth/shifted','thirteenth/translation']
    sources=[]
    mix=[]
    for plan in sorted((BASE/'heads/plans').glob('*.txt')):
        p=plan.stem
        aa={}
        for ref in refs:
            tsv = ROOT/ref/'runs'/(p+'-aa.tsv')
            a,b,q = (line.split()[0] for line in tsv.with_suffix('.digests').read_text().splitlines())
            assert a==b=='0469aeb386ae56092c7906250a1860fb6d822cc2150ced52f31bd6d96f3be2ac'
            assert q==weights.sha(plan)
            digest=weights.sha(tsv)
            assert digest not in aa
            aa[digest]=weights.observations(tsv)
            sources.append((p,ref,digest))
        keys=plan.read_text().splitlines()
        assert all(set(values)==set(keys) for values in aa.values())
        for k in sorted(keys):
            obs = [values[k] for values in aa.values()]
            assert len({x[:3] for x in obs})==1
            c,u,proof=obs[0][:3]
            ns=statistics.median(x[-1] for x in obs)
            if (p,k) in fixed:
                r=fixed[p,k]
                assert (c,u,proof,ns)==(r['cpu'],r['units'],r['proof'],float(r['ns']))
                assert ','.join(aa)==r['control_sha256']
                suite='primary'
            elif p.endswith('-eval') and k.split('/')[-1].startswith('batch_'):
                suite='extra'
            else:
                suite={'books':'books','vocab':'vocab','unseen':'words','held':'software'}[p.split('-')[0]]
            mix.append((p,k,c,u,proof,ns,suite))
    print('workload',Counter(r[-1] for r in mix))
    save('weights.tsv','panel cell cpu units proof ns suite',mix)
    save('references.tsv','panel cohort sha256',sources)

    reach=load(BASE/'independent/reach.tsv')
    direct={r['name']:r for r in load(ROOT/'seventeenth/batch/rows.tsv') if r['chunk']=='full'}
    design={r['name']:r for r in load(BASE/'design/plan.tsv')}
    labels={r['name']:r for r in load(ROOT/'eleventh/stream-review/routes.tsv')}
    assert len(reach)==461 and len(direct)==85
    compact={r['name']:r for r in load(HERE/'compact.tsv')}
    cases=[]
    for row in reach:
        name=row['name']
        width=row['width']
        group=row['family']
        docs,through,hits=map(int,[row['docs'],row['through'],row['reports']])
        b=direct.get(name)
        if b:
            assert int(b['docs'])==docs
        # On non-remapped uncounted rows an exact ASCII-case-only short
        # input would have bypassed folded_reports even in the serial plan.
        overlap=b and not int(row['uncounted'])
        db=int(b['rows']) if overlap else 0
        hb=int(b['reports']) if overlap else 0
        assert 0<=db<=through<=docs and 0<=hb<=hits
        witness=''
        if name in compact:
            meta=compact[name]
            if int(meta['remap']):
                witness=docs-int(meta['over128' if int(meta['no_scalar']) else 'over512'])
        if group=='folded_case':
            assert (b is None)==(width=='long') and docs==through
            data=ROOT.parent/'continuum/unstable/novel/external'/(name+'.docs')
            lengths=[len(t.encode()) for t in data.read_text().splitlines()]
            assert len(lengths)==docs
            # The combined folded group has no scalar labels. For a
            # remapped witness >128 B joined_proofs returns Continue(false).
            if int(labels[name]['remap']):
                assert witness==sum(n<=128 for n in lengths)
            else:
                assert witness==''
                witness=docs
            assert (width=='long') == all(n>=1024 for n in lengths)
            assert width=='long' or max(lengths)<1024
        cases.append([name,group,width,row['tables'],docs,through,hits,db,hb,
                      witness,row['heads_seen'],row['retired'],row['cutPossible'],
                      design[name]['heads'],row['x64B']])
    save('routes.tsv','name family width table docs through reports batch_overlap_rows batch_overlap_reports witness_bound heads_seen retired cuts heads bytes40',cases)
    for f in (primary, BASE/'design/plan.tsv', BASE/'independent/reach.tsv', ROOT/'seventeenth/batch/rows.tsv', ROOT/'eleventh/stream-review/routes.tsv'):
        print(f.relative_to(ROOT),sha256(f.read_bytes()).hexdigest())


if __name__=='__main__':
    prepare()
