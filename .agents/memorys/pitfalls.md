# OpenDIADS — Pitfalls & Gotchas

> On-demand. Five-part form: `## PIT-{n}: Title (date)` — Symptom / Root cause / Solution / Verification / Prevention.
> Append-only; supersede, never delete.

## PIT-1: ASCII-only artifacts carry a mild readability tradeoff (2026-12-08)

- **Symptom**: Generated `.agents/` seed artifacts use em-dashes replaced with plain hyphens and
  ASCII arrows (`->`) to stay safely byte-clean across filesystems and gates.
- **Root cause**: C1 requires English artifacts; avoiding full-width punctuation keeps `gate-i18n`
  green and avoids case-sensitive filesystem surprises.
- **Solution**: Keep artifacts ASCII. Use `-` for ranges, `->` for flow, `>=` for comparisons.
- **Verification**: `bash scripts/gate-i18n.sh` stays green with no `# c1:allow` lines needed.
- **Prevention**: The rule set itself models the style; new artifacts copy it.

## PIT-2: Directory name is `memorys`, not `memories` (2026-12-08)

- **Symptom**: A seed write first landed under `.agents/memories/` (misspelling), splitting memory.
- **Root cause**: Familiar word auto-corrected while typing paths.
- **Solution**: The canonical memory root is **`.agents/memorys/`** everywhere (matches the reference
  `memorys_root` in `targets.json`).
- **Verification**: `grep -n memorys .agents/agents/targets.json` returns the configured root.
- **Prevention**: Generators read `memorys_root` from `targets.json`; never hardcode the path.

## PIT-3: `git submodule add <url> --force` swallows `--force` as the path (2026-12-10)

- **Symptom**: A phantom submodule `3rdparty/--force` appeared: gitlink in the index, a
  `[submodule "3rdparty/--force"]` block in `.git/config`, and a full module git dir at
  `.git/modules/3rdparty/--force` (with its own objects clone), while the real target
  `3rdparty/OpenDIADS-RTE` also existed.
- **Root cause**: `git submodule add <url> --force` parses `--force` AFTER the URL as the
  `<path>` operand, so the flag became the directory name. Flags must precede the URL:
  `git submodule add --force <url> <path>`.
- **Solution**: Remove all four residues: `git rm --cached -- '3rdparty/--force'`;
  re-stage the corrected `.gitmodules`; `git config --remove-section 'submodule.3rdparty/--force'`;
  `rm -rf .git/modules/3rdparty/./--force` (the `./` prefix stops `rm` from eating the
  leading-dash name as its own `--force` option). Do NOT use `git submodule deinit` — it
  assumes a working-tree checkout that does not exist here.
- **Verification**: `git ls-files -s | grep -- '--force'` empty; `git config -l | grep -- '--force'`
  empty; `git submodule status` shows only the real entry.
- **Prevention**: Type submodule-add with flags first (`git submodule add --force <url> <path>`);
  treat any directory whose name starts with `-` under `.git/modules/` as a flag-eaten path and
  investigate before deleting anything else.

## PIT-4: Hand-written test fixtures and parsers drift from the grammar they test (2026-12-10)
- **Symptom**: the first gate run in the RTE subrepo went red on four of nine legs, none
  of them an engine bug: (a) `asm.c` split operands on commas only, so `LOAD r0, 5` never
  separated the mnemonic (contract 8a's grammar is whitespace-separated mnemonic,
  comma-separated operands); (b) the same splitter was assumed to carry the leading
  instruction index (it does not -- it is whitespace-separated too); (c) `g002`'s `.in`
  put the read-source value on index 4 while the program read index 5; (d) `g003`'s
  `.expected` held the two-pass result but the CMake case ran one pass.
- **Root cause**: the fixtures and the parser were written from the same mental model
  instead of from the normative grammar text, so one misreading propagated into both.
  Every failure was found by the gate, not by reading -- which is the gate doing its job.
- **Solution**: peel the optional index and the mnemonic by whitespace BEFORE splitting
  operands on commas (one function, `asm_build_line`); derive every `.in`/`.expected` from
  the program's actual index arithmetic; give the multi-pass case TWO expectations (a
  single-pass control and the two-pass result) so the control itself proves the delta.
- **Verification**: `bash check.sh` -> `ok=9 fail=0`; ctest 7/7; the single-pass control
  ends at 5 while the two-pass run ends at 10.
- **Forbidden**: transcribing an operand grammar from memory when the contract carries a
  normative grammar section (8a); adding a `.expected` file without deriving it from the
  instruction indices the program actually touches.

## PIT-5: pixi capability probes must not run through a login shell; [environments] cannot be reopened (2026-12-10)
- **Symptom**: `pixi run bash -lc 'echo $CC; which g++'` reported an empty `CC`/`CXX` and
  no `g++`, which was read as "pixi cannot provide a C++ toolchain". After declaring
  `gxx_linux-64` in a scratch manifest, `pixi install` succeeded and the compiler was
  present -- and it is NAMED `x86_64-conda-linux-gnu-g++`, never plain `g++`.
- **Root cause**: two separate mistakes. (1) `bash -lc` sources `/etc/profile`, which
  resets `PATH` and discards the environment activation pixi injected; the probe itself
  manufactured the false negative. (2) The manifest had simply never declared any C/C++
  dependency, so the default environment was correct in not having one.
- **Solution**: probe pixi environments with `pixi run bash -c` (no login shell). Declare
  toolchains explicitly in the manifest -- pixi installs what the manifest asks for and
  nothing more. Resolve the C++ binary by probing candidates
  (`x86_64-conda-linux-gnu-g++`, `g++`, `c++`, `clang++`), never by hard-coding `g++`.
- **Verification**: `pixi run -e cxx-spike bash -c 'echo $CXX'` prints a path inside
  `.pixi/envs/cxx-spike/bin/`; `lscpu`-independent check `bash 3rdparty/OpenDIADS-RTE/check.sh`
  reports `ok=11 fail=0` under that environment and a loud skip on a bare host.
- **Forbidden**: concluding "the tool manager cannot do X" from a probe that ran through a
  login shell; hard-coding `g++` as the C++ binary name.

## PIT-6: a second [environments] table in pixi.toml is a hard manifest error (2026-12-10)
- **Symptom**: appending a fresh `[environments]` block with the new `cxx-spike` entry made
  `pixi install` fail with `redefinition of table 'environments'`; the lock was not
  regenerated and the environment never appeared.
- **Root cause**: TOML tables are single-definition. The existing `[environments]` block
  already existed, so a second header redefines it.
- **Solution**: append the new environment as a row INSIDE the existing `[environments]`
  table. Feature blocks (`[feature.cxx...]`) may be new tables; the `[environments]` one
  may not be reopened.
- **Verification**: `pixi lock` succeeds and the lock's env list gains the new name
  (`default`, `serena`, `cxx-spike`); `pixi install -e cxx-spike` creates `.pixi/envs/cxx-spike`.
- **Forbidden**: adding an environment by opening a second `[environments]` block; assuming
  a failed `pixi install` changed the lock (it did not).
