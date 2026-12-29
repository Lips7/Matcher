"""Within-release link layout control, comparing entry mod 64 to 32."""
from pathlib import Path
import native_report as n
import csv
root=Path(__file__).resolve().parent
layout=list(csv.DictReader((root/'layout.tsv').open(),delimiter='\t'))
assert sorted(int(x['mod64']) for x in layout)==[0,16,32,48]
for group in ('natural','words'):
    wanted=set((root/'plans'/(group+'.txt')).read_text().splitlines())
    schedule={}
    print('group subset mod64 calls cpu wall unitCPU unitWall')
    for pos in [32,0,16,48]:
        base={}
        sample=n.read(root/'runs'/f'{group}-{pos}.tsv',plan=schedule,baselines=base)
        assert wanted==set(sample)
        for subset in (['all','tail','he','ar','control'] if group=='natural' else ['all']):
            cells={k:v for k,v in sample.items() if subset=='all' or (subset=='tail' and '-tail' in k)
                   or k.startswith('external/'+subset+'-') or (subset=='control' and '-tail' not in k)}
            _,c,cpu,wall,*_=n.summarize(cells,(0,0))
            u,w,*_=n.cost_mix(cells,base,replay=False)
            print(group,subset,pos,c,*(f'{v:+.2%}' for v in (cpu,wall,u,w)))
