"""Optional local path overrides for the audit scripts."""

from pathlib import Path
import os

base = Path(__file__).resolve().parent
scratch = Path(os.environ.get("MATCHER_SCRATCH", "/workspace/scratch"))
archive = Path(
    os.environ.get("MATCHER_HORIZON_ARCHIVE", scratch / "horizon/archive/validation")
)
nearby = [base / "tree", *base.parents, Path.cwd(), Path("/workspace/Matcher")]
checkout = Path(
    os.environ.get(
        "MATCHER_REPO",
        next(
            (p for p in nearby if (p / "scripts/perf/native_report.py").exists()),
            Path("/workspace/Matcher"),
        ),
    )
)
