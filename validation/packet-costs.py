"""Compare census-eligible batch contracts with unmodified contracts on the same dictionaries."""
import csv,sys
from pathlib import Path
base=Path(__file__).resolve().parent
sys.path.insert(0,str(base/'packets'))
from summary import report
file=base/'batch13-count.tsv'
if not file.exists():file=base/'analysis/batch13-count.tsv'
rows={r['name']:r for r in csv.DictReader(file.open(),delimiter='\t') if not r['name'].startswith('total-')}
ordinary='rules-batch fresh-batch confirm-batch hold-batch'
held='held-gtk held-vim held-jni held-pyo held-git'
for worker in sys.argv[1:] or ['batch13','batchbudget13']:
 print(worker)
 for name,panels in [('main',ordinary),('held',held)]:
    cases={k.split('/')[-2] for panel in panels.split() for k in (base/'packets/plans'/(panel+'.txt')).read_text().splitlines() if k.split('/')[-2] in rows}
    print(name,len(cases),'eligible dictionaries')
    for length in (['all','short','medium'] if name=='main' else ['all']):
        for api in ('complete','ids','positions','untouched','all'):
            def selected(k):
                _,case,method=k.split('/')
                return case in cases and (length=='all' or '-'+length+'-' in case) and {
                  'complete':method in ('batch_find_all','batch_match_ids'),'ids':method=='batch_match_ids',
                  'positions':method=='batch_find_all','untouched':method in ('batch_find','batch_is_match'),
                  'all':method.startswith('batch_')}[api]
            report(name+' '+length+' '+api,panels,worker,select=selected)
