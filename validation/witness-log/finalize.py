from pathlib import Path
p=Path(__file__).resolve().parent
src=(p/'analyze.py').read_text()
src=src.replace("('7random','7wide','7')","('clean7random','clean7wide','7')").replace("run=='7random'","run=='clean7random'").replace("run=='7wide'","run=='clean7wide'")
exec(src)
