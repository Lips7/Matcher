"""Offline x86-64 comparison. Requires Python 3 and GNU binutils."""
import csv,hashlib,math,statistics,subprocess,sys
from details import *
sys.path.insert(0, '/workspace/Matcher/scripts/perf')
import native_report as n

suffix='matcher_rs::views::mapping::changed_suffix'
def output(name,header,rows):
    with (here/name).open('w') as f:
        w=csv.writer(f,delimiter='\t',lineterminator='\n')
        w.writerow(header.split())
        w.writerows(rows)

def sha(raw):return hashlib.sha256(raw).hexdigest()
class Binary:
    def __init__(self,side):
        self.path=workers/('profile-on-'+side)
        self.data=self.path.read_bytes()
        self.digest=sha(self.data)
        def tool(*args):return subprocess.check_output([*args,self.path],text=True).splitlines()
        self.run=tool
        self.syms=defaultdict(list)
        for line in tool('nm','-S','-C','--defined-only'):
            d=line.split(maxsplit=3)
            if len(d)==4 and d[2] in ('t','T'):
                self.syms[d[3]].append((int(d[0],16),int(d[1],16),d[2]))
        self.reloc={int(x[0],16):int(x[3],16) for x in map(str.split,tool('readelf','-rW')) if len(x)==4 and x[2]=='R_X86_64_RELATIVE'}
        self.segments={}
        for line in tool('readelf','-WS'):
            m=re.search(r'\] (\.text|\.rodata) +PROGBITS +([0-9a-f]+) +([0-9a-f]+) +([0-9a-f]+)',line)
            if m:self.segments[m[1]]=tuple(int(x,16) for x in m.groups()[1:])
    def address(self,name):
        (start,length,binding),=set(self.syms[name])
        return start,length,binding
    def file(self,pc,length,segment='.text'):
        start,offset,size=self.segments[segment]
        assert start<=pc and pc+length<=start+size
        return offset+pc-start
    def body(self,name):
        addr,size,binding=self.address(name)
        file=self.file(addr,size)
        raw=self.data[file:file+size]
        code=[]
        for line in self.run('objdump','-d','-w','-Mintel','--start-address='+hex(addr),'--stop-address='+hex(addr+size)):
            m=re.match(r'\s*([0-9a-f]+):\t([0-9a-f ]+)\t(.+)',line)
            if not m:continue
            ip=int(m[1],16)
            bs=bytes.fromhex(m[2])
            text=m[3].split(' <')[0].strip()
            reloc=None
            # Mark a displacement only after checking the target computed from its bytes.
            if '[rip+' in text or '[rip-' in text:
                target=int(text.rsplit('# ',1)[1],16)
                disp=((target-ip-len(bs))&0xffffffff).to_bytes(4,'little')
                index=bs.index(disp)
                assert bs.count(disp)==1
                reloc=(index,4,target,'rip')
            elif (branch:=re.fullmatch(r'(?:call|j\w+)\s+([0-9a-f]+)',text)):
                target=int(branch[1],16)
                if not addr<=target<addr+size:
                    assert ip+len(bs)+int.from_bytes(bs[-4:],'little',signed=True)==target
                    reloc=(len(bs)-4,4,target,'branch')
            code.append((ip,bs,text,reloc))
        assert b''.join(o[1] for o in code)==raw
        return [hex(addr),hex(file),size,addr%64,binding,sha(raw)],code

def compare(left,right):
    # Difference in exactly the encoded PC-displacement field only.
    if b''.join(r[1] for r in left)==b''.join(r[1] for r in right):return 'identical',[]
    if len(left)!=len(right):return 'changed',[]
    diffs=[]
    for (a,ba,ta,ra),(b,bb,tb,rb) in zip(left,right):
        if ba==bb:continue
        if not ra or not rb or ra[0:2]!=rb[0:2] or ra[3]!=rb[3]:return 'changed',[]
        i,w=ra[:2]
        if ba[:i]+ba[i+w:]!=bb[:i]+bb[i+w:]:return 'changed',[]
        diffs.append((hex(a),hex(b),ra[3],hex(ra[2]),hex(rb[2])))
    return 'disp_only',diffs

def suffix_sites(worker,code):
    target=worker.address(suffix)[0]
    for ip,bs,text,ref in code:
        if not ref or not text.startswith('call'):continue
        dest=ref[2]
        if ref[3]=='branch' and dest==target:yield [hex(ip),bs.hex(),'rel32','-',hex(target)]
        if ref[3]=='rip' and worker.reloc.get(dest)==target:yield [hex(ip),bs.hex(),'GOT',hex(dest),hex(target)]

def main():
    pair=[Binary(s) for s in sides]
    panel='natural-cjk'
    native,orientation=[],[]
    for directory,sample,sign in [('probe','views11',1),('reverse','ends10',-1)]:
        base=N/directory/'runs'/panel
        prefix=str(base)+'-'
        hashes=Path(prefix+sample+'.digests').read_text().splitlines()
        for image in pair:assert image.digest+'  '+str(image.path) in hashes
        schedule={}
        drift=n.drift(n.read(Path(prefix+'aa.tsv'),plan=schedule))
        logs=n.read(Path(prefix+sample+'.tsv'),plan=schedule)
        proofs={cell:' '.join(sig[1:]) for cell,_,sig in schedule['schedule'][1]}
        adjusted={c:[(sign*a,sign*b) for a,b in values] for c,values in logs.items()}
        for c in cells:
            _,_,cpu,wall,lo,hi=n.summarize({c:adjusted[c]},drift)
            native.append([c,directory,f'{cpu:+.2%}',f'{wall:+.2%}',hi-lo,*[f'{math.expm1(v):.2%}' for v in drift]])
        orientation.append(proofs)
    output('native.tsv','cell run CPU Wall direction driftCPU driftWall',native)

    hot=set()
    attrib=[]
    differences=[]
    for cell in cells:
        (a,ta,pa,*xa),(b,tb,pb,*xb)=[delta(cell,s) for s in sides]
        assert pa==pb==orientation[0][cell]==orientation[1][cell]
        assert all(x==[2]+[0]*12 for x in xa+xb)
        for key in sorted(a.keys()|b.keys(),key=lambda k:(-a.get(k,{}).get('Ir',0),k)):
            left,right=a.get(key,Counter()),b.get(key,Counter())
            d={e:round(right[e]-left[e],5) for e in events+['suffixCalls']}
            obj,sym=key
            if 'matcher_rs::' in sym:assert d['Ir']==0 and d['Dw']==0
            if d['Bi'] or left['suffixCalls'] or right['suffixCalls']:
                assert d['Bi']==d['Dr']==left['suffixCalls']==right['suffixCalls'] and d['Bim']==0
            if any(d[e] for e in ['Ir','Dr','Dw','Bc','Bi','Bim']):
                differences.append([cell,obj,sym,*[d[e] for e in ('Ir','Dr','Dw','Bc','Bi','Bim')]])
            if obj=='worker' and (max(left['Ir']/ta['Ir'],right['Ir']/tb['Ir'])>=0.005 or d['Bi']):
                hot.add(sym)
                attrib.append([cell,sym,left['Ir'],right['Ir'],f"{left['Ir']/ta['Ir']:.2%}",left['suffixCalls'],*[d[e] for e in ('Dr','Dw','Bi','Bim','Bcm','I1mr','D1mr','D1mw')]])
        print(cell,pa,ta['Ir'],tb['Ir'],'hot',f"{sum(r[2] for r in attrib if r[0]==cell)/ta['Ir']:.2%}")
    output('changes.tsv','cell obj symbol dIr dDr dDw dBc dBi dBim',differences)
    output('hot.tsv','cell symbol Ir10 Ir11 share suffixCalls dDr dDw dBi dBim dBcm dI1mr dD1mr dD1mw',attrib)

    symbols,disp,calls=[],[],[]
    for symbol in sorted(hot):
        (ma,ac),(mb,bc)=[image.body(symbol) for image in pair]
        kind,offsets=compare(ac,bc)
        symbols.append([symbol,kind,*ma,*mb])
        if symbol==suffix:disp.extend([symbol,*row] for row in offsets)
        for label,image,ops in zip(sides,pair,[ac,bc]):
            calls.extend([symbol,label,*site] for site in suffix_sites(image,ops))
        if symbol==suffix:
            assert kind=='disp_only'
            masks=[]
            for image,ops in zip(pair,[ac,bc]):
                addr,={r[3][2] for r in ops if r[3] and r[3][3]=='rip' and r[3][2]<image.segments['.text'][0]}
                extent=2*0x110000
                start=image.file(addr,extent,'.rodata')
                masks.append(sha(image.data[start:start+extent]))
            assert len(set(masks))==1
            print('scalar mask',hex(addr),extent,masks[0])
    output('symbols.tsv','symbol relation start10 file10 size10 mod64_10 bind10 sha10 start11 file11 size11 mod64_11 bind11 sha11',symbols)
    output('displacements.tsv','symbol ins10 ins11 type target10 target11',disp)
    output('calls.tsv','symbol worker instruction hex form got resolved',calls)

if __name__=='__main__': main()
