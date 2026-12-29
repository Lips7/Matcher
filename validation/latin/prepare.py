"""Prepare the three Latin-script panels, retaining texts only in the user's output."""
import argparse
from hashlib import sha256
from pathlib import Path
from subprocess import run
import shutil
import sys

root = Path(__file__).resolve().parent
kit = root/'kit'

def verify(folder, name):
    for line in (root/name).read_text().splitlines():
        digest, path = line.split()
        assert sha256((folder/path).read_bytes()).hexdigest() == digest, path

def prepare(output, inputs):
    output.mkdir(parents=True,exist_ok=True)
    for script, dest in (('core','flow'), ('confirm','flow/confirm-log/work'), ('hold','horizon/hold')):
        out = output/dest
        if inputs is not None:
            (out/'inputs').mkdir(parents=True,exist_ok=True)
            for source in inputs.glob('*.conllu'):
                shutil.copyfile(source, out/'inputs'/source.name)
        run([sys.executable, kit/f'{script}.py', out],check=True)
    verify(output,'bench.sha256')
    generator = output/'horizon/scope-log/ordinary.py'
    generator.parent.mkdir(exist_ok=True,parents=True)
    shutil.copyfile(kit/'ordinary.py', generator)
    run([sys.executable,generator],check=True)
    ordinary=generator.parent/'ordinary/external'
    verify(ordinary,'ordinary.sha256')
    solo=output/'solo/external'
    solo.mkdir(exist_ok=True,parents=True)
    for item in ordinary.iterdir():
        if item.name=='index.tsv':
            (solo/item.name).write_bytes(item.read_bytes().replace(b'\tmixed\t', b'\texpression\t'))
        else:
            shutil.copyfile(item,solo/item.name)
    verify(solo,'solo.sha256')
    run([sys.executable,kit/'veto.py',output/'horizon/hold/data',output],check=True)
    verify(output/'veto/external','veto.sha256')
    for f in (output/'plans').glob('veto-*.txt'):
        assert f.read_bytes() == (root/'plans'/f.name).read_bytes(), f
    print('Verified original expression panels, matched raw+mixed and veto fixtures.')

if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output',type=Path)
    parser.add_argument('--inputs',type=Path,help='optional local copy of the 18 pinned UD v2.16 files')
    args=parser.parse_args()
    prepare(args.output.resolve(),args.inputs)
