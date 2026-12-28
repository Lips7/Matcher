from pathlib import Path
root=Path(__file__).resolve().parent
def mk(name,fixtures,apis):
 cells=[f'{case}/{api}' for case in fixtures for api in apis.split()]
 with (root/f'{name}.txt').open('w') as out: print(*cells,sep='\n',file=out)
quick=[f'varied/{lang}-{fam}-32'for lang in ('ascii','mixed','han','cyrillic')for fam in ('compound','fold')]
corpus=[f'corpus-dev/{c}'for c in ['bank-normalize','en-long-normalize','en-long-normalize-1024','zh-short-normalize','zh-short-mixed']]
matrix=[f'matrix/{c}'for c in ['normalize-unicode-expanded-late','romanize-late','romanize-miss','delete-late-raw','normalize-group-expanded-early-900']]
mk('quick',quick+corpus+matrix,'is_match find match_ids_into find_all_into')
mk('core',quick+corpus,'is_match match_ids_into')
mk('batch',['batch/transform-32','batch/normalize-mixed-32']+quick+corpus,'batch_is_match batch_find batch_match_ids batch_find_all')
