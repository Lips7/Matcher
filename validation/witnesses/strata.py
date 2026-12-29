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
for variant in ['cert14','direct14']:
    print(variant)
    for label,group in groups.items():
        report(label,group,variant)
        for width in ['short','medium','long']:
            report(label+' '+width,group,variant,select=lambda k:f'-{width}-' in k)
