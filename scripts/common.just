# The checked-in maps use Python 3.13's Unicode database.
scripts := "uv run --locked --project scripts --python 3.13"
script := scripts + " --no-dev python"

# Forge is preferred; set MATCHER_BACKEND=llvm for Cargo.
backend := env("MATCHER_BACKEND", "auto")
forge := env("FORGE", env("HOME", "") / ".forge/bin/forge")
runner := if backend == "llvm" {
    "cargo"
} else if backend == "forge" {
    forge
} else if backend == "auto" {
    if path_exists(forge) == "true" { forge } else { "cargo" }
} else {
    error("MATCHER_BACKEND must be auto, forge, or llvm")
}
target_dir := absolute_path(if runner == "cargo" {
    env("CARGO_TARGET_DIR", justfile_directory() / "target")
} else {
    env("FORGE_TARGET_DIR", justfile_directory() / "target/forge")
})
native_dir := target_dir / 'release'
compile := 'env CARGO_TARGET_DIR=' + quote(target_dir) + ' ' + quote(runner)

[group('build')]
build-java:
    {{compile}} build --locked --release -p matcher_java
    mkdir -p target
    printf '%s\n' --enable-native-access=ALL-UNNAMED {{quote('"-Djava.library.path=' + replace(native_dir, "\\", "/") + '"')}} > target/matcher-java.args

_java goal: build-java
    cd matcher_java && ./mvnw -Dmatcher.native.dir={{quote(native_dir)}} {{goal}}

[group('tests')]
test-scripts:
    {{script}} scripts/release/bump_version.py --check
    {{script}} -m unittest discover -s scripts/release
    {{script}} -m unittest discover -s scripts/perf
