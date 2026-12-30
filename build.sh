#!/usr/bin/env bash
set -euo pipefail

# env for nix
if command -v nix >/dev/null 2>&1 && [ -z "${IN_NIX_SHELL:-}" ] && [ -f flake.nix ]; then
    exec nix develop --command "$0" "$@"
fi

cd "$(dirname "$0")"

# check tools
need() {
    command -v "$1" >/dev/null 2>&1 || {
        echo "error: '$1' not found." >&2
        echo "       $2" >&2
        exit 1
    }
}

need cargo    "Install Rust: https://rustup.rs (then: rustup target add x86_64-unknown-none)"
need xorriso  "Ubuntu/Debian: sudo apt install xorriso | Arch: sudo pacman -S libisoburn | Fedora: sudo dnf install xorriso"
need limine   "Ubuntu/Debian: usually not in repos — build from source or use a Nix shell | Arch: sudo pacman -S limine | Fedora: sudo dnf install limine"

# check requested data
for f in Cargo.toml linker.ld .cargo/config.toml limine.conf; do
    if [ ! -f "$f" ]; then
        echo "error: missing required file: $f" >&2
        exit 1
    fi
done

# find limine data
find_limine_share() {
    for d in \
        "$(dirname "$(dirname "$(command -v limine)")")/share/limine" \
        /usr/share/limine \
        /usr/local/share/limine; do
        if [ -d "$d" ] && [ -f "$d/limine-bios-cd.bin" ]; then
            echo "$d"
            return 0
        fi
    done
    return 1
}

LIMINE_SHARE="$(find_limine_share)" || {
    echo "error: cannot find limine share dir (looked in /usr/share/limine, /usr/local/share/limine, and next to the limine binary)." >&2
    echo "       It must contain limine-bios.sys and limine-bios-cd.bin." >&2
    echo "       On Arch: the 'limine' package provides them in /usr/share/limine." >&2
    echo "       From source: see https://github.com/limine-bootloader/limine (make install)." >&2
    exit 1
}

# create a temp iso
ISO_ROOT="$(mktemp -d)"
cleanup() {
    rm -rf "$ISO_ROOT"
}
trap cleanup EXIT

mkdir -p "$ISO_ROOT/boot" "$ISO_ROOT/EFI/BOOT"
cp limine.conf "$ISO_ROOT/"

for f in limine-bios.sys limine-bios-cd.bin; do
    if [ ! -f "$LIMINE_SHARE/$f" ]; then
        echo "error: missing $f in $LIMINE_SHARE" >&2
        exit 1
    fi
    cp "$LIMINE_SHARE/$f" "$ISO_ROOT/boot/"
done

if [ -f "$LIMINE_SHARE/BOOTX64.EFI" ]; then
    cp "$LIMINE_SHARE/BOOTX64.EFI" "$ISO_ROOT/EFI/BOOT/"
else
    echo "warning: BOOTX64.EFI not found in $LIMINE_SHARE — UEFI boot will not work (BIOS is fine)" >&2
fi

# build kernel
cargo build --release

ELF="target/x86_64-unknown-none/release/drex-kernel"
if [ ! -f "$ELF" ]; then
    echo "error: kernel ELF not found at $ELF after cargo build" >&2
    exit 1
fi
cp "$ELF" "$ISO_ROOT/boot/drex-kernel.elf"

# iso
rm -f drex.iso

xorriso -as mkisofs \
    -b boot/limine-bios-cd.bin \
    -no-emul-boot -boot-load-size 4 -boot-info-table \
    --protective-msdos-label \
    "$ISO_ROOT" -o drex.iso

# bios
limine bios-install drex.iso

echo "built: $(pwd)/drex.iso"
