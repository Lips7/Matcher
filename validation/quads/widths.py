from summary import report,root
v='quad9'
panels="fresh-batch confirm-batch hold-batch"
for family in ['all','small','ordinary']:
    print(v,family)
    for width in ['short','medium','long']:
        def include(k):
            return f'-{width}-' in k and (family=='all' or ('-small/' in k)==(family=='small'))
        report(width,panels,v,select=include)
