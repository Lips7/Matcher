"""Selected isolated candidate effects. Refer to labels for the exact builds."""
from check import report,root
def compare(title,entries,detail=False):
    report(title,entries,detail)
def twin(label,panel,candidate,control,detail=False):
    compare(label,[(g+'-'+panel,candidate,control) for g in ['fresh','confirm']],detail)
compare('N1 fold', [('fresh-fold','2n1','2aa'),('confirm-fold','n1','aa')],True)
twin('One last fact','notify','one','aa')
twin('Multiple last facts','notify','many','many-aa')
twin('Direct slots after N1','notify','fmany','fold-aa')
twin('Static mirror','notify','mirror','mirror-aa')
twin('Sparse vector','notify','slots','mirror-aa')
twin('Bounded table after E2','notify','settled','settled-aa',True)
compare('Rule shapes after E2',[('rules-proof','settled','settled-aa')],True)
compare('Integrated to 570479f',[('rules-ordinary','settled','aa')],True)
twin('Literal per-row','reeval','byrow','2aa')
for v in ['map','keys','sparse']:
    twin(v,'map',v,'map-aa',True)
    compare(v+' existing',[('norms-fold',v,'map-aa')])
    if v!='map':compare(v+' scripts',[('lang-mapping',v,'aa')],True)
compare('Positive anchors, control',[('anchor-natural','early','aa')],True)
for v in ['early','front']:
    compare('Anchor with veto '+v,[('anchor-general',v,'aa' if v=='early' else v+'-aa')],True)
    compare('Anchor existing '+v,[('anchor-builtin',v,'aa')])
    twin('Original logic '+v,'anchor',v,'aa')
twin('Sparse after 103ed1b','map','stagesparse','stage-aa',True)
for p in ['norms-fold','lang-mapping']:
    compare(p+' stage',[(p,'stagesparse','stage-aa')],True)
compare('Large batch vs rows',[(p+'-wider','trial','aa') for p in ('fresh','confirm')],True)
compare('Less frequent anchors',[('anchor-extra','front','aa')],True)
for panel in ['anchor-general','anchor-extra','anchor-builtin','fresh-anchor','confirm-anchor']:
    for arm in ('asix','tiled'):
        compare(panel+' '+arm,[(panel,arm,'aa' if arm=='asix' and panel=='anchor-extra' else arm+'-aa')], panel in ['anchor-general','anchor-extra'])
twin('Tiled general control','notify','tiled','tiled-aa')
for width in ['avx2','ssse3']:
    twin('Width '+width,'width',width,width+'-aa',True)
    compare('Additional scripts '+width,[('scripts-width',width,width+'-aa')])
for p in ['anchor-general','anchor-extra','anchor-builtin','fresh-anchor','confirm-anchor']:
    compare(p+' scoped',[(p,'scoped','scoped-aa')],p in ['anchor-general','anchor-extra'])
twin('Scoped controls','notify','scoped','scoped-aa')
twin('Broader remeasurement','spread','core','aa',True)
for p in ['anchor-general','anchor-extra','anchor-builtin','anchor-diverse']:
    compare(p+' delivery',[(p,'delivery','delivery-aa')],True)
twin('Delivery controls','notify','delivery','delivery-aa',True)
twin('Final remeasurement','spread','end','end-aa',True)
for arm in ['folded','stage','delivery']:
    for p in ['hold','fresh','confirm']:
        compare(p+' long '+arm,[(p+'-normalize-check',arm,'aa')],True)
for p in ['arch-order','arch-core','hold-order','unseen-first']:
    for arm in ['order','exclude']:
        compare(p+' '+arm,[(p,arm,'aa' if p=='unseen-first' else arm+'-aa')],True)
for p in ['hold','fresh','confirm']:
    compare(p+' offset reuse',[(p+'-reusekey','trial','aa')],True)
compare('Extra languages key reuse',[('unseen','reusekey','aa')],True)
compare('Extra languages before',[('unseen','delivery','start-aa')],True)
