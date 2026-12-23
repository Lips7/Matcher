# Update all package versions and the changelog. Pass --dry-run to preview.
[group('release')]
[positional-arguments]
bump-version +args:
    {{script}} scripts/release/bump_version.py "$@"

[group('release')]
check-release tag: fuzz-smoke
    {{script}} scripts/release/bump_version.py --check {{quote(tag)}}
    cargo package --locked -p matcher_rs

[group('release')]
package-java: (_java "package")

[group('release')]
smoke-wheel directory='matcher_py/dist' python='python3':
    {{quote(python)}} -I scripts/release/smoke_wheel.py {{quote(directory)}}

[group('release')]
smoke-musllinux version:
    docker run --rm -v "$PWD:/src:ro" -w /src python:{{quote(version)}}-alpine python -I scripts/release/smoke_wheel.py matcher_py/dist
