"""Mirror five warmed instances of a single image on one core, including two raw controls."""
from contextlib import ExitStack
from pathlib import Path
from hashlib import sha256
import sys,os,csv,statistics,random
import native_pair as n
root=Path(__file__).resolve().parent
variants=('literal','expression','normalize','mixed','literal')
apis=['is_match','find','match_ids_into','find_all_into']
def rows():
    return list(csv.reader((root/'prepared/cross.tsv').open(),delimiter='\t'))
def schedule():
    jobs=[[] for _ in range(5)]
    for i,r in enumerate(sorted(rows(),key=lambda r:sha256(r[1].encode()).digest())):
        tier=['short','medium','long'].index(r[3])
        for batch in (0,1):
            for j,api in enumerate(apis):
                key='batch_'+api.removesuffix('_into') if batch else api
                jobs[i%5].append((tier,batch,i//5,j,r[1],key,int(r[5])))
    for cpu,seq in enumerate(jobs):
        seq.sort(key=lambda r:(r[1],r[0],r[2],r[3]))
        for k in range(0,len(seq),16):
            path=root/'plans'/f'{cpu}-{k//16:02d}.tsv'
            path.write_text(''.join(f'{w[4]}\t{w[5]}\t{w[6]}\n' for w in seq[k:k+16]))
def measure(plan,exe,cpu,output):
    os.sched_setaffinity(0,{cpu})
    rows=list(csv.reader(plan.open(),delimiter='\t'))
    with output.open('x') as f:
        writer=csv.writer(f,delimiter='\t',lineterminator='\n')
        writer.writerow(('name','api','cpu','variant','pair','slot','side','passes','docs','proof','cpu_ns','wall_ns'))
        for name,api,docs in rows:
            order=list(range(5))
            random.Random(sha256((name+'/'+api).encode()).digest()).shuffle(order)
            seen={}
            for pair in (0,1):
                if pair:order.reverse()
                with ExitStack() as stack:
                    workers={i:stack.enter_context(n.worker(exe,'external/'+name+'-'+variants[i],api)) for i in order}
                    # Each treatment gets a CPU budget even when its cost differs severalfold.
                    passes={i:n.calibrate([workers[i]],2_000_000) for i in order}
                    samples=[(i,*workers[i][0](passes[i])) for i in order+order[::-1]]
                    proofs={}
                    for i in order:
                        child=workers[i][1]
                        text,_=child.communicate('0\n')
                        units,proof=text.split()
                        assert child.returncode==0 and int(units)==int(docs) and len(proof)==16
                        assert seen.setdefault(variants[i],proof)==proof
                        proofs[i]=proof
                    for slot,(i,cpu_ns,wall_ns) in enumerate(samples):
                        assert min(cpu_ns,wall_ns)>0
                        writer.writerow((name,api,cpu,variants[i],pair,slot,i,passes[i],docs,proofs[i],cpu_ns,wall_ns))
                    f.flush()
if __name__=='__main__':
    if sys.argv[1]=='plan':
        schedule()
    else:
        measure(Path(sys.argv[1]),Path(sys.argv[2]),int(sys.argv[3]),Path(sys.argv[4]))
