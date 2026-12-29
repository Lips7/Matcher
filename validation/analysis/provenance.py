"""Tie worker images to Cargo freshness records and reject unverified target reuse."""
from pathlib import Path
import json, hashlib, sys
def sha(f):
    return hashlib.sha256(f.read_bytes()).hexdigest()
def check(path):
    bins=Path(sys.argv[2])
    print('alias\tlib_fresh\tprofile_fresh\tbinary_sha256\tindependent_rebuild')
    for row in path.read_text().splitlines():
        name, revision, tree, digest, loghash=row.split()
        exe=bins/('profile-'+name)
        log=exe.with_suffix('.json')
        if sha(exe)!=digest or sha(log)!=loghash:raise ValueError(name+' artifact changed')
        data=[json.loads(s) for s in log.read_text().splitlines()]
        def get(name,rows=data):
            r,=(r for r in rows if r.get('target',{}).get('name')==name)
            return r
        lib,runner=get('matcher_rs'),get('profile')
        if Path(lib['target']['src_path']).parents[2]!=Path(runner['target']['src_path']).parents[2]:
            raise ValueError(name+' mixed source')
        proof='-'
        if lib['fresh'] or runner['fresh']:
            alt=bins/('profile-verified-'+name.removeprefix('on-'))
            altlog=alt.with_suffix('.json')
            data=[json.loads(s) for s in altlog.read_text().splitlines()]
            for step in ('matcher_rs','profile'):
                stage=get(step,data)
                if stage['fresh'] or stage['target']['src_path']!=get(step)['target']['src_path']:
                    raise ValueError(name+' failed independent build')
            if sha(alt)!=digest:raise ValueError(name+' failed byte identity')
            proof=sha(altlog)
        print(name,lib['fresh'],runner['fresh'],digest,proof,sep='\t')
check(Path(sys.argv[1]))
