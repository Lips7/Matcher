"""Check the 21 pre-R25 study tags via local Git objects only. No corpus content."""
from pathlib import Path
import subprocess,os,re
repo=Path(os.environ.get('MATCHER_REPO','/workspace/Matcher'))
cmd=['git','-C',str(repo)]
tags=['validation','rethink','horizon','continuum','axiom']+[f'ongoing-{i:02}' for i in range(1,16)]+['candidates-16-23']
files={}
for t in tags:
    ref='archive/matcher-'+t
    src=subprocess.check_output(cmd+['ls-tree','-r',ref,'validation','experiments']).decode()
    for row in src.splitlines():
        meta,path=row.split('\t',1)
        if not path.endswith(('.patch','.diff','.md','.rs','.py')):continue
        files.setdefault(meta.split()[-1],(t,path))
terms=[r'component.{0,15}(state|truth)|bipartite|连通分量|连通块|truth table|disjoint.set|union.find',r'(?i)\bwaiting\b|\.nominations\b|\.notify\(|matching_indices|\.secondary\b|fn notify\s*\(']
patched=0
hits=[0]*len(terms)
with subprocess.Popen(cmd+['cat-file','--batch'],stdin=subprocess.PIPE,stdout=subprocess.PIPE) as proc:
    for digest,(tag,path) in files.items():
        proc.stdin.write((digest+'\n').encode())
        proc.stdin.flush()
        check,kind,size=proc.stdout.readline().decode().split()
        assert kind=='blob' and digest==check
        data=proc.stdout.read(int(size)).decode('utf8')
        assert proc.stdout.read(1)==b'\n'
        patch=path.endswith(('.patch','.diff'))
        if patch:
            data='\n'.join(r[1:] for r in data.splitlines() if r.startswith('+'))
            patched+=1
        for j,t in enumerate(terms):
            if j==1 and not patch:continue
            if re.search(t,data):
                hits[j]+=1
                print('semantic' if j==0 else 'collector',tag,path)
    proc.stdin.close()
    assert proc.wait()==0
print('objects',len(files),'patches',patched,'semantic',hits[0],'collector',hits[1])
