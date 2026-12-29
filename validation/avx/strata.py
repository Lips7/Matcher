from summary import report
import sys
v="avxends10"
panels='held-git held-gtk held-jni held-pyo held-vim'
report('held',panels,v)
for f in ['mix16','mix64','mix128','raw64','control64']:
 report(f,panels,v,select=lambda k:f+'/' in k)
for p in panels.split():
 report(p,p,v)
