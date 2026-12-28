"""Check the single-first panels, including the unseen language suite."""
from check import ROOT, check_callgrind, emit, external_proofs, native, rows, validate_run
from collections import defaultdict
import statistics as st
import math


def api(key):
    return key.rsplit("/", 1)[-1].partition("@")[0]


def balance(label, cells):
    raw = defaultdict(lambda: defaultdict(list))
    for k, pairs in cells.items():
        raw[k.rsplit("/", 1)[0]][api(k).removesuffix("_into")].append(
            tuple(map(st.median, zip(*pairs)))
        )
    def average(pairs):
        return tuple(map(st.mean, zip(*pairs)))
    values = average(average(average(v) for v in case.values()) for case in raw.values())
    print(label, "five contracts", *(f"{math.expm1(x):+.2%}" for x in values))


def report(label, cases, drift, *, external=False):
    print("A/A", label, *(f"{math.expm1(x):.2%}" for x in drift))
    emit(label, cases, drift)
    for name in sorted(set(map(api, cases))):
        emit(label+" "+name, {k:v for k,v in cases.items() if api(k)==name}, drift)
    if external:
        for field in (1, 2):
            kinds = {k:k.split("/")[1].split("-",2)[field] for k in cases}
            for name in sorted(set(kinds.values())):
                emit(label+" "+name, {k:v for k,v in cases.items() if kinds[k]==name}, drift)
    else:
        for size in ("short","medium","long"):
            emit(label+" corpus "+size, {k:v for k,v in cases.items()
                 if k.startswith("corpus") and "-"+size+"-" in k},drift)
        for name in ("corpus","varied","decisions","mixed-rules","batch/"):
            emit(label+" "+name, {k:v for k,v in cases.items() if k.startswith(name)}, drift)
    balance(label, cases)
    fixture_logs = defaultdict(list)
    for k, pairs in cases.items():
        fixture_logs[k.rsplit("/",1)[0]].append(st.median(x[0] for x in pairs))
    logs = sorted(st.mean(group) for group in fixture_logs.values())
    trim = len(logs)//10
    print(label, "trim 10% per tail CPU", f"{math.expm1(st.mean(logs[trim:len(logs)-trim])):+.2%}")
    if external:
        for lang in sorted({k.split("/")[1].split("-")[0] for k in cases}):
            prefix = f"external/{lang}-"
            emit(label+" "+lang, {k:v for k,v in cases.items() if k.startswith(prefix)},drift)
            emit(label+" without "+lang, {k:v for k,v in cases.items() if not k.startswith(prefix)},drift)
        rates = {}
        for ref in ("logs/expected.tsv", "confirm-log/expected.tsv"):
            for row in rows(ROOT / ref):
                docs, hits = int(row["docs"]), int(row["matching_docs"])
                rates[row["case"]] = ("no hits" if hits==0 else "all hit" if hits==docs
                                      else "under half hit" if hits*2 < docs else "half or more hit")
        for rate in ("no hits", "under half hit", "half or more hit", "all hit"):
            emit(label+" "+rate, {k:v for k,v in cases.items()
                 if rates[k.split("/")[1]]==rate}, drift)
        emit(label+" excluding norm and mixed", {k:v for k,v in cases.items()
            if k.split("/")[1].split("-",2)[2] not in ("norm","mixed","mixed-small")},drift)
    else:
        emit(label+" excluding varied", {k:v for k,v in cases.items() if not k.startswith("varied")},drift)


def proofs(build="selected"):
    sig = check_callgrind(build)
    sig.update(external_proofs())
    if (ROOT/"logs/observed-selected.tsv").read_bytes() != (ROOT/"logs/expected.tsv").read_bytes():
        raise ValueError("de/es/en proof changed")
    extra = ROOT/"confirm-log"
    if (extra/"expected.tsv").read_bytes() != (extra/"observed.tsv").read_bytes():
        raise ValueError("fr/it/nl proof changed")
    records = rows(extra/"expected.tsv")
    if len(records) != 72:
        raise ValueError("incomplete independent panel")
    for row in records:
        key = "external/"+row["case"]
        if key in sig:
            raise ValueError(key)
        sig[key] = (row["docs"],row["comparison"])
    return sig


def paired(panel, sig, candidate="selected", *, pairs=2, control="aa"):
    state = {}
    def read(label):
        plan = ROOT / "plans" / f"{panel}.txt"
        return validate_run(ROOT / "runs" / f"{panel}-{label}.tsv",plan,state,sig,panel+" "+label,pairs)
    aa, ab = read(control), read(candidate)
    return ab, native.drift(aa)


def main(release=False):
    build = "fenced" if release else "selected"
    sig = proofs(build)
    if release:
        for name, original in (("fresh","logs"),("confirm","confirm-log")):
            if (ROOT/"dispatch-log"/(name+".tsv")).read_bytes() != (ROOT/original/"expected.tsv").read_bytes():
                raise ValueError(name+" proof changed")
    def measure(name, direct=False):
        if release:
            control = "aa" if name in ("singles","batch","confirm-more") else "fenced-aa"
            return paired(name,sig,build,control=control)
        return paired(name,sig,"ab" if direct else "selected")
    print("Candidate", "5036736" if release else "f2e4851")
    print("Changes relative to 0b44ee5. One vote per fixture within a panel.")
    print("panel\tcases\tcells\tCPU\twall\tlower\thigher\tother\tmedian CPU\tp90 CPU")
    panels = {}
    for name in ("singles","batch","fresh","confirm","fresh-more","confirm-more"):
        panels[name] = measure(name)
    for mode in ("singles","batch"):
        report(mode, *panels[mode])
        for group in ("fresh","confirm"):
            raw, noise = panels[group]
            merged = {k:v for k,v in raw.items() if api(k).startswith("batch_") == (mode == "batch")}
            if mode == "singles":
                more, drift = panels[group+"-more"]
                merged.update(more)
                noise = tuple(map(max, zip(noise,drift)))
            if len(merged) != 72*(7 if mode=="singles" else 5):
                raise ValueError("wrong contract count")
            report(group+" "+mode,merged,noise,external=True)
    print("Relative to the old branch tip b53a2d8")
    for name in ("confirm-direct","corpus-direct","confirm-batch-direct","corpus-batch-direct"):
        report(name, *measure(name,True),external=name.startswith("confirm"))
    print("Literal document counts by earliest match end, summed over four literal dictionaries")
    print("panel\tlength\trows\tby16\t17-64\t65-256\tlater\tmiss")
    distances = rows(ROOT/"kit/positions.tsv")
    if len({r["case"] for r in distances}) != 72:
        raise ValueError("missing distance record")
    for group in ("fresh","confirm"):
        for length in ("short","medium","long"):
            subset = [r for r in distances if r["panel"] == group and r["case"].split("-")[1]==length]
            n, m, a, b, c, d, miss = (sum(int(r[k]) for r in subset)
                for k in ("docs","hits","by16","by64","by256","later","miss"))
            if len(subset)!=12 or not 0 <= a <= b <= c or c+d != m or m+miss != n:
                raise ValueError("inconsistent distances")
            print(group,length,n,a,b-a,c-b,d,miss,sep="\t")
    allocations(build)
    if release:
        print("Synthetic single-document matrix vs b53a2d8. Reported independently.")
        panel,noise=paired("matrix-direct",sig,"fenced")
        report("matrix-direct",panel,noise)
        print("Large matrix changes, or any increase beyond both drift thresholds")
        for k,v in panel.items():
            cost=math.expm1(st.median(p[0] for p in v))
            if abs(cost)>=.25 or native.direction(v,noise)>0:
                print("  matrix CPU", k, f"{cost:+.2%}")
        print("Earlier losses remeasured on 5036736. Separate from all primary means.")
        for group in ("singles", "confirm", "fresh", "batch", "corpus-direct", "confirm-direct",
                      "corpus-batch-direct", "confirm-batch-direct"):
            key = group+"-recheck"
            cells,noise = paired(key,sig,"fenced",pairs=3,control="fenced-aa")
            emit(key,cells,noise)
            for k,v in cells.items():
                cost=math.expm1(st.median(p[0] for p in v))
                if abs(cost)>=.2 or native.direction(v,noise)>0:
                    print("  repeat CPU", k, f"{cost:+.2%}")
        dispatch(sig)
        return
    print("Rechecks against b53a2d8. Original f2e4851 runs only.")
    for name in ("confirm-direct","corpus-direct","confirm-batch-direct","corpus-batch-direct"):
        label = name+"-recheck"
        emit(label,*paired(label,sig,"ab",pairs=3))
    print("Intermediate change through 2d54bd7")
    for key in ("singles","batch"):
        emit(key+" through 2d54bd7",*paired(key,sig,"current"))
    print("Selected regression follow-ups against 0b44ee5. These receive no extra weight.")
    for group in ("singles","confirm","fresh","batch"):
        key=group+"-recheck"
        cells,noise=paired(key,sig,"ab",pairs=3)
        emit(key,cells,noise)
        for k,v in cells.items():
            cost=math.expm1(st.median(p[0] for p in v))
            if cost>=.2:
                print("  repeat CPU", k, f"{cost:+.2%}")
    print("Filtered scanner vs 2d54bd7 using generated inputs")
    for plan in ("scripts","bursts","decoys"):
        cells,noise = paired(plan,{}, "quarters")
        emit(plan, cells, noise)
        for label in sorted({k.split("/")[1].split("-",2)[2] for k in cells}):
            emit(plan+" "+label,{k:v for k,v in cells.items() if k.split("/")[1].endswith("-"+label)},noise)

    print("Alternative first-candidate handling vs f2e4851")
    for plan in ("scripts","bursts","decoys"):
        for variant in ("loop","reuse"):
            emit(plan+" "+variant,*paired(plan,{},variant+"-ab",control=variant+"-aa"))


def allocations(build):
    memory = rows(ROOT/"memory-log"/(build+".tsv"))
    hot = set((ROOT/"buffers-log/hot.txt").read_text().splitlines())
    if len(hot)!=102:
        raise ValueError("missing allocation cases")
    for label in ("baseline","candidate"):
        for phase in ("first","reuse"):
            group = [v for v in memory if v["version"]==label and v["phase"]==phase]
            if len(group)!=len(hot) or {v["cell"] for v in group} != hot:
                raise ValueError("allocation panel changed")
            print("Allocation calls", label, phase, sum(int(v["alloc_or_realloc"]) for v in group))


def dispatch(sig):
    from check import callgrind
    print("Isolating the stack buffer. Each alternative is compared with f2e4851.")
    for build in ("separate", "fenced"):
        control = "aa" if build=="separate" else "fenced-aa"
        data, noise = paired("dispatch",sig,build,control=control)
        print("A/A",build,*(f"{math.expm1(x):.2%}" for x in noise))
        emit(build,data,noise)
        for label in ("short","long","match_ids","find_all","/batch_"):
            emit(build+" "+label,{k:v for k,v in data.items() if label in k},noise)
        for is_batch in (False, True):
            sub = {k:v for k,v in data.items() if ("/batch_" in k)==is_batch}
            name = build+(" batch" if is_batch else " single")
            emit(name,sub,noise)
            emit(name+" short",{k:v for k,v in sub.items() if "short" in k},noise)
    print("Eight-byte sampling experiment vs 5036736")
    for name in ("wordchecks","scripts","bursts","decoys"):
        label = "" if name=="wordchecks" else "word8-"
        data,noise=paired(name,sig if name=="wordchecks" else {},label+"ab",control=label+"aa")
        emit(name+" candidate words",data,noise)
        if name=="wordchecks":
            for query in ("is_match","match_ids_into"):
                emit("matrix "+query,{k:v for k,v in data.items() if api(k)==query},noise)
            emit("matrix compound-dense",{k:v for k,v in data.items()
                if "/compound-dense/" in k},noise)

    def ir(path):
        return {k:v for f in sorted((ROOT/"work").glob("*-"+path+".tsv")) for k,v in callgrind(f).items()}
    checkpoint = ir("final")
    selected = ir("selected")
    for build in ("separate", "fenced"):
        current = ir(build)
        if len(current) != (546 if build=="separate" else 2266):
            raise ValueError(build)
        for k,(units,proof,_) in current.items():
            if (units,proof) != selected[k][:2] or (units,proof) != checkpoint[k][:2]:
                raise ValueError(k)
        for key, ref in (("f2e4851",selected),("b53a2d8",checkpoint)):
            groups = defaultdict(list)
            for k,(_,_,count) in current.items():
                kind = "build" if k[2]=="build" else "batch" if k[2].startswith("batch_") else "single"
                groups[kind].append(count/ref[k][2])
            for kind, ratios in sorted(groups.items()):
                print(build,"Ir vs",key,kind,len(ratios),f"{st.geometric_mean(ratios)-1:+.2%}")
        for api_name in ("match_ids","find_all","batch_match_ids","batch_find_all"):
            ex = ("corpus-dev","zh-short-literal-128",api_name)
            print(build, *ex, current[ex][0],"docs. Ir at b53a2d8, f2e4851, trial",
                  checkpoint[ex][2],selected[ex][2],current[ex][2])


if __name__ == "__main__":
    import argparse
    parser = argparse.ArgumentParser()
    parser.add_argument("--release", action="store_true", help="include the isolated lane buffer")
    main(parser.parse_args().release)
