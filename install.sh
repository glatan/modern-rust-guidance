#!/usr/bin/env bash
# Install the modern-rust-guidance skill into agent skill directories.
# Same-filesystem targets get symlinks (live updates); the Windows Devin
# directory gets a copy (junctions can't target WSL paths).
set -euo pipefail

SKILL=modern-rust-guidance
SRC="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/skills/${SKILL}"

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
link "$HOME/.agents/skills"

# Devin CLI global skills (WSL/Linux side).
link "$HOME/.config/devin/skills"

# Claude Code global skills, if that directory convention is in use.
[ -d "$HOME/.claude" ] && link "$HOME/.claude/skills"

# Devin Desktop on Windows (separate filesystem): copy, not link.
# Glob on `devin` itself — `skills/` may not exist yet on fresh installs.
for base in /mnt/c/Users/*/AppData/Roaming/devin; do
    [ -d "$base" ] && copy "$base/skills"
done

echo "done. re-run after corpus updates to refresh copied locations."
