"""Run from a Matcher checkout with its scripts/perf on PYTHONPATH."""
from collections import defaultdict
from pathlib import Path
import sys
import summary
import check

root=Path(__file__).resolve().parent
def main():
    labels=defaultdict(list)
    for row in (root/'results'/'labels').read_text().splitlines():
        panel,variant,*_=row.split()
        if variant=='aa' or (sys.argv[1:] and variant not in sys.argv[1:]):continue
        labels[variant].append(panel)
    print('panel mode fixtures cells geometric_CPU geometric_wall unit_CPU unit_wall replay_CPU replay_wall lower higher largest_share largest_fixture')
    for variant,panels in labels.items():
        print('\n',variant)
        for panel in panels:
            summary.report(panel,panel,variant)
        common=['novel-s','natural-cjk','natural-other','rules-eval','language-s','fresh-eval']
        if set(common)<=set(panels):summary.report('six shared panels',' '.join(common),variant)
        if 'novel-hold-s' in panels:summary.report('nine long panels',' '.join(common+['novel-hold-s','confirm-eval','hold-eval']),variant)
        for key in ['structural','structural-other','natural-other','natural-cjk']:
            if key not in panels:continue
            rows,noise=check.load(key,variant)
            by=defaultdict(list)
            for k,values in rows.items():
                typ=k.split('/')[1].split('-',2)[2].rstrip('0123456789')
                by[typ].append((k,values,noise))
            for name,values in sorted(by.items()):check.emit(key+' '+name,values)

if __name__=='__main__':main()
