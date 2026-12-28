from pathlib import Path
p=Path(__file__).parent/'masks3.py'
s=p.read_text().replace('or mode==0','').replace('    ds =','    free = 0\n    ds =')
s=s.replace('        for h,p in enumerate(a):','''        if mode==0 and len(x)>3:
            if not free:free=255-int(t)
            best=max(range(8),key=lambda k: -1 if not free&(1<<k) else min(2,sum(int(masks[h][a[h]]&(1<<k)!=0) for h in range(len(a)))))
            k=best
            free &= ~(1<<k)
        for h,p in enumerate(a):''')
exec(s)
