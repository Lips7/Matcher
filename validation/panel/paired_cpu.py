"""Run both full panels in alternating order. CPU includes setup and proof checks."""
import csv
import io
import resource
import statistics
import subprocess
import sys
import time

def cpu():
    r = resource.getrusage(resource.RUSAGE_CHILDREN)
    return r.ru_utime + r.ru_stime

def measure(binary, reverse):
    command = [binary, '--rounds', '4', '--repeat', '32']
    if reverse:
        command.append('--reverse')
    start = time.monotonic()
    before = cpu()
    rows = subprocess.check_output(command, text=True)
    cost = cpu() - before
    wall = time.monotonic() - start
    proof = sorted((r['group'],r['source'],r['api'],r['round'],r['signature'])
                   for r in csv.DictReader(io.StringIO(rows), delimiter='\t'))
    assert len(set(proof)) == len(proof) == 500
    return cost, wall, proof

if __name__ == '__main__':
    _, base, final = sys.argv
    expected = None
    print('block','base_cpu','final_cpu','cpu_pct','base_wall','final_wall','wall_pct',sep='\t')
    for index in range(6):
        order = [base,final,final,base] if index%2 == 0 else [final,base,base,final]
        samples = {base: [], final: []}
        for i,binary in enumerate(order):
            c,w,proof=measure(binary, i >= 2)
            if expected is None:
                expected = proof
            assert proof == expected
            samples[binary].append((c,w))
        line=[index+1]
        for k in (0,1):
            a,b=(statistics.mean(x[k] for x in samples[key]) for key in [base,final])
            line.extend([f'{a:.6f}',f'{b:.6f}',f'{100*(b/a-1):+.3f}'])
        print(*line,sep='\t',flush=True)
