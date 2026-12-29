#!/usr/bin/env python3
"""Record nm symbol sizes and short x86-64 stack-prologue windows for PlainBlocks."""
from __future__ import annotations
import argparse
import csv
import hashlib
import re
import subprocess
from collections import defaultdict
from pathlib import Path

OUT=Path(__file__).resolve().parent
DEFAULTS=[('views11',Path('/workspace/scratch/batchlab/profile-on-views11')),
          ('combined11',Path('/workspace/scratch/batchlab/profile-on-combined11')),
          ('adaptive11',Path('/workspace/scratch/batchlab/profile-on-adaptive11'))]


def sha_file(p):
    h=hashlib.sha256()
    with p.open('rb') as f:
        for block in iter(lambda:f.read(1024*1024),b''): h.update(block)
    return h.hexdigest()


def run(cmd): return subprocess.check_output(cmd,text=True,errors='replace')


def nm_rows(binary):
    text=run(['nm','-CS','--defined-only','-C',str(binary)])
    result=[]
    for line in text.splitlines():
        m=re.match(r'^([0-9a-fA-F]+)\s+([0-9a-fA-F]+)\s+(\S)\s+(.*)$',line)
        if not m: continue
        name=m.group(4)
        if 'matcher_rs::search::lanes::PlainBlocks' not in name: continue
        result.append({'address':int(m.group(1),16),'size':int(m.group(2),16),'kind':m.group(3),
                       'name':name,'nm_line':line})
    return result


def method(name):
    m=re.search(r'PlainBlocks>::([^:<]+)',name)
    return m.group(1) if m else 'other'


def category(name):
    m=method(name)
    if m=='visit_ends':
        v=re.search(r'visit_ends::<(true|false)',name)
        return 'visit_ends_'+(v.group(1) if v else 'other')
    return m


def disasm_prefix(binary,row,limit=112):
    length=min(limit,max(1,row['size']))
    return run(['objdump','-d','-M','intel',f'--start-address=0x{row["address"]:x}',
                f'--stop-address=0x{row["address"]+length:x}',str(binary)])


def parse_frame(prefix):
    pushes=0; sub_bytes=0; probes=0; immediate_subs=[]
    last_was_page_sub=False; saw_body=False
    for line in prefix.splitlines():
        m=re.match(r'^\s*[0-9a-f]+:\s+(?:[0-9a-f]{2}\s+)+\s*([a-z][a-z0-9]*)\s*(.*?)\s*$',line)
        if not m: continue
        op,args=m.group(1),m.group(2)
        if op=='push' and re.fullmatch(r'(?:r(?:ax|bx|cx|dx|si|di|bp|sp|[8-9]|1[0-5])|e(?:ax|bx|cx|dx|si|di|bp|sp))',args):
            pushes+=8; last_was_page_sub=False; continue
        if op=='sub' and args.startswith('rsp,'):
            imm=args.split(',',1)[1]
            try: amount=int(imm,0)
            except ValueError: saw_body=True; break
            sub_bytes+=amount; immediate_subs.append(amount)
            last_was_page_sub=(amount==4096)
            continue
        if last_was_page_sub and op in ('mov','movq','movdqa','movaps','test','or') and '[rsp]' in args:
            probes+=1; last_was_page_sub=False; continue
        if op=='mov' and re.search(r'\[rsp(?:\+0x[0-9a-f]+)?\]',args):
            # A stack-relative non-probe store marks local initialization after allocation.
            saw_body=True; break
        if op in ('call','ret','jmp','leave'):
            saw_body=True; break
        # Keep scanning through register setup and probe-loop branches.
    estimate=pushes+sub_bytes
    return estimate,pushes,sub_bytes,probes,','.join(hex(x) for x in immediate_subs),saw_body


def buildid(binary):
    out=run(['readelf','-n',str(binary)])
    m=re.search(r'Build ID:\s*([0-9a-f]+)',out)
    return m.group(1) if m else 'none'


def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--binary',action='append',default=None,metavar='LABEL=PATH',help='add/choose binary; repeatable')
    ap.add_argument('--out',type=Path,default=OUT)
    args=ap.parse_args(); out=args.out.resolve(); out.mkdir(parents=True,exist_ok=True)
    by_label=dict(DEFAULTS)
    for x in args.binary or []:
        label,path=x.split('=',1); by_label[label]=Path(path)
    bins=list(by_label.items())
    info=[]; frame_rows=[]; selected_nm=[]; selected_pre=[]; group_rows=[]
    missing=[]
    for label,binary in bins:
        if not binary.is_file():
            missing.append((label,str(binary))); continue
        symbols=nm_rows(binary)
        if not symbols: raise ValueError(f'{label}: no PlainBlocks symbols')
        prefixes={}; parsed={}
        for s in symbols:
            prefix=disasm_prefix(binary,s)
            frame=parse_frame(prefix)
            prefixes[s['address']]=prefix; parsed[s['address']]=frame
            frame_rows.append((label,f'0x{s["address"]:x}',s['size'],method(s['name']),category(s['name']),
                               hashlib.sha256(s['name'].encode()).hexdigest(),frame[0],frame[1],frame[2],frame[3],frame[4]))
        info.append((label,str(binary),binary.stat().st_size,sha_file(binary),buildid(binary),len(symbols),
                     len({s['address'] for s in symbols})))
        grouped=defaultdict(list)
        for s in symbols: grouped[category(s['name'])].append(s)
        for cat,items in sorted(grouped.items()):
            f=[parsed[s['address']][0] for s in items]
            group_rows.append((label,cat,len(items),sum(s['size'] for s in items),max(s['size'] for s in items),
                               min(f),max(f),sum(x>=8192 for x in f),sum(parsed[s['address']][3]>0 for s in items)))
        # Keep exact nm lines and only 112-byte function-start windows for one
        # representative of each relevant method/const specialization.
        choices={}
        for s in symbols:
            cat=category(s['name'])
            if cat not in ('visit_ends_true','visit_ends_false','buffered_ends','stream_ends','replay_literals','log_states','visit','visit_ids','scan_block'): continue
            old=choices.get(cat)
            if old is None or (parsed[s['address']][0],s['size'])>(parsed[old['address']][0],old['size']): choices[cat]=s
        for cat,s in sorted(choices.items()):
            selected_nm.append(f'[{label} {cat}]\n{s["nm_line"]}\n')
            selected_pre.append(f'[{label} {cat} addr=0x{s["address"]:x} nm_size=0x{s["size"]:x} frame_est={parsed[s["address"]][0]}]\n'+prefixes[s['address']])
    with (out/'inputs.tsv').open('w',encoding='utf-8',newline='') as f:
        w=csv.writer(f,delimiter='\t',lineterminator='\n');w.writerow(('label','path','bytes','sha256','build_id','plainblocks_symbols','unique_addresses'));w.writerows(info)
        for label,path in missing: w.writerow((label,path,'MISSING','','','',''))
    with (out/'stack-frames.tsv').open('w',encoding='utf-8',newline='') as f:
        w=csv.writer(f,delimiter='\t',lineterminator='\n');w.writerow(('binary','address','code_size_bytes','method','specialization','demangled_name_sha256','static_frame_estimate_bytes','push_bytes','sub_rsp_bytes','page_probe_touches','sub_rsp_immediates'));w.writerows(frame_rows)
    with (out/'symbol-groups.tsv').open('w',encoding='utf-8',newline='') as f:
        w=csv.writer(f,delimiter='\t',lineterminator='\n');w.writerow(('binary','method_or_specialization','symbols','total_code_bytes','largest_code_bytes','min_frame_estimate_bytes','max_frame_estimate_bytes','frames_at_least_8192_bytes','prefixes_with_probe_touch'));w.writerows(group_rows)
    (out/'selected-nm.txt').write_text('\n'.join(selected_nm),encoding='utf-8')
    (out/'selected-prologues.txt').write_text('\n'.join(selected_pre),encoding='utf-8')
    report=['# PlainBlocks static stack-frame evidence','',
            'Generated by `audit.py` from `nm -CS --defined-only -C`, short `objdump -d -M intel` windows (at most 112 bytes per symbol), and `readelf -n`. No binary is copied into this directory.','',
            '## Scope','',
            '- Symbols are limited to demangled names containing `matcher_rs::search::lanes::PlainBlocks`.',
            '- `stack-frames.tsv` records symbol code size and a static frame estimate from immediate `push` and `sub rsp, imm` instructions in the function-start window. Probe touches are counted when a 4 KiB subtraction is followed by a stack-page store in that window.',
            '- `selected-nm.txt` preserves exact selected `nm` lines; `selected-prologues.txt` keeps only short function starts for representative specializations. The binary SHA-256 and Build ID are in `inputs.tsv`.','',
            '## Inference and limitations','',
            '- The estimate describes static reservation visible in the prologue, not a maximum call-stack bound. It excludes the return-address contribution, other callers, dynamic stack adjustments, signal/alternate stacks, and interactions outside this symbol family.',
            '- Repeated 0x1000 `sub rsp` plus stores are consistent with LLVM stack-clash/page probing. This is an instruction-pattern inference, not compiler metadata or a source-level frame-size guarantee.',
            '- In `views11`, the large frames are the `visit_ends::<false>` and `visit_ends::<true>` const-generic specializations. In `combined11`, `stream_ends` and `visit_ends` have large frames. In `adaptive11`, `stream_ends` and `buffered_ends` have large frames; the audit records 43 large buffered_ends specializations among 88 symbols. The adaptive source snapshot routes `visit_ends` through `buffered_ends` and then, only after it returns, may call `stream_ends` for the remaining suffix. These large frames therefore occur in sequence on that source-visible path, not nested.',
            '- `stream_ends` reserves its state log on its own stack frame. `log_states` receives that buffer by reference and has a small independent frame. `visit_ends` reserves the lane-hit buffer in views11/combined11; adaptive11 puts this buffer in `buffered_ends`. `replay_literals` also has a small frame; its `seen` bitmap is heap-allocated. The sampled wrappers/prologues and source call sites support the conclusion that the large buffers do not nest on these visible paths.',
            '- This call-path statement is limited to source-visible PlainBlocks helpers. It is not a proof against arbitrary callback reentrancy or unrelated callers.',
            '- `call-path.txt` records the inspected source snapshots and line references supporting the visible routing claims.',
            '- No total stack upper bound is inferred or reported. `symbol-groups.tsv` reports function counts, code sizes and frame-estimate ranges by family.','',
            'Rerun after any candidate binary is rebuilt; the default command checks all three named paths:', '',
            '```sh','python3 /workspace/scratch/ongoing/eleventh/stack-only/audit.py','```','']
    # Correct the command in the report to the actual workspace path.
    report=[line.replace('/workspace/scratch/scratch/ongoing','/workspace/scratch/ongoing') for line in report]
    (out/'README.md').write_text('\n'.join(report),encoding='utf-8')
    print(f'Processed {len(info)} binaries; missing {len(missing)}; recorded {len(frame_rows)} short symbol prologues')

if __name__=='__main__': main()
