"""Out-of-sample compound templates across scripts, including every length."""
import sys
sys.argv.append('--direct')
from summarize import collect, summary
for suffix in ('','-batch'):
    panel='batch' if suffix else 'single'
    data=collect('natural-cjk'+suffix+' natural-other'+suffix)
    print('Slice                            Fix  API      CPU     wall down   up    1-doc   replay')
    summary(panel,data)
    for script,languages in [('Han Chinese',['zh']),('CJK',['zh','ja','ko']),('other',['el','ar','hi','he','ru'])]:
        subset=[r for r in data if r[0][1].split('/')[1][:2] in languages]
        summary(script,subset)
        for n in ['128','512','2048']:
            sliced=[r for r in subset if r[0][1].split('/')[1].endswith(n)]
            summary(script+' '+n,sliced)
            if n=='2048':
                for mask in ['-head','-tail','-short','-medium','-long']:
                    summary(script+' '+n+' '+mask,[r for r in sliced if mask in r[0][1]])
