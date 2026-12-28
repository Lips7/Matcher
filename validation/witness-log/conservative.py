from pathlib import Path
from subprocess import run
p=Path(__file__).parent
f='matcher_rs/src/query/literals/plain.rs'
g='matcher_rs/src/search/window.rs'
def cat(args):
    return run(args,capture_output=True,check=True,text=True).stdout
orig=cat(['git','show','HEAD:'+f])
direct=Path(f).read_text()
w=Path(g).read_text()
def edit_apply():
    Path(f).write_text(direct.replace('        let text = if let Some(w) = self.windows(text, WindowGoal::Any)',orig[orig.index('        if !PROBED'):orig.index('        let text = match self.window_first')]+'        let text = if let Some(w) = self.windows(text, WindowGoal::Any)'))
    Path(g).write_text(w[:w.index('            // Settle a probable immediate match')]+w[w.index('            let mut until = 0;\n            let scan'):])
    (p/'conservative.patch').write_text(cat(['git','diff','--','matcher_rs/src','matcher_rs/tests']))
try:edit_apply()
finally:
    Path(f).write_text(direct)
    Path(g).write_text(w)
