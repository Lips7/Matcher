#!/usr/bin/env bash
set -euo pipefail

usage() {
    echo "Usage: $0 [--dry-run] <new-version>"
    echo "  e.g. $0 0.14.0"
    echo "       $0 --dry-run 0.14.0"
    echo ""
    echo "Updates version in all workspace manifests, binding deps, and CHANGELOG."
    echo ""
    echo "Options:"
    echo "  --dry-run   Show what would change without modifying any files"
    exit 1
}

DRY_RUN=false
while [[ $# -gt 0 ]]; do
    case "$1" in
        --dry-run) DRY_RUN=true; shift ;;
        -h|--help) usage ;;
        -*) echo "Unknown option: $1"; usage ;;
        *) break ;;
    esac
done

[[ $# -ne 1 ]] && usage

NEW_VERSION="$1"

if ! [[ "$NEW_VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-(alpha|beta|rc)\.[0-9]+)?$ ]]; then
    echo "Error: use X.Y.Z or X.Y.Z-{alpha,beta,rc}.N"
    exit 1
fi

PY_VERSION="$NEW_VERSION"
case "$NEW_VERSION" in
    *-alpha.*) PY_VERSION="${NEW_VERSION%-alpha.*}a${NEW_VERSION##*.}" ;;
    *-beta.*)  PY_VERSION="${NEW_VERSION%-beta.*}b${NEW_VERSION##*.}" ;;
    *-rc.*)    PY_VERSION="${NEW_VERSION%-rc.*}rc${NEW_VERSION##*.}" ;;
esac

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$REPO_ROOT"

# Detect sed flavor (macOS BSD vs GNU).
if sed --version 2>/dev/null | grep -q GNU; then
    sedi() { sed -i "$@"; }
else
    sedi() { sed -i '' "$@"; }
fi

# Read current version from workspace root.
CURRENT=$(grep '^version' Cargo.toml | head -1 | sed 's/.*"\(.*\)".*/\1/')
CURRENT_RE=$(printf '%s' "$CURRENT" | sed 's/\./\\./g')
echo "Bumping $CURRENT → $NEW_VERSION (Python: $PY_VERSION)"
echo ""

if $DRY_RUN; then
    echo "Dry run — files that would be modified:"
    echo "  Cargo.toml"
    echo "  matcher_py/pyproject.toml"
    echo "  matcher_java/pom.xml"
    echo "  matcher_java/README.md"
    echo "  CHANGELOG.md (new section: $NEW_VERSION - $(date +%Y-%m-%d))"
    echo ""
    echo "No files were changed."
    exit 0
fi

# 1. Workspace root Cargo.toml
sedi "s/^version = \"$CURRENT_RE\"/version = \"$NEW_VERSION\"/" Cargo.toml
sedi "/^matcher_rs = /s/version = \"$CURRENT_RE\"/version = \"$NEW_VERSION\"/" Cargo.toml

# 2. Python pyproject.toml
sedi "s/^version = .*/version = \"$PY_VERSION\"/" matcher_py/pyproject.toml

# 3. Java pom.xml (first <version> after <artifactId>matcher_java)
sedi "s|<version>$CURRENT_RE</version>|<version>$NEW_VERSION</version>|" matcher_java/pom.xml

# 4. Java README Maven coordinates
sedi "s|<version>$CURRENT_RE</version>|<version>$NEW_VERSION</version>|" matcher_java/README.md

# 5. CHANGELOG — insert new section header after line 1
TODAY=$(date +%Y-%m-%d)
sedi "2a\\
\\
## $NEW_VERSION - $TODAY" CHANGELOG.md

echo "Updated files:"
git diff --stat
echo ""
echo "Review with: git diff"
