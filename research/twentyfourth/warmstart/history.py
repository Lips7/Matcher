"""Audit the independent-lane mechanism using frozen local Git objects. No network."""
from pathlib import Path
from collections import Counter
import os,re,subprocess,sys
here=Path(__file__).resolve().parent
repo=Path(os.environ.get('MATCHER_REPO','/workspace/Matcher'))
def git(*args):
    return subprocess.check_output(['git','-C',str(repo),*args]).decode().strip()
tags=['validation','rethink','horizon','continuum','axiom']+[f'ongoing-{i:02}' for i in range(1,16)]+['candidates-16-23']
seen=set()
patterns={'warm':r'warm[- ]?up|warm (?:an?|the) (?:cursor|state)|warmstart',
          'seam':r'overlap|seam|lane boundar|split boundar|lane start|lane[_ ]width|stride|lane[_ ]layout|(?:lane|cursor).*seed|initiali[zs].*lane',
          'scan':r'scan_lanes|SHORT_LANES|(?:fn|struct) ordered|lane_overlap|\.ordered\('}
print('tag','commit','files','new','new_patches','warm','seam','scan','lane_edits',sep='\t')
for tag in tags:
    name='archive/matcher-'+tag
    head=git('rev-parse',name+'^{commit}')
    files=git('ls-tree','-r',head,'validation','experiments').splitlines()
    stats=Counter()
    for row in files:
        metadata,path=row.split('\t',1)
        if not path.lower().endswith(('.patch','.diff','.md','.rs','.py')):continue
        sha=metadata.split()[-1]
        stats['files']+=1
        if sha in seen:continue
        seen.add(sha)
        stats['new']+=1
        patch=path.endswith(('.patch','.diff'))
        stats['new_patches']+=int(patch)
        src=git('cat-file','blob',sha).splitlines()
        if patch and any(re.search('^diff --git .*matcher_rs/src/search/lanes.rs',line) for line in src):
            stats['lane_edits']+=1
            print('EDIT',tag,path,file=sys.stderr)
        for key,pat in patterns.items():
            matching=[(i,line) for i,line in enumerate(src,1) if (not patch or line.startswith('+')) and re.search(pat,line,re.I)]
            if matching:stats[key]+=1
            for i,line in matching:
                print(key,tag,path,i,line[:320],sep='\t',file=sys.stderr)
    print(name,head,*(stats[k] for k in ['files','new','new_patches','warm','seam','scan','lane_edits']),sep='\t',flush=True)
