#!/usr/bin/env bash
# Checks that all committed, uncommitted, and untracked changes relative to
# upstream/main stay strictly inside the upstream-safe boundary defined in
# implementation_plan.md.
#
# Usage:
#   ./scripts/check-upstream-boundary.sh
#   ./scripts/check-upstream-boundary.sh --base <git-ref>
#   ./scripts/check-upstream-boundary.sh --check-paths <path1> [path2 ...]

set -euo pipefail

BASE_REF="upstream/main"
CHECK_PATHS=()

while [[ $# -gt 0 ]]; do
    case "$1" in
        --base)
            if [[ $# -lt 2 ]]; then
                echo "ERROR: --base requires a git ref argument." >&2
                exit 2
            fi
            BASE_REF="$2"
            shift 2
            ;;
        --check-paths)
            shift
            while [[ $# -gt 0 ]]; do
                CHECK_PATHS+=("$1")
                shift
            done
            ;;
        -h|--help)
            echo "Usage: $0 [--base <git-ref>] [--check-paths <path>...]"
            exit 0
            ;;
        *)
            echo "ERROR: Unknown argument: $1" >&2
            exit 2
            ;;
    esac
done

is_allowed_path() {
    local path="$1"
    case "$path" in
        # Dedicated Fluent UI crate (all new UI, theme, icons, keymap, config, tests)
        crates/ibis-office-fluent/*)
            return 0
            ;;
        # Root workspace files
        Cargo.toml|Cargo.lock)
            return 0
            ;;
        # Boundary guard script, upstream sync guide, and Fluent Windows workflow
        scripts/check-upstream-boundary.sh|docs/UPSTREAM_SYNC.md|.github/workflows/fluent-windows.yml)
            return 0
            ;;
        # Exactly 5 allowed hook source files + 2 Cargo.toml files
        crates/ibis-office-shell/Cargo.toml|\
        crates/ibis-office-shell/src/editor.rs|\
        crates/ibis-office-shell/src/palette.rs|\
        crates/ibis-office-shell/src/icons.rs|\
        crates/ibis-office-shell/src/update.rs|\
        crates/ibis-office-app/Cargo.toml|\
        crates/ibis-office-app/src/lib.rs|\
        crates/ibis-office-app/tests/crate_layering.rs)
            return 0
            ;;
        *)
            return 1
            ;;
    esac
}

CHANGED_FILES=()

if [[ ${#CHECK_PATHS[@]} -gt 0 ]]; then
    CHANGED_FILES=("${CHECK_PATHS[@]}")
else
    REPO_ROOT="$(git rev-parse --show-toplevel)"
    cd "$REPO_ROOT"

    if ! git rev-parse --verify --quiet "$BASE_REF" >/dev/null; then
        echo "ERROR: Base ref '$BASE_REF' not found." >&2
        echo "Run: git remote add upstream https://github.com/ibisjp/ibis-office.git && git fetch upstream" >&2
        exit 2
    fi

    # Combine:
    # 1. All committed + staged + unstaged tracked diffs against BASE_REF
    # 2. All untracked non-ignored files in the working tree
    mapfile -t CHANGED_FILES < <(
        {
            git diff --name-only "$BASE_REF"
            git ls-files --others --exclude-standard
        } | sed '/^$/d' | sort -u
    )
fi

VIOLATIONS=()
for file in "${CHANGED_FILES[@]}"; do
    if ! is_allowed_path "$file"; then
        VIOLATIONS+=("$file")
    fi
done

if [[ ${#VIOLATIONS[@]} -gt 0 ]]; then
    echo "ERROR: Upstream boundary violation detected!" >&2
    echo "The following modified/untracked files are outside the allowed upstream-safe boundary:" >&2
    for v in "${VIOLATIONS[@]}"; do
        echo "  - $v" >&2
    done
    echo "" >&2
    echo "Allowed paths:" >&2
    echo "  - crates/ibis-office-fluent/**" >&2
    echo "  - Cargo.toml, Cargo.lock" >&2
    echo "  - scripts/check-upstream-boundary.sh" >&2
    echo "  - docs/UPSTREAM_SYNC.md" >&2
    echo "  - .github/workflows/fluent-windows.yml" >&2
    echo "  - crates/ibis-office-shell/Cargo.toml" >&2
    echo "  - crates/ibis-office-shell/src/{editor,palette,icons,update}.rs" >&2
    echo "  - crates/ibis-office-app/Cargo.toml" >&2
    echo "  - crates/ibis-office-app/src/lib.rs" >&2
    echo "  - crates/ibis-office-app/tests/crate_layering.rs" >&2
    exit 1
fi

echo "OK: Upstream boundary check passed (${#CHANGED_FILES[@]} changed/untracked file(s) verified)."
