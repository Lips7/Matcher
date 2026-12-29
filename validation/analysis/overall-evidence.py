"""Postprocess archived pairs, retaining both clocks and per-unit CPU weights."""
from pathlib import Path
import csv,sys
from collections import defaultdict
root=Path(__file__).resolve().parent
sys.path.insert(0,str(root/'noview-try/scripts/perf'))
import native_report as report
plans={r['fixture']:r for r in csv.DictReader((root/'noview-audit.tsv').open(),delimiter='\t') if r['suite'] in ['scale','cooccur','blind']}
sizes={line.split()[0]:int(line.split()[3]) for line in (root/'blend/data/external/index.tsv').read_text().splitlines()}
print("candidate panel stratum n cpu wall unit_cpu replay_cpu lower higher")
for candidate in ['fact','borrow','pivot','packed','noview','route','simple','pages','flatm','stamp','bare']:
 blend={};blend_costs={};blend_l=blend_h=0
 for panel in ['scale-ids','scale-batch','blind-ids','blind-batch','blind-bool','blind-all','cooccur-guard','cooccur-guard-b','blend-match_ids_into','blend-is_match','blend-find','blend-find_all_into']:
  path = root/'runs'/f'{panel}-{candidate}'
  if not path.with_suffix('.done').exists():continue
  layout,base={},{}
  d=report.drift(report.read(root/'runs'/f'{panel}-aa.tsv',plan=layout))
  cells=report.read(path.with_suffix('.tsv'),plan=layout,baselines=base)
  if panel.startswith('blend-'):
   blend.update(cells);blend_costs.update(base)
   low,high=report.summarize(cells,d)[-2:]
   blend_l+=low;blend_h+=high
  groups=defaultdict(dict)
  for name,pairs in cells.items():
   case=name.split('/')[1];api=name.split('/')[2]
   groups['all'][name]=pairs
   if panel.startswith('cooccur-'):groups[api][name]=pairs;continue
   if panel.startswith('blend-'):n=sizes[case]
   else:n=int(plans[case]['rules'])
   groups['small' if n<=64 else 'larger'][name]=pairs
   if panel.startswith('blind-') and candidate=='stamp':
    groups['eligible' if n<=64 and plans[case]['presence']=='1' else 'fallback'][name]=pairs
   if panel.startswith('scale-'):
    g=plans[case]
    group=('independent' if g['joined']=='0' else ('small' if n<=64 else 'large')+('-exact' if int(g['eligible']) else '-other'))
    groups[group][name]=pairs
  for kind,subset in groups.items():
   _,n,c,w,l,h=report.summarize(subset,d)
   unit=report.cost_mix(subset,base,replay=False)[0]
   replay=report.cost_mix(subset,base,replay=True)[0]
   print(candidate,panel,kind,n,*(f'{x:+.2%}' for x in (c,w,unit,replay)),l,h)

 if len(blend)==4*123:
  _,n,c,w,_,_=report.summarize(blend,(float("inf"),)*2)
  unit=report.cost_mix(blend,blend_costs,replay=False)[0]
  replay=report.cost_mix(blend,blend_costs,replay=True)[0]
  print(candidate,'blend-combined','all',n,*(f'{x:+.2%}' for x in (c,w,unit,replay)),blend_l,blend_h)
