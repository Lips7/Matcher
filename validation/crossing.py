"""Post-hoc diagnostic for frequency and length on untouched prose."""
from pathlib import Path
import sys
sys.path.insert(0,str(Path(__file__).resolve().parent/'holdout'))
from summary import report
for trial in ('source12','cert14','direct14'):
    for language in ('de','fr','es'):
        for size in ('short','medium'):
            for kind in ('main','rare'):
                key=f'-{size}-{kind}-'
                report(f'{trial}-{language}-{size[0]}-{kind}',f'more-{language}',trial,select=lambda k:key in k)
