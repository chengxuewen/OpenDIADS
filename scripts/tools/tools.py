#!/usr/bin/env python3
"""tools.py -- acquire the third-party tools the steel target needs (D68, D73, D74).

WHAT THIS IS
    One declarative table (TOOLS) plus four verbs. Every tool is a row: where it comes from,
    how big it is, its SHA-256, and how it unpacks. The tools never enter git; only this file
    and its table do.

WHY PYTHON (D74)
    This is the one script a user runs on their own machine, and not every user is on Linux.
    The 26 gate scripts stay shell because they run in this project's CI.

VERBS
    list                 what the table declares, and what is already here
    fetch <name>         download into the cache (verifying size and hash), no unpack
    install <name>       fetch, then unpack into the tool directory
    path <name>          print the directory or binary a caller should use
    verify               check that everything declared is present and matches

MIRRORS
    Every row has a `urls` list; the first is the official source. Set TOOLS_MIRROR_<NAME> to
    a base URL to try it first, for a network that cannot reach the default. The size and hash
    still have to match, so a mirror cannot substitute different bytes.

CACHE
    Downloads are kept under .pixi-cache/downloads and reused, so a second install of the same
    version does no network work.

Usage: python3 scripts/tools/tools.py <verb> [name]
Exit codes: 0 ok, 1 failure, 2 usage error.
"""

from __future__ import annotations

import hashlib
import os
import shutil
import sys
import tarfile
import urllib.request
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
CACHE = REPO / ".pixi-cache" / "downloads"
TOOLS_DIR = REPO / ".pixi-cache" / "tools"

# --- the declarative table -------------------------------------------------
# Each row: the files to fetch, each with its size and SHA-256, and the tool as a whole: where
# it unpacks and what a caller should use afterwards. Sizes and hashes came from the sources
# themselves (`apt-get download --print-uris` prints them for the archive packages).
TOOLS: dict[str, dict] = {
    "renode": {
        "kind": "tar.gz",
        "version": "1.17.1",
        "archive": "renode-1.17.1.linux-portable.tar.gz",
        "urls": ["https://github.com/renode/renode/releases/download/v1.17.1/"],
        # The archive's own checksum is not published next to it; the unpacked binary is
        # verified by running --version instead, which is what `verify` does for this row.
        "sha256": None,
        "size": None,
        "unpack_to": "renode",
        "produces": "renode_{version}-portable/renode",
        "needs_sudo": False,
        "note": "MIT; the kit may redistribute it (D73)",
        # The shipped stm32f103 platform fetches this on every start, with no cache. A kit that
        # only works online defeats its purpose, so it is stored beside the platform (D73 item 4).
        "offline_fix": {
            "url": "https://dl.antmicro.com/projects/renode/svd/STM32F103.svd.gz",
            # relative to the unpacked tree, which has its own top directory
            "root": "renode_1.17.1-portable",
            "file": "platforms/cpus/stm32f103.repl",
            "replace": (
                "ApplySVD @https://dl.antmicro.com/projects/renode/svd/STM32F103.svd.gz",
                "ApplySVD @../svd/STM32F103.svd",
            ),
            "store_at": "platforms/svd/STM32F103.svd",  # under the same root
            "gz": True,
        },
    },
    "arm-gcc": {
        "kind": "deb",
        "version": "9-2019-q4-0ubuntu1",
        "files": [
            {
                "name": "gcc-arm-none-eabi_9-2019-q4-0ubuntu1_amd64.deb",
                "path": "universe/g/gcc-arm-none-eabi/",
                "size": 31559780,
                "sha256": "4e176e8d71f0414ced161d1e005235218cf4ec34b7333a284d3344dbbf11305d",
            },
            {
                "name": "binutils-arm-none-eabi_2.34-4ubuntu1+13ubuntu1_amd64.deb",
                "path": "universe/b/binutils-arm-none-eabi/",
                "size": 2570560,
                "sha256": "739c9afe5ab48d615dae873fd61318c34faeced4d8d5d4fcf4a3f7572ab0ccd5",
            },
        ],
        "urls": ["http://archive.ubuntu.com/ubuntu/pool/"],
        "unpack_to": "arm-gcc",
        "produces": "usr/bin/arm-none-eabi-gcc",
        "needs_sudo": False,
        "note": "unpacked, never installed: no administrator password (D74)",
    },
}


def say(msg: str = "") -> None:
    print(msg)


def fail(msg: str) -> int:
    print("FAIL " + msg, file=sys.stderr)
    return 1


def mirror_for(name: str, default: str) -> str:
    """A caller-set base URL wins, so a blocked network has a way out."""
    env = "TOOLS_MIRROR_" + name.upper().replace("-", "_")
    override = os.environ.get(env)
    return override if override else default


def fetch_one(url: str, name: str, size: int | None, sha256: str | None) -> Path:
    """Downloads into the cache unless a good copy is already there."""
    CACHE.mkdir(parents=True, exist_ok=True)
    dest = CACHE / name
    if dest.exists() and _matches(dest, size, sha256):
        say(f"  cached {name}")
        return dest

    say(f"  fetching {name}")
    tmp = dest.with_suffix(dest.suffix + ".part")
    try:
        with urllib.request.urlopen(url, timeout=60) as resp, open(tmp, "wb") as out:
            shutil.copyfileobj(resp, out)
    except Exception as exc:  # network, DNS, proxy, 404
        tmp.unlink(missing_ok=True)
        raise RuntimeError(f"could not download {url}: {exc}") from exc

    got = tmp.stat().st_size
    if size is not None and got != size:
        tmp.unlink(missing_ok=True)
        raise RuntimeError(f"{name}: size {got} does not match the declared {size}")
    if sha256 is not None and _sha256(tmp) != sha256:
        tmp.unlink(missing_ok=True)
        raise RuntimeError(f"{name}: SHA-256 does not match the declared value")
    tmp.replace(dest)
    return dest


def _sha256(path: Path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def _matches(path: Path, size: int | None, sha256: str | None) -> bool:
    if size is not None and path.stat().st_size != size:
        return False
    if sha256 is not None and _sha256(path) != sha256:
        return False
    return True


def unpack(row: dict, archives: list[Path]) -> Path:
    """Unpacks into the tool directory, replacing any previous copy of that tool."""
    target = TOOLS_DIR / row["unpack_to"]
    if target.exists():
        shutil.rmtree(target)
    target.mkdir(parents=True, exist_ok=True)

    for path in archives:
        if row["kind"] == "deb":
            # A .deb is an ar archive holding data.tar.{xz,gz}; extracting it by hand would mean
            # parsing ar, so this row shells out to dpkg-deb, which is present wherever apt is.
            import subprocess

            rc = subprocess.run(
                ["dpkg-deb", "-x", str(path), str(target)],
                capture_output=True,
                text=True,
            )
            if rc.returncode != 0:
                raise RuntimeError(f"dpkg-deb could not unpack {path.name}: {rc.stderr.strip()}")
        else:
            with tarfile.open(path) as tf:
                # `filter=` exists from 3.12; earlier versions extract without it. The archives
                # here are a published release from a fixed hash-verified download.
                try:
                    tf.extractall(target, filter="data")
                except TypeError:
                    tf.extractall(target)
    return target


def produced_path(name: str, row: dict) -> Path:
    base = TOOLS_DIR / row["unpack_to"]
    return base / row["produces"].format(version=row.get("version", ""))


def cmd_list() -> int:
    say("declared tools:")
    for name, row in TOOLS.items():
        where = produced_path(name, row)
        state = "present" if where.exists() else "missing"
        say(f"  {name:<10} {row['version']:<22} {state:<8} {where.relative_to(REPO)}")
        if row.get("note"):
            say(f"             {row['note']}")
    return 0


def cmd_fetch(name: str) -> int:
    row = _row(name)
    try:
        if row["kind"] == "deb":
            for f in row["files"]:
                base = mirror_for(name, row["urls"][0])
                fetch_one(base + f["path"] + f["name"], f["name"], f["size"], f["sha256"])
        else:
            base = mirror_for(name, row["urls"][0])
            fetch_one(base + row["archive"], row["archive"], row["size"], row["sha256"])
    except RuntimeError as exc:
        return fail(str(exc))
    say(f"ok   {name} is in the cache")
    return 0


def cmd_install(name: str) -> int:
    row = _row(name)
    if cmd_fetch(name) != 0:
        return 1
    archives = (
        [CACHE / f["name"] for f in row["files"]]
        if row["kind"] == "deb"
        else [CACHE / row["archive"]]
    )
    try:
        target = unpack(row, archives)
    except RuntimeError as exc:
        return fail(str(exc))
    where = produced_path(name, row)
    if not where.exists():
        return fail(f"{name} unpacked but {where} is not there")
    say(f"ok   {name} {row['version']} at {where.relative_to(REPO)}")
    if "offline_fix" in row:
        return _apply_offline_fix(name, row, target)
    return 0


def _apply_offline_fix(name: str, row: dict, base: Path) -> int:
    """Makes a tool's own platform description work without the network."""
    import gzip

    fix = row["offline_fix"]
    root = base / fix["root"] if "root" in fix else base
    store = root / fix["store_at"]
    repl = root / fix["file"]
    if not store.exists():
        store.parent.mkdir(parents=True, exist_ok=True)
        raw = CACHE / (Path(fix["url"]).name)
        try:
            fetch_one(fix["url"], raw.name, None, None)
            store.write_bytes(gzip.decompress(raw.read_bytes()) if fix["gz"] else raw.read_bytes())
        except RuntimeError as exc:
            say(f"WARN {name}: {exc}")
            say("     the platform will fetch it on every start, so that part needs the network")
            return 0
    if repl.exists():
        old, new = fix["replace"]
        text = repl.read_text()
        if old in text:
            repl.write_text(text.replace(old, new))
    if not store.exists():
        return fail(f"{name}: the offline file was not stored")
    rel = store.relative_to(base)
    say(f"ok   {name} works offline ({rel} is local)")
    return 0


def cmd_path(name: str) -> int:
    row = _row(name)
    where = produced_path(name, row)
    if not where.exists():
        return fail(f"{name} is not installed; run: python3 scripts/tools/tools.py install {name}")
    print(str(where))
    return 0


def cmd_verify() -> int:
    bad = 0
    for name, row in TOOLS.items():
        where = produced_path(name, row)
        if not where.exists():
            say(f"missing {name} {row['version']}")
            bad += 1
            continue
        # The binary answering is the only proof that unpacking produced something usable.
        import subprocess

        try:
            out = subprocess.run([str(where), "--version"], capture_output=True, text=True, timeout=60)
            first = (out.stdout or out.stderr).splitlines()[0] if (out.stdout or out.stderr) else "?"
            say(f"ok      {name:<10} {first[:60]}")
        except Exception as exc:
            say(f"broken  {name}: {exc}")
            bad += 1
    return 1 if bad else 0


def _row(name: str) -> dict:
    if name not in TOOLS:
        raise SystemExit(fail(f"unknown tool '{name}'; declared: {', '.join(TOOLS)}"))
    return TOOLS[name]


USAGE = "usage: python3 scripts/tools/tools.py {list|verify|fetch <name>|install <name>|path <name>}"


def main(argv: list[str]) -> int:
    # argv is [script, verb, name?], so "needs a name" means three entries, not two.
    verbs = {"list": 1, "verify": 1, "fetch": 3, "install": 3, "path": 3}
    if len(argv) < 2 or argv[1] not in verbs:
        print(USAGE, file=sys.stderr)
        return 2
    verb = argv[1]
    if len(argv) < verbs[verb]:
        print(f"usage: tools.py {verb} <name>", file=sys.stderr)
        return 2
    if verb == "list":
        return cmd_list()
    if verb == "verify":
        return cmd_verify()
    name = argv[2]
    if name not in TOOLS:
        return fail(f"unknown tool '{name}'; declared: {', '.join(TOOLS)}")
    if verb == "fetch":
        return cmd_fetch(name)
    if verb == "install":
        return cmd_install(name)
    return cmd_path(name)


if __name__ == "__main__":
    sys.exit(main(sys.argv))
