# Update all package versions and the changelog. Pass --dry-run to preview.
[group('release')]
[positional-arguments]
bump-version +args:
    {{script}} scripts/release/bump_version.py "$@"

# Validate the checked-out release commit before fuzzing and packaging.
[group('release')]
check-release tag: (_release-tag tag) fuzz-smoke
    cargo package --locked -p matcher_rs

_release-tag tag:
    {{script}} scripts/release/bump_version.py --check {{quote(tag)}}
    @test "$(git tag --points-at HEAD --list {{quote(tag)}})" = {{quote(tag)}} || { echo "Expected tag" {{quote(tag)}} "at HEAD" >&2; exit 1; }

[group('release')]
package-java: (_java "package")

[group('release')]
smoke-wheel directory='matcher_py/dist' python='python3':
    {{quote(python)}} -I scripts/release/smoke_wheel.py {{quote(directory)}}

[group('release')]
smoke-musllinux version:
    docker run --rm -v "$PWD:/src:ro" -w /src python:{{quote(version)}}-alpine python -I scripts/release/smoke_wheel.py matcher_py/dist
