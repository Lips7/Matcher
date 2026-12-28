"""Verify every preserved run, including workloads outside the selected reports."""
from pathlib import Path
from check import n,root
from csv import DictReader
def main():
    plans = {}
    for line in (root/'labels').read_text().splitlines():
        row = line.split()
        if len(row) >= 5: plans[row[2]] = row
    cells = files = 0
    for sample in sorted((root/'runs').glob('*.tsv')):
        try:
            data = n.read(sample)
            assert all(len(pairs)>0 for pairs in data.values())
            if sample.stem in plans:
                cpu,plan,_,a,b,*params=plans[sample.stem]
                p=root/'plans'/(plan+'.txt')
                if p.exists():
                    expected=p.read_text().splitlines()
                    assert set(data)==set(expected),(len(data),len(expected))
                with sample.open() as f:
                    first=next(DictReader(f,delimiter='\t'))
                assert first['cpu']==cpu
                if len(params)==3:
                    assert all(len(pairs)==int(params[2]) for pairs in data.values())
            files+=1;cells+=len(data)
        except Exception as e:
            print('Invalid',sample.name,type(e).__name__,e)
    print(files,'validated run files with',cells,'selector measurements including controls')
    assert files==len(list((root/'runs').glob('*.tsv')))
if __name__=='__main__': main()
