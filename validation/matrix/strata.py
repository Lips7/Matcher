from summary import report
groups={
 'ordinary':'rules-eval rules-batch language-s language-b',
 'mixed case':'novel-s novel-b novel-hold-s novel-hold-b',
 'natural':'natural-other natural-other-batch natural-cjk natural-cjk-batch',
 'software':'held-git held-gtk held-pyo held-vim held-jni',
 'words':'unseen unseen-batch',
 'prose frequent':'books-fr books-de books-es',
 'prose rare':'vocab-fr vocab-de vocab-es',
}
for variant in ['suffix24','nominee24','warm24']:
    print(variant)
    for label,group in groups.items():
        report(label,group,variant)
        for name in ['is_match','find','match_ids','find_all']:
            report(label+' '+name,group,variant,select=lambda k:k.rsplit('/',1)[1].removeprefix('batch_').removesuffix('_into')==name)
        for width in ['short','medium','long']:
            report(label+' '+width,group,variant,select=lambda k:f'-{width}-' in k)
            if variant=='suffix24':
                report(label+' '+width+' witness',group,variant,select=lambda k:f'-{width}-' in k and k.endswith('is_match'))
