#!/usr/bin/env python3
"""Report x86-64 frames and linked call edges of existing Matcher profile binaries.
Read only. No target execution. Requires GNU nm, readelf, objdump and Python 3.10+.
Run python3 stack-frames.py [directory-containing-profile-on-bounded-etc].
"""
import re
import sys
import hashlib
import subprocess
from pathlib import Path
from collections import Counter, defaultdict

def run(*args):
    return subprocess.check_output(args, text=True, errors="replace").splitlines()

def label(name):
    name = name.replace('matcher_rs::', '').replace('core::option::','')
    for typ in ('<search::dense::Table<false>>', '<search::Index>', '<matcher::Matcher>', '<compiler::Compiled>', '<search::lanes::PlainBlocks>', '<search::batch::BatchDfa>'):
        name = name.replace(typ, typ.split('::')[-1].removesuffix('>').removesuffix('<false>'))
    if name.startswith('search::lanes::scan_lanes::<'):
        if '::ordered::Stop' in name:
            return 'scan4'
        if '::scan_block' in name:
            return 'scan6'
    if name.endswith('}') and '>::{closure#' in name:
        return 'closure'
    if name.startswith("PlainBlocks::visit_ends::<"):
        return "blocks true" if "<true," in name[:36] else "blocks false"
    if name.startswith("Compiled::batch_proofs::<"):
        return "proofs " + ("ids" if "<false," in name[:36] else "find" if "Option<Match>" in name[:64] else "all")
    if name.startswith("BatchDfa::scan::<"):
        return 'batch ' + re.search(r'BatchDfa::scan::<\w+, \d+, BatchDfa::(\w+)',name).group(1)
    if name.startswith('Compiled::visit_proofs::<'):
        return 'Compiled::visit_proofs'
    if name.startswith("Table::ordered::<"):
        return name.removeprefix("Table::").replace("search::first::","")
    return name.split('::<')[0].replace("query::literals::plain::", "").replace("search::batch::","")

def inspect(binary):
    print("\n",binary.name,hashlib.sha256(binary.read_bytes()).hexdigest())
    starts = {}
    for line in run('nm','-nSC','--defined-only',binary):
        fields = line.split(maxsplit=3)
        if len(fields)==4 and fields[2] in ('t','T') and fields[3].lstrip('<').startswith('matcher_rs::'):
            starts[int(fields[0],16)] = fields[3]
    names = {k:label(v) for k,v in starts.items()}
    cfi = defaultdict(list)
    func = None
    for line in run('readelf','-W','--debug-dump=frames-interp',binary):
        if "FDE cie=" in line:
            func = int(line.split("pc=")[1].split("..")[0],16)
        elif func in names:
            row = re.match(r'^([0-9a-f]{8,})\s+(\w+)\+(\d+)\s',line)
            if row:
                cfi[func].append((int(row[1],16),row[2],int(row[3])))
    def peak(f):
        return max((size for _,reg,size in cfi[f] if reg=='rsp'), default=8)
    got = {}
    for line in run("readelf","-rW",binary):
        fields=line.split()
        if len(fields)==4 and fields[2]=="R_X86_64_RELATIVE":
            got[int(fields[0],16)]=int(fields[3],16)
    graph = defaultdict(set)
    aligned = defaultdict(list)
    probes = Counter()
    func = None
    prev = ''
    proc=subprocess.Popen(['objdump','-d','--no-show-raw-insn',binary],stdout=subprocess.PIPE,text=True,errors='replace')
    for line in proc.stdout:
        if line.startswith('0') and ' <' in line:
            func = int(line.split()[0],16)
            prev = ''
        elif func in names and ':\t' in line:
            loc,code = line.strip().split(':\t',1)
            if names[func]=='Matcher::match_ids_into' and (code.startswith(('push','pop')) or ',%rsp' in code):
                aligned[func].append(code)
            if code.startswith('movq') and '$0x0,(%rsp)' in code and '$0x1000,%rsp' in prev:
                probes[func]+=1
            prev=code
            if not code.startswith(('jmp ','call ')):
                continue
            op,arg,*_=code.split()
            dst=None
            if arg[0]!='*':
                dst=int(arg,16)
            elif '(%rip)' in arg and '#' in code:
                dst=got.get(int(code.split('#')[1].split()[0],16))
            if dst in names and dst!=func:
                entry=next(((reg,size) for addr,reg,size in reversed(cfi[func]) if addr<=int(loc,16)),('rsp',8))
                # A tail jmp reuses the caller's return address.
                graph[func].add((dst,(entry[1]-(8 if op=='jmp' else 0)) if entry[0]=='rsp' else -1,op))
    assert proc.wait()==0
    # For the one reported RBP-based frame, check the complete adjustment sequence.
    # x86-64 SysV incoming CFA aligned to 16. 56 bytes push+RA, then align
    # down to 32, then 0x560 bytes. Result 1440..1456 depending on caller.
    for f,ins in aligned.items():
        assert [i.split()[0] for i in ins]==['push']*6 + ['and','sub','lea']+['pop']*6
        assert 'ffe0,%rsp' in ins[6] and '0x560,%rsp' in ins[7]
        print(names[f],'RBP variable alignment CFA 1440..1456, use upper value in chains')
        graph[f] = {(d,1456 if s<0 and op=='call' else s,op) for d,s,op in graph[f]}
    groups=defaultdict(list)
    for key,name in names.items():
        groups[name].append(key)
    tracked=('scan4','scan6','Table::earliest','Index::earliest_pattern','Index::first_pattern','Compiled::find','Compiled::is_match','Compiled::append_find_all','Compiled::visit_proofs','Compiled::first_proof','Compiled::expression_positions','Compiled::expression_ids','Compiled::visit_views','Compiled::scan_joined','Compiled::scan_folded','Compiled::search','<search::backend::Backend>::find','visit_plain','finish_ordered')
    print("CFA bytes including return address / explicit page probe stores (ordered, blocks and batch frames)")
    for name,ids in sorted(groups.items()):
        if name in tracked or name.startswith(('ordered::','blocks ','proofs ','batch ','Matcher::batch_')):
            count=Counter((peak(f),probes[f]) for f in ids)
            bad=[hex(f) for f in ids if not cfi[f] or any(reg!='rsp' for _,reg,_ in cfi[f])]
            print(f'{name:<34}', ' '.join(f'{size}/{p} (n={n})' for (size,p),n in sorted(count.items())), 'check:'+str(bad) if bad else '')
    print('Direct callers of ordered and blocks (at actual call or adjusted for tail jmp, -1 unresolved CFA)')
    parents=defaultdict(set)
    for src,edges in graph.items():
        for dst,size,op in edges:
            if names[dst].startswith(('ordered::','blocks ')):
                parents[names[dst]].add((names[src],size,op))
    for key,entries in sorted(parents.items()):
        print(key,' '.join(f'{name[:64]}={size}'+('t' if op=='jmp' else '') for name,size,op in sorted(entries)))
    print("Selected linked chains; min/max total in bytes; components and PCs for largest chain")
    def chain(*labels):
        paths = [([f],[]) for f in groups[labels[0]]]
        for name in labels[1:]:
            paths = [(path+[dest],sizes+[size]) for path,sizes in paths for dest,size,op in graph[path[-1]] if names[dest]==name and size>=0]
        if not paths:
            return
        depths=sorted((sum(sizes)+peak(path[-1]),sizes+[peak(path[-1])],path) for path,sizes in paths)
        depth,sizes,path=depths[-1]
        print(' > '.join(labels),str(depths[0][0])+'..'+str(depth),'+'.join(map(str,sizes)),','.join(hex(f) for f in path))
    pair = 'ordered::<(u32, usize)>'
    unit = 'ordered::<()>'
    for name in sorted(groups):
        if name.startswith('ordered::'):
            chain(name,'scan4')
    chain('blocks true','scan6')
    chain('blocks false','scan6')
    for prefix in [[],['Compiled::find']]:
        chain(*prefix,'Index::earliest_pattern','Table::earliest',pair)
    chain('Table::earliest',pair)
    chain('Index::first_pattern','<search::backend::Backend>::find','ordered::<Hit>')
    chain('Compiled::is_match','Index::first_pattern','<search::backend::Backend>::find','ordered::<Hit>')
    chain('Compiled::find','Compiled::first_proof','ordered::<Match>')
    chain('Compiled::find','Compiled::first_proof','Compiled::visit_proofs','ordered::<bool>')
    for pre in ([],['Matcher::match_ids_into'],['Compiled::append_find_all']):
        for tail in ([unit],['blocks true'],['blocks true',unit]):
            chain(*pre,'visit_plain',*tail)
            if pre:
                chain(*pre,'visit_plain',*tail,'scan4' if tail[-1]==unit else 'scan6')
    for kind,api,method in [('ids','Matcher::batch_match_ids_into','Matcher::match_ids_into'),('find','Matcher::batch_find','Compiled::find'),('all','Matcher::batch_find_all_into','Compiled::append_find_all')]:
        chain(api,'proofs '+kind, 'batch evidence','finish_ordered',unit)
        chain(api,'batch '+('earliest' if kind=='find' else 'visit'),'finish_ordered',unit)
        for route in ('Compiled::expression_positions','Compiled::visit_views','Compiled::expression_ids','Compiled::search','Compiled::scan_joined','Compiled::scan_folded','Compiled::first_proof'):
            for out in (unit,'ordered::<usize>','ordered::<Option<usize>>','ordered::<bool>'):
                chain(api,'proofs '+kind,method,route,'blocks false',out)
                chain(api,'proofs '+kind,method,route,'Compiled::visit_proofs','blocks false',out)
    chain('Matcher::batch_find_all_into','proofs all','Compiled::append_find_all','Compiled::expression_positions','blocks false','ordered::<Option<usize>>','scan4')
    print('Chains here are static call edges only; check the source for mutual exclusion.')
    print('Direct visit_plain (>64-ID distinct path uses fresh predicate #6) closure frames')
    for f,name in starts.items():
        if names[f]=='blocks true':
            m = re.search('true, [()][()], matcher_rs::query::literals::plain::visit_plain::[{]closure#([0-9]+)[}]',name)
            if m:
                print(hex(f), 'closure',m[1], 'CFA', peak(f))
    print('Other edges relevant to reachability')
    extras=defaultdict(set)
    for src,edges in graph.items():
        if names[src] in tracked or names[src].startswith(('proofs ','batch ','Matcher::batch_')):
            for dst,size,op in edges:
                if names[dst] in tracked or names[dst].startswith(('proofs ','batch ','Matcher::batch_')):
                    extras[names[src]].add((names[dst],size))
    for src,entries in sorted(extras.items()):
        print(src, ' '.join(f'{n}={s}' for n,s in sorted(entries)))

if __name__=='__main__':
    root=Path(sys.argv[1] if len(sys.argv)>1 else '/workspace/scratch/batchlab')
    for kind in sys.argv[2:] or ('bounded','union6','guard6'):
        inspect(root / ('profile-on-'+kind))
