"""Check normalization with early, late or absent proof independently of corpus rates."""
import random
from pathlib import Path
import sys
root=Path(sys.argv[1])/'external'
root.mkdir(exist_ok=True,parents=True)
out=[]
r=random.Random(19246)
for lang,unit in [('ascii','Living in the city today '),('mixed','Living in the café today '),('key','Living with Straße on 明天 '),('han','语言与空间分布从空中看 '),('cyr','Сегодня вечером тепло ')]:
    for n in [96,320,1000,4100]:
        for mode in ['miss','late','early','cross']:
            tag=f'art-{lang}-{n}-{mode}'
            dictionary=['needlematch']+[''.join(r.choices('fghjklmnpqrstvwxyz',k=7))for _ in range(255)]
            if len(sys.argv)>2: dictionary[-1]="météo"
            rows=[]
            for i in range(16):
                text=(unit*(n//len(unit.encode())+1))+str(i)
                if mode=='late':text+='NEEDLEmatch'
                if mode=='early':text='nEedlematch'+text
                if mode=='cross':
                    x=len(text.encode()[:60].decode(errors='ignore'))
                    text=text[:x]+'Needlematch'+text[x:]
                rows.append(text)
            for name,data in [('docs',rows),('rules',dictionary)]:
                (root/(tag+'.'+name)).write_text('\n'.join(data)+'\n')
            out.append(f'{tag}\tnormalize\t16\t256')
(root/'index.tsv').write_text('\n'.join(out)+'\n')
