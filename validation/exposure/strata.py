from summary import report
west='fresh-eval hold-eval confirm-eval'
for variant in ('stream11','views11'):
    print(variant)
    for label,panels in [('western',west),('west batch',west.replace('eval','batch')),('rules','rules-batch'),('shift','shift-short shift-medium shift-batch'),('context','context-first context-all')]:
        report(label,panels,variant)
        for width in ('short','medium','long'):
            report(label+' '+width,panels,variant,select=lambda k:f'-{width}-' in k)
