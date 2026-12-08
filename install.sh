#!/usr/bin/env bash
# Install the modern-rust-guidance skill into agent skill directories.
# Same-filesystem targets get symlinks (live updates); the Windows Devin
# directory gets a copy (junctions can't target WSL paths).
set -euo pipefail

SKILL=modern-rust-guidance
SRC="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/skills/${SKILL}"

usage() {
    cat <<'USAGE'
usage: ./install.sh [--target TARGET]...

Targets (repeatable): agents, devin, claude, windows, all.
Without --target: install to agents always; install to devin/claude/windows
only when their parent directories already exist.
USAGE
}

targets=()
while [ "$#" -gt 0 ]; do
    case "$1" in
        --target)
            [ "$#" -ge 2 ] || { echo "--target needs a value" >&2; exit 2; }
            case "$2" in
                agents|devin|claude|windows|all) targets+=("$2") ;;
                *) echo "unknown target: $2" >&2; exit 2 ;;
            esac
            shift 2
            ;;
        -h|--help)
            usage; exit 0
            ;;
        *)
            echo "unknown argument: $1" >&2; usage >&2; exit 2
            ;;
    esac
done

has_target() {
    local wanted="$1" t
    for t in "${targets[@]}"; do
        [ "$t" = "$wanted" ] && return 0
        [ "$t" = all ] && return 0
    done
    return 1
}

explicit=false
if [ "${#targets[@]}" -gt 0 ]; then
    explicit=true
else
    targets=(agents)
fi

[ -d "$SRC" ] || { echo "missing $SRC" >&2; exit 1; }

link() {
    mkdir -p "$1"
    local dest="$1/${SKILL}"
    # ln -sfn aborts if dest exists as a real directory (old copy) — clear it.
    if [ -e "$dest" ] && [ ! -L "$dest" ]; then
        echo "replacing directory $dest with a symlink"
        rm -rf "${dest:?}"
    fi
    ln -sfn "$SRC" "$dest"
    echo "linked  $dest -> $SRC"
}

copy() {
    mkdir -p "$1"
    rm -rf "${1:?}/${SKILL}"
    cp -r "$SRC" "$1/${SKILL}"
    echo "copied  $1/${SKILL}"
}

# Cross-agent standard (Devin, and other agents reading .agents).
if [ "$explicit" = false ] || has_target agents; then
    link "$HOME/.agents/skills"
fi

# Devin CLI global skills (WSL/Linux side). In auto mode do not create the
# config tree on machines where Devin is not installed.
if has_target devin || { [ "$explicit" = false ] && [ -d "$HOME/.config/devin" ]; }; then
    link "$HOME/.config/devin/skills"
fi

# Claude Code global skills, if that directory convention is in use.
if has_target claude || { [ "$explicit" = false ] && [ -d "$HOME/.claude" ]; }; then
    link "$HOME/.claude/skills"
fi

# Devin Desktop on Windows (separate filesystem): copy, not link.
# Glob on `devin` itself — `skills/` may not exist yet on fresh installs.
copy_windows=false
if has_target windows || [ "$explicit" = false ]; then
    copy_windows=true
fi
if [ "$copy_windows" = true ]; then
    for base in /mnt/c/Users/*/AppData/Roaming/devin; do
        [ -d "$base" ] && copy "$base/skills"
    done
fi

echo "done. re-run after corpus updates to refresh copied locations."
