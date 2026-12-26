#!/usr/bin/env python3
import fcntl
import hashlib
import io
import lzma
import os
import shutil
import stat
import sys
import zipfile
from pathlib import Path

PREFIX = b'<svg class="mac-tahoe-paint-'
COLORS = ["blue", "purple", "pink", "red", "orange", "yellow", "green", "gray"]
MODES = ["light", "dark"]
SERVER = "lestercorderomurillo/macos-tahoe-liquid-kde"


def data_dir():
    base = os.environ.get("LICKINTOSH_DATA") or str(Path.home() / ".local/share/lickintosh")
    return Path(base) / "tinted"


def current(root, mode):
    found = sorted(root.glob(mode + "-*"))
    return found[0] if found else None


def install(repo):
    source = Path(repo) / "src/offline/icons/prebuilt"
    manifest = (source / "MacTahoeLiquidKde-Icons.zip.sha256").read_text().split()
    checks = dict(zip(manifest[1::2], manifest[0::2]))
    root = data_dir()
    staging = root.with_name("tinted.new")
    shutil.rmtree(staging, ignore_errors=True)
    links = []
    for mode in MODES:
        (staging / (mode + "-blue")).mkdir(parents=True)
    for name, digest in sorted(checks.items()):
        raw = (source / os.path.basename(name)).read_bytes()
        if hashlib.sha256(raw).hexdigest() != digest:
            sys.exit("checksum mismatch: " + name)
        with zipfile.ZipFile(io.BytesIO(lzma.decompress(raw))) as bundle:
            for item in bundle.infolist():
                parts = item.filename.split("/")
                if len(parts) != 4 or parts[1:3] != ["apps", "256"] or not parts[3].endswith(".svg"):
                    continue
                for mode in MODES:
                    if parts[0] != "MacTahoeLiquidKde-Icons-Glass-" + mode.title():
                        continue
                    path = staging / (mode + "-blue") / parts[3]
                    if stat.S_ISLNK(item.external_attr >> 16):
                        target = bundle.read(item).decode()
                        if "/" not in target and target not in ("", ".", ".."):
                            links.append((path, target))
                    else:
                        path.write_bytes(bundle.read(item))
    for path, target in links:
        path.symlink_to(target)
    for name in ("LICENSE", "NOTICE", "LICENSING.md", "THIRD_PARTY_NOTICES.md"):
        if (Path(repo) / name).is_file():
            shutil.copy(Path(repo) / name, staging / name)
    (staging / "SOURCE").write_text("https://github.com/" + SERVER + "\n")
    if not any((staging / "light-blue").glob("*.svg")) or not any((staging / "dark-blue").glob("*.svg")):
        sys.exit("no icons found")
    shutil.rmtree(root, ignore_errors=True)
    staging.rename(root)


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
    if len(sys.argv) == 3 and sys.argv[1] == "install":
        install(sys.argv[2])
    elif len(sys.argv) == 4 and sys.argv[1] == "select":
        select(sys.argv[2], sys.argv[3])
    else:
        sys.exit("usage: tinted-icons.py install <repo> | select <color> <light|dark>")
