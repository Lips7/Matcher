#!/usr/bin/env bash
. "$(dirname "$0")/common.sh"
export CARGO_TARGET_DIR="$s/architecture/bind-target"
export UV_OFFLINE=1 PYTHONDONTWRITEBYTECODE=1
cd matcher_py
uv sync --locked --no-install-project --inexact --python 3.12
uv run --no-sync maturin develop --release --locked
uv run --no-sync python -I -c 'import matcher_py as m,sys; print(sys.version,m.__file__); assert "/horizon/binding-check/" in m.__file__'
uv run --no-sync python -I -m pytest
sha256sum "$CARGO_TARGET_DIR/release/libmatcher_py.so"
