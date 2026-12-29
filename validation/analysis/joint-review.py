"""Read saved on-proof8 to on-joint9 process pairs and matching A/A controls. No matcher calls."""
import argparse, sys
from collections import Counter
from pathlib import Path
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--repo', type=Path, default=Path('/workspace/Matcher'))
parser.add_argument('--runs', type=Path, default=Path(__file__).resolve().parent/'integration'/'runs')
a = parser.parse_args()
sys.path.insert(0, str(a.repo/'scripts/perf'))
import native_report as n
panels = ('natural-other natural-cjk natural-other-batch natural-cjk-batch '
          'novel-s novel-hold-s novel-b novel-hold-b language-s language-b '
          'fresh-eval confirm-eval hold-eval rules-eval')
groups = {}
for panel in panels.split():
    plan = {}
    control = n.read(a.runs/f'{panel}-aa.tsv', plan=plan)
    drift = n.drift(control)
    base = {}
    sample = n.read(a.runs/f'{panel}-joint9.tsv', plan=plan, baselines=base)
    assert sample.keys() == control.keys()
    for key, pairs in sample.items():
        suite, fixture, method = key.split('/')
        assert key not in groups and len(pairs) == 2
        lang, width, band = fixture.split('-', 2)
        batch = method.startswith('batch_')
        witness = method in ('is_match','batch_is_match')
        if panel.startswith('natural-other'):
            tag = 'stable' if lang in ('ar', 'he', 'hi') else 'remapped'
        elif panel.startswith('natural'):
            tag = 'cjk'
        elif panel.startswith('novel'):
            tag = 'caseControl' if lang in ('ru','el') else 'caseFold'
        elif panel == 'rules-eval':
            tag = 'rules'
        elif panel.startswith('language'):
            tag = 'languages'
        else:
            tag = 'west'
        units, (cpu, wall) = base[key]
        groups[key] = dict(panel=panel, width=width, tag=tag, lang=lang, batch=batch,
            witness=witness, method=method, band=band, fixture=fixture, pairs=pairs, base=base[key],
            drift=n.direction(pairs, drift), control=control[key], ns=cpu/units)

def display(label, data, totals):
    cells = {k:v['pairs'] for k,v in data.items()}
    base = {k:v['base'] for k,v in data.items()}
    noise = {k:v['control'] for k,v in data.items()}
    flags = Counter(v['drift'] for v in data.values())
    fix, count, cpu, wall, *_ = n.summarize(cells, (0,0))
    unit, uwall, *_ = n.cost_mix(cells, base, replay=False)
    share = sum(v['ns'] for v in data.values())/sum(v['ns'] for v in totals.values())
    aa = n.summarize(noise, (0,0))[2]
    langs = {v['lang'] for v in data.values()}
    by_lang = [n.summarize({k:v['pairs'] for k,v in data.items() if v['lang']!=lang},(0,0))[2] for lang in langs] if len(langs)>1 else [cpu]
    print(f"{label:24} {fix:3} {count:4} {cpu:+7.2%} {wall:+7.2%} {unit:+7.2%} {uwall:+7.2%} {share:6.2%} {flags[-1]:3} {flags[1]:3} {aa:+7.2%} {min(by_lang):+7.2%} {max(by_lang):+7.2%}")
def select(rows, keep):
    return {k:v for k,v in rows.items() if keep(v)}
for batch in (False, True):
    rows = select(groups, lambda v: v['batch']==batch)
    print('batch' if batch else 'single')
    print('up', *(k for k,v in rows.items() if v['drift']>0))
    print('group                    fix APIs    gCPU   gWall    unit   uWall  share   -   +    aaCPU    lo/removed   hi')
    for width in ('all','short','medium','long'):
        block=select(rows, lambda v: width=='all' or v['width']==width)
        if not batch:
            assert len(block) == (1548 if width=='all' else 516)
        display(width, block, rows)
        for tag in ('stable','remapped','caseFold','caseControl','cjk','languages','rules','west'):
            subset=select(block, lambda v: v['tag']==tag)
            if subset:
                display(width+' '+tag, subset, block)
    for tag in ('stable','caseFold'):
        exposed=lambda v: ((v['width']=='short' or (v['width']=='medium' and not v['witness'])) if tag=='stable'
                           else (v['width']!='short' and not v['witness']))
        for valid in (True,False):
            subset=select(rows,lambda v: v['tag']==tag and valid==exposed(v))
            display(tag+(' likely' if valid else ' rest'), subset, rows)
    for width in ('medium','long'):
        block=select(rows,lambda v: v['width']==width)
        subset=select(block,lambda v: v['tag']=='caseFold' and not v['witness'])
        display(width+' case nonwit', subset, block)
        for band in ('case24','case128','case512'):
            display(width+' '+band+' nonwit', select(subset, lambda v: v['band']==band), block)
