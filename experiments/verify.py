"""Apply the candidate patches to private Git indices. Leave the checkout unchanged."""
from pathlib import Path
from tempfile import TemporaryDirectory
from subprocess import check_output
import hashlib, os,sys,csv
here=Path(__file__).resolve().parent
def verify(record):
    with TemporaryDirectory() as tmp:
        env=dict(os.environ,GIT_INDEX_FILE=str(Path(tmp)/'index'))
        def git(*args):
            return check_output(['git', *args],env=env).decode().strip()
        name,base=record[:2]
        p=here/(name+'.patch')
        assert 'test result: ok' in (here/(name+'.log')).read_text()
        git('read-tree',base)
        git('apply','--cached','--check',str(p))
        git('apply','--cached',str(p))
        tree=git('write-tree')
        assert all(k.startswith(('matcher_rs/src/','matcher_rs/tests/','matcher_rs/build.rs')) for k in git('diff','--cached','--name-only',base).splitlines())
        return [name,base,tree,hashlib.sha256(p.read_bytes()).hexdigest()]
if __name__=='__main__':
    assert __debug__
    for line in (here/'candidates.tsv').read_text().splitlines():
        row=line.split('\t')
        assert verify(row)==row,line
        print(row[0],row[2])
