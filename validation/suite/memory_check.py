"""Run isolated build allocation counters on matching standard cases."""
import csv
import subprocess
import sys
from pathlib import Path
root = Path(__file__).parent
with (root / 'base.standard').open() as source:
    rows = [(r['suite'],r['case']) for r in csv.DictReader(source, delimiter='\t') if r['query']=='build']
# The sparse 8K case is in the full suite only.
rows.append(('mixed-rules','8192-t25-sparse'))
with (root / 'memory.tsv').open('w') as f:
    print('suite', 'case', 'base_alloc', 'base_peak', 'base_net', 'final_alloc', 'final_peak', 'final_net', sep='\t', file=f)
    for suite, name in rows:
        def counters(binary):
            result = subprocess.check_output([binary, f'{suite}/{name}', 'build'],text=True)
            values = result.strip().splitlines()[-1].split('\t')
            assert values[0]=='build' and len(values)==4
            return [int(n) for n in values[1:]]
        print(suite, name, *counters(sys.argv[1]), *counters(sys.argv[2]), sep='\t', file=f, flush=True)
