from pathlib import Path
import re,subprocess,sys
print("executable\tfunction\tstack_sub_bytes\tpage_steps\tcode_bytes")
for exe in sys.argv[1:]:
 for line in subprocess.check_output(["nm", "-SC", exe], text=True).splitlines():
  p=line.split(maxsplit=3)
  if len(p)!=4 or p[2] not in ('t','T') or 'matcher_rs::' not in p[3]:continue
  name=p[3].split("::")[-1]
  if name not in ('visit_plain','append_find_all','append_match_ids','match_ids_into','find_all_into'):
   if not 'PlainBlocks>::visit_ends::<true, (), matcher_rs::query::literals::plain::visit_plain' in p[3]:continue
   name='visit_ends'
  start,size=map(lambda x:int(x,16),p[:2])
  lines=subprocess.check_output(['objdump','-d','--no-show-raw-insn',f'--start-address={start}',f'--stop-address={start+112}',exe],text=True)
  subs=[int(x,16) for x in re.findall(r'\bsub\s+\$0x([0-9a-f]+),%rsp',lines)]
  print(Path(exe).name,name,sum(subs),subs.count(4096),size,sep='\t')
