#!/usr/bin/env python3
"""mcp_cli.py -- MCP registry lifecycle (status | pins | setup | sync | index).

status   read-only: per pinned server, resolvability + canonical host entry. Always exit 0.
pins     print the pinned registry (scripts/agents/mcp-servers.json) verbatim.
setup    npm servers -> project-local prefix (.npm-prefix, gitignored, no -g);
         pixi servers -> provision their own pixi environment. Idempotent: a server
         already at its pin with a live bin/env is skipped. `--force` reinstalls.
         A missing toolchain is a visible SKIP (exit 3), never a silent no-op.
sync     alias of setup until an incremental cache exists.
index    build the codegraph index; SKIP/3 when the bin is absent.

npm and node live inside the pixi env (.pixi/envs/*/bin) and are NOT on the GUI-host
PATH, so every npm/bin invocation prepends their dirs to PATH (R2/S2 toolchain rule).
"""

import glob
import json
import os
import shutil
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
REGISTRY = os.path.join(HERE, "mcp-servers.json")
AGENTS_MCP = os.path.join(ROOT, ".agents", "mcp.json")
NPX_PREFIX = os.path.join(HERE, ".npm-prefix")
STATE = os.path.join(NPX_PREFIX, "install-state.json")
SKIP_RC = 3
PREFIX = "[mcp]"


# ---- resolution helpers ---------------------------------------------------
def _npm():
    for cand in sorted(glob.glob(os.path.join(ROOT, ".pixi", "envs", "*", "bin", "npm")), reverse=True):
        if os.access(cand, os.X_OK):
            return cand
    return shutil.which("npm") or ""


def _pixi():
    p = shutil.which("pixi")
    if p:
        return p
    home = os.path.join(os.path.expanduser("~"), ".pixi", "bin", "pixi")
    return home if os.access(home, os.X_OK) else ""


def _bin_env(*dirs):
    keep = [d for d in dirs if d]
    npm = _npm()
    if npm:
        keep.append(os.path.dirname(npm))
    env = dict(os.environ)
    env["PATH"] = os.pathsep.join(keep + [env.get("PATH", "")])
    return env


def _npm_run(npm, args, **kw):
    kw.setdefault("env", _bin_env(os.path.dirname(npm)))
    return subprocess.run([npm, *args], **kw)


def _bin_path(binname):
    p = os.path.join(NPX_PREFIX, "node_modules", ".bin", binname)
    return p if os.access(p, os.X_OK) else ""


# ---- install state --------------------------------------------------------
def _load_state():
    try:
        return json.load(open(STATE, encoding="utf-8"))
    except (OSError, ValueError):
        return {}


def _save_state(state):
    os.makedirs(NPX_PREFIX, exist_ok=True)
    with open(STATE, "w", encoding="utf-8") as fh:
        json.dump(state, fh, indent=2, sort_keys=True)
        fh.write("\n")


def _npm_installed(spec, state):
    got = state.get(spec.get("pkg", ""), {}).get("version")
    return got == spec.get("version") and bool(_bin_path(spec.get("bin", "")))


def _pixi_installed(spec):
    env = spec.get("pixi_env", "")
    return bool(env) and os.path.isdir(os.path.join(ROOT, ".pixi", "envs", env))


# ---- commands -------------------------------------------------------------
def _resolve(spec):
    kind = spec.get("kind", "?")
    if kind == "npm":
        binname = spec.get("bin", "")
        found = _bin_path(binname) or shutil.which(binname)
        return "npm %s@%s -> %s" % (spec.get("pkg", "?"), spec.get("version", "?"),
                                    found or "not resolved (run: mcp setup)")
    if kind == "pixi":
        env = spec.get("pixi_env", "-")
        state = "installed" if _pixi_installed(spec) else "env absent (run: mcp setup)"
        return "pixi env %s task %s -> %s" % (env, spec.get("task", "-"), state)
    return kind


def cmd_status():
    try:
        registry = json.load(open(REGISTRY, encoding="utf-8"))
    except OSError:
        print("%s: registry missing (%s)" % (PREFIX, os.path.relpath(REGISTRY, ROOT)))
        return 0
    print("%s npm: %s" % (PREFIX, _npm() or "absent (provision the pixi env, or install node)"))
    for name, spec in registry.items():
        print("%s %-16s %s" % (PREFIX, name, _resolve(spec)))
    if os.path.exists(AGENTS_MCP):
        servers = json.load(open(AGENTS_MCP, encoding="utf-8")).get("mcpServers", {})
        print("%s canonical .agents/mcp.json: %d server(s): %s"
              % (PREFIX, len(servers), ", ".join(sorted(servers))))
    return 0


def cmd_pins():
    try:
        sys.stdout.write(open(REGISTRY, encoding="utf-8").read())
    except OSError:
        print("%s: registry missing" % PREFIX)
        return 1
    return 0


def cmd_setup(argv):
    forced = "--force" in argv
    registry = json.load(open(REGISTRY, encoding="utf-8"))
    state = _load_state()
    rc = 0

    npm = _npm()
    npm_specs = [(n, s) for n, s in registry.items() if s.get("kind") == "npm"]
    if npm_specs and not npm:
        print("%s: SKIP npm setup -- npm absent (provision the pixi env, or install node)"
              % PREFIX, file=sys.stderr)
        rc = SKIP_RC
    elif npm:
        os.makedirs(NPX_PREFIX, exist_ok=True)
        for name, spec in npm_specs:
            pkg, ver, binname = spec.get("pkg", ""), spec.get("version", ""), spec.get("bin", "")
            if not forced and _npm_installed(spec, state):
                print("%s: %s@%s already installed (%s)" % (PREFIX, pkg, ver, name)); continue
            print("%s: installing %s@%s (%s)" % (PREFIX, pkg, ver, name))
            r = _npm_run(npm, ["install", "--prefix", NPX_PREFIX, "%s@%s" % (pkg, ver)], cwd=HERE)
            if r.returncode != 0:
                rc = max(rc, r.returncode); continue
            state.setdefault(pkg, {})["version"] = ver
            state[pkg]["bin"] = _bin_path(binname)
            _save_state(state)

    pixi = _pixi()
    pixi_specs = [(n, s) for n, s in registry.items() if s.get("kind") == "pixi"]
    if pixi_specs and not pixi:
        print("%s: SKIP pixi setup -- pixi absent (run: ./bootstrap.sh)" % PREFIX, file=sys.stderr)
        rc = max(rc, SKIP_RC)
    elif pixi:
        for name, spec in pixi_specs:
            env = spec.get("pixi_env", "")
            if not env:
                continue
            if not forced and _pixi_installed(spec):
                print("%s: pixi env %s already installed (%s)" % (PREFIX, env, name)); continue
            print("%s: provisioning pixi env %s (%s)" % (PREFIX, env, name))
            r = subprocess.run([pixi, "install", "-e", env, "--manifest-path",
                                os.path.join(ROOT, "pixi.toml")], cwd=ROOT)
            rc = max(rc, r.returncode)

    if rc == 0:
        print("%s: add %s to PATH to run the installed servers"
              % (PREFIX, os.path.join(NPX_PREFIX, "node_modules", ".bin")))
    return rc


def cmd_index():
    binname = "codegraph"
    binpath = os.path.join(NPX_PREFIX, "node_modules", ".bin", binname)
    exe = binpath if os.access(binpath, os.X_OK) else shutil.which(binname)
    if not exe:
        print("%s: SKIP index -- %s absent (run: mcp setup)" % (PREFIX, binname), file=sys.stderr)
        return SKIP_RC
    env = _bin_env(os.path.dirname(exe))
    if not os.path.isdir(os.path.join(ROOT, ".codegraph")):
        r = subprocess.run([exe, "init"], cwd=ROOT, env=env)
        if r.returncode != 0:
            return r.returncode
    return subprocess.run([exe, "index"], cwd=ROOT, env=env).returncode


def main(argv):
    cmd = argv[1] if len(argv) > 1 else "status"
    rest = argv[2:]
    if cmd == "status":
        return cmd_status()
    if cmd == "pins":
        return cmd_pins()
    if cmd in ("setup", "sync"):
        return cmd_setup(rest)
    if cmd == "index":
        return cmd_index()
    print("usage: mcp_cli.py status|pins|setup [--force]|sync|index", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
