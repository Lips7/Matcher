"""Load every external dictionary with the paired worker, then stop at zero."""
import os
from pathlib import Path
import re
from subprocess import run
import sys

root=Path(__file__).resolve().parent
data=root/'data'
cases=(data/'external/index.tsv').read_text().splitlines()
assert len(cases)==72
for row in cases:
    name,kind,rows,size=row.split('\t')
    result=run([sys.argv[1], 'external/'+name, 'match_ids_into', '--paired'],
               env=dict(os.environ, MATCHER_BENCH_DATA=str(data)), text=True,
               input='0\n', capture_output=True)
    output=result.stdout.splitlines()
    if result.returncode or len(output)!=2 or output[0]!='ready' or not re.fullmatch(
            rows+' [0-9a-f]{16}',output[1]):
        raise RuntimeError((name,result.stdout,result.stderr))
    print(name,output[1],sep='\t')
