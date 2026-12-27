#!/usr/bin/env python3
import fcntl
import os
import sys
from pathlib import Path

PREFIX = b'<svg class="mac-tahoe-paint-'
COLORS = ["blue", "purple", "pink", "red", "orange", "yellow", "green", "gray"]
MODES = ["light", "dark"]


def data_dir():
    base = os.environ.get("LICKINTOSH_DATA") or str(Path.home() / ".local/share/lickintosh")
    return Path(base) / "tinted"


def current(root, mode):
    found = sorted(root.glob(mode + "-*"))
    return found[0] if found else None


def select(color, mode):
    root = data_dir()
    if color not in COLORS or mode not in MODES or not root.is_dir():
        sys.exit(1)
    lock = os.open(root, os.O_RDONLY)
    fcntl.flock(lock, fcntl.LOCK_EX)
    directory = current(root, mode)
    if directory is None:
        sys.exit(1)
    target = root / (mode + "-" + color)
    if directory != target:
        paint = bytes([ord("a") + COLORS.index(color)])
        for path in directory.iterdir():
            if path.is_symlink():
                continue
            with path.open("r+b") as stream:
                if stream.read(len(PREFIX)) == PREFIX:
                    stream.write(paint)
        directory.rename(target)
    print(target)
    for path in target.glob("*.svg"):
        print(path.stem)


if __name__ == "__main__":
    if len(sys.argv) == 4 and sys.argv[1] == "select":
        select(sys.argv[2], sys.argv[3])
    else:
        sys.exit("usage: tinted-icons.py select <color> <light|dark>")
