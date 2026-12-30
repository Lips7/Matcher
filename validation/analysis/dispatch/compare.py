"""Predicted exposure from counts.tsv, independent of timing. Pass the engine trial to join effects."""
from pathlib import Path
from collections import defaultdict
import csv,math,sys

here=Path(__file__).resolve().parent

def read(path):
    with path.open() as f: return list(csv.DictReader(f,delimiter='\t'))

def classes():
    counts={r['name']:r for r in read(here/'counts.tsv') if (r['max_or'],r['budget'],r['single_only'])==('1','4','False')}
    groups=defaultdict(set)
    for r in read(here.parents[1]/'fifteenth/costs/weights.tsv'):
        _,fixture,api=r['cell'].split('/')
        width=fixture.split('-')[1]
        batch=api.startswith('batch')
        row=counts.get(fixture)
        kind='other_api' if api not in ('find','batch_find') else 'unexposed' if not row else 'case' if row['family']=='folded_case' else 'other_dfa'
        for k in ['all',kind]+(['likely'] if kind in ('case','other_dfa') else []):
            groups['batch' if batch else 'single',width,k].add(r['cell'])
        if kind in ('case','other_dfa'):
            groups['batch' if batch else 'single',width,'existing_block' if int(row['blocked']) else 'added_buffer'].add(r['cell'])
    return groups

if __name__=='__main__':
    groups=classes()
    assert sum(len(g) for k,g in groups.items() if k[-1]=='all')==3096
    print('mode width class cells', 'gCPU gWall fixedCPU fixedWall' if len(sys.argv)>1 else '')
    data=None
    if len(sys.argv)>1:
        sys.path.insert(0,str(here.parents[1]/'fifteenth/costs'))
        import score
        data=score.load(Path(sys.argv[1]),'owners16')
    for k,cells in sorted(groups.items()):
        if data is None:print(*k,len(cells));continue
        records=[data[id] for id in sorted(cells)]
        def mean(i):
            return math.expm1(math.fsum(math.log1p(r[i]) for r in records)/len(records))
        def weighted(i):
            return math.fsum(r[1]*r[i] for r in records)/math.fsum(r[1] for r in records)
        print(*k,len(cells),*(f'{x:+.2%}' for x in (mean(2),mean(3),weighted(2),weighted(3))))
