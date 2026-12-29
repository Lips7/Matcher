"""Check whether non-displacement changes are localized to calls and padding."""
from audit import *
from difflib import SequenceMatcher
def normalize(worker,ops):
    sites={int(r[0],16) for r in suffix_sites(worker,ops)}
    codes=[]
    for ip,bs,text,ref in ops:
        if 'nop' in text or bs==b'\x66\x90':continue
        if ip in sites:text='call changed_suffix'
        elif ref and ref[3]=='rip':
            text=re.sub(r'\[rip[+-]0x[0-9a-f]+\]','[rip+...]',text.split('#')[0].strip())
        elif re.match(r'(call|j\w+) +[0-9a-f]+$', text):text=text.split()[0]
        codes.append(text)
    return codes
if __name__=='__main__':
    with open('symbols.tsv') as f:
        syms=[r['symbol'] for r in csv.DictReader(f,delimiter='\t') if r['relation']=='changed']
    pair=[Binary(s) for s in sides]
    for sym in syms:
        a,b=[normalize(w,w.body(sym)[1]) for w in pair]
        print(sym,len(a),len(b),a==b)
        for t,i,j,k,m in SequenceMatcher(None,a,b,autojunk=False).get_opcodes():
            if t!='equal':print(t,i,j,k,m,a[i:j][:3],b[k:m][:3])
