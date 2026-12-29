import csv
with open(__file__.replace('groups.py','summary.tsv')) as f:rows=list(csv.DictReader(f,delimiter='\t'))
print("fixture                   cpu    old/new ordered     probes      steps     keys/mapped     hits/notify/raw-check      common bytes selected")
for r in rows:
 if r["family"] not in ("small","moderate"):continue
 def pair(k):
  return f"{float(r['old_'+k]):5.1f}/{float(r['new_'+k]):5.1f}"
 print(f"{r['case']:23} {float(r['cpu']):5.1f} {pair('ordered')} {pair('probes')} {pair('probe_steps')} {r['changed_raw_keys']:2} {float(r['new_mapped_hit']):5.1f} {float(r['new_joined_hit']):5.1f} {float(r['new_notify']):5.1f} {float(r['new_raw_check']):5.1f} {r['old_needles']:24} {r['new_needles']}")
