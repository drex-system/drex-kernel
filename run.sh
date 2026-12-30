#!/usr/bin/env bash
set -euo pipefail

# env for nix
if command -v nix >/dev/null 2>&1 && [ -z "${IN_NIX_SHELL:-}" ] && [ -f flake.nix ]; then
    exec nix develop --command "$0" "$@"
fi

cd "$(dirname "$0")"

# build if iso not found
if [ ! -f drex.iso ]; then
    echo "building drex iso" >&2
    if [ ! -x ./build.sh ]; then
        echo "error: ./build.sh not found or not executable." >&2
        echo "       Run: chmod +x build.sh" >&2
        exit 1
    fi
    ./build.sh
fi

# Check QEMU (if we are outside nix and it is not installed).
command -v qemu-system-x86_64 >/dev/null 2>&1 || {
    echo "error: 'qemu-system-x86_64' not found." >&2
    echo "       Ubuntu/Debian: sudo apt install qemu-system-x86" >&2
    echo "       Arch:          sudo pacman -S qemu-full" >&2
    echo "       Fedora:        sudo dnf install qemu-system-x86" >&2
    exit 1
}

exec qemu-system-x86_64 \
    -cdrom drex.iso \
    -serial stdio \
    -m 256M \
    "$@"
