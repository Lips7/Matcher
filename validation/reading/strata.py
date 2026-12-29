from summary import report
panels='books-fr books-de books-es'
for v in ('views11','stream11','combined11'):
    print(v)
    report('all',panels,v)
    for p in panels.split():
        report(p,p,v)
        report('without '+p,' '.join(n for n in panels.split() if n!=p),v)
    for s in ['-short-','-medium-','-long-','-r24/','-r128/','-r512/']:
        report(s,panels,v,select=lambda k:s in k)
    for api in ('find','find_all','is_match','match_ids'):
        report(api,panels,v,select=lambda k:k.rsplit('/',1)[1].removeprefix('batch_').removesuffix('_into')==api)
