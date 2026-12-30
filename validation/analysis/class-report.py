from pathlib import Path
import sys
root=Path(__file__).resolve().parent
where=root.parent/'fourteenth/witnesses'
sys.path.insert(0,str(where))
from summary import report
rows=[l.split() for l in (root/'classes').read_text().splitlines()[1:]]
for k in ['cert14','direct14']:
    print(k)
    for fam,tag in [('simple','novel-s novel-b novel-hold-s novel-hold-b'),('compound','rules-eval rules-batch fresh-eval confirm-eval hold-eval fresh-batch confirm-batch hold-batch language-s language-b'),('software','held-gtk held-vim held-jni held-pyo held-git'),('books','books-de books-es books-fr'),('vocab','vocab-de vocab-es vocab-fr')]:
        for sz in ('short','medium','long') if fam!='software' else ('all',):
            def include(key):
                name=key.split('/')[-2]
                return (sz=='all' or '-'+sz+'-' in name) and (fam in ('books','vocab','software') or any(name==r[1] and int(r[5]) for r in rows))
            report(f'{fam}-{sz}',tag,k,select=include)
