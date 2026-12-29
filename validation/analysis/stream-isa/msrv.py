"""Verify that all new intrinsics were available under matcher_rs' MSRV."""
from html import unescape
import re
from pathlib import Path
from urllib.request import urlopen
root=Path(__file__).resolve().parent
manifest=(root/'trial/matcher_rs/Cargo.toml').read_text()
version=re.search('rust-version = "([0-9.]+)"',manifest).group(1)+'.0'
s=(root/'stream-isa-source.patch').read_text()
for target,pattern in [('aarch64',r'\b(v(?!128)\w+)(?:\(|::)'),('wasm32',r'\b([iu]\d+x\d+_\w+|v128_load)\(')]:
    for name in sorted(set(re.findall(pattern,s))):
        url=f'https://doc.rust-lang.org/{version}/core/arch/{target}/fn.{name}.html'
        html=urlopen(url,timeout=12).read().decode()
        decl=re.search(r'<pre class="rust item-decl">(.*?)</pre>',html,re.S).group(1)
        signature=unescape(re.sub(r'<[^>]+>','',decl))
        since=re.search('Stable since Rust version ([0-9.]+)',html)
        print(url,since.group(1) if since else 'check manually', ' '.join(signature.split()),flush=True)
        assert 'nightly-only experimental API' not in html
