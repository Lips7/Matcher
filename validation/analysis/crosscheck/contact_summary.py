"""Recompute the aggregates in CONTACT.md from the two included static tables."""
import csv,statistics
from pathlib import Path
here=Path(__file__).resolve().parent
def table(p):
    with (here/p).open() as stream:
        return list(csv.DictReader(stream,delimiter='\t'))
def summarize(name,rows):
    def total(key):return sum(int(r[key]) for r in rows)
    print(name,len(rows),total('contacts_checked'),*[total('clear'+r) for r in ['0','1','2','exact']],
          total('fallbackBytes' if 'fallbackBytes' in rows[0] else 'restart_B'),
          *[total('clear_B'+r) for r in ['0','1','2','exact']],
          *[statistics.median(int(x['features'+r]) for x in rows) for r in ['0','1','2']],sep='\t')
M=table('opportunities.tsv')
P=table('inputs.tsv')
print('group','sets','restarts','clear0','clear1','clear2','clear_exact','restart_B',
      'clear0_B','clear1_B','clear2_B','exact_B','med0','med1','med2',sep='\t')
summarize('main',M)
summarize('main.short',[r for r in M if '-short-' in r['name']])
summarize('main.medium',[r for r in M if '-medium-' in r['name']])
summarize('main.excess',[r for r in M if int(r['extraBytes'])>0])
summarize('de-medium-localized',[r for r in M if r['name']=='de-medium-localized'])
for suite in ('git','gtk','vim'):
    summarize('held-'+suite,[r for r in table('software.tsv') if r['name'].startswith('held-'+suite)])
for group,prefix in [('holdout','more-'),('cross','x')]:
    R=[r for r in P if r['name'].startswith(prefix)]
    summarize(group,R)
    summarize(group+'.short.rare',[r for r in R if '-short-rare' in r['name']])
    summarize(group+'.short.rare.de',[r for r in R if 'de-short-rare' in r['name']])
