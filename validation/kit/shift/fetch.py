#!/usr/bin/env python3
"""Optionally fetch the held-out UD 2.16 pairs used by shift/generate.py."""
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
from pathlib import Path
import argparse
from urllib.request import urlopen

PROJECTS = {
    "ar_padt": "Arabic-PADT", "de_gsd": "German-GSD", "el_gdt": "Greek-GDT",
    "en_ewt": "English-EWT", "es_ancora": "Spanish-AnCora", "fr_gsd": "French-GSD",
    "he_htb": "Hebrew-HTB", "hi_hdtb": "Hindi-HDTB", "it_isdt": "Italian-ISDT",
    "ja_gsd": "Japanese-GSD", "ko_gsd": "Korean-GSD", "nl_alpino": "Dutch-Alpino",
    "pt_bosque": "Portuguese-Bosque", "ro_rrt": "Romanian-RRT", "ru_gsd": "Russian-GSD",
    "sv_talbanken": "Swedish-Talbanken", "zh_gsdsimp": "Chinese-GSDSimp",
}


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True, help="directory for the 34 local input files")
    args = parser.parse_args()
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    checks = {}
    for row in (Path(__file__).with_name("inputs.sha256")).read_text().splitlines():
        digest, name = row.split(maxsplit=1)
        checks[name] = digest

    def get(name: str) -> str:
        path = out / name
        expected = checks[name]
        if not path.is_file():
            language = name.removesuffix(".conllu").rsplit("-ud-", 1)[0]
            project = PROJECTS[language]
            url = f"https://raw.githubusercontent.com/UniversalDependencies/UD_{project}/r2.16/{name}"
            with urlopen(url, timeout=40) as response:
                path.write_bytes(response.read())
        actual = sha256(path.read_bytes()).hexdigest()
        if actual != expected:
            raise ValueError(f"UD 2.16 hash mismatch: {name}")
        return f"{actual}  {name}"

    with ThreadPoolExecutor(max_workers=4) as pool:
        for line in pool.map(get, sorted(checks)):
            print(line, flush=True)


if __name__ == "__main__":
    main()
