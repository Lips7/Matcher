from pathlib import Path
import sys,statistics as st, math
sys.path.insert(0,"scripts/perf")
import native_report as n
root=Path(__file__).resolve().parent
plan={}
name=sys.argv[1]
base=sys.argv[2] if len(sys.argv)>2 else "shared"
control=n.read(root/(base+"-extensions.tsv"),plan=plan)
sample=n.read(root/(name+"-extensions.tsv"),plan=plan)
noise=n.drift(control)
print("Noise",*[round(100*math.expm1(v),2) for v in noise])
print("Group fixtures cells CPU wall lower higher")
selectors=[("all",""),("generated","varied-"),("corpus","corpus-"),("serial","serial"),("batch","batch"),("size32","-32/"),("size2048","-2048/")]
selectors+=[(f"{language}-{kind}",f"/{language}-{kind}-")for language in ["ascii","cyrillic","han","mixed"]for kind in ["compound","fold"]]
for label,sel in selectors:
 if sel=="serial":subset={k:v for k,v in sample.items()if "batch" not in k}
 else:subset={k:v for k,v in sample.items()if sel in k}
 c,s,p,q,f,h=n.summarize(subset,noise);print(f'{label:>20} {c:2} {s:3} {p:+6.2%} {q:+6.2%} {f:3} {h:3}')
for k,v in sample.items():
 if n.direction(v,noise)>0:print("higher",k,*(f'{math.expm1(x):+.2%}'for x in map(st.median,zip(*v))))
