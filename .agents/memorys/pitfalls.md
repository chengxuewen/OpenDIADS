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

## PIT-7: bindgen's layout test is self-consistent, not drift-detecting (2026-12-10)
- **Symptom**: appending a `u32` field to `opendiads_bc.h` and rebuilding
  `opendiads-rte-sys` produced NO error, although the struct's size and every later field
  offset moved. bindgen 0.73 does emit a layout assert, so the ABI looked protected.
- **Root cause**: bindgen generates the assert FROM the same header run, so both sides move
  together (`size_of::<odi_vm_ctx>() - Nusize` where `N` is regenerated each time). It is a
  self-consistency check. Under edition 2024 it is also emitted as a const-eval array-index
  assert rather than a `#[test]`, so `cargo test` reports zero layout tests and looks empty.
  Turning on `.layout_tests(true)` explicitly made it WORSE (suppressed the const form); the
  CLI flag is `--no-layout-tests` because the default is on.
- **Solution**: state the frozen numbers independently. `crates/opendiads-rte-sys/tests/
  abi_frozen.rs` pins size 56, align 8, and all eleven field offsets as literals, plus the
  D23 pointer-not-inline property, and calls into the C library to prove the link.
- **Verification**: inserting one field before `pause` reddens THREE of those tests and
  nothing else; removing it returns 4/4 green.
- **Forbidden**: treating a bindgen-generated layout assert as ABI drift protection; assuming
  `cargo test` output ending in `0 passed` means no layout check exists.

## PIT-8: a build script that needs libclang breaks the plain cargo legs (2026-12-10)
- **Symptom**: `check.sh cargo-check` went red with "Unable to find libclang" the moment the
  `rte-sys` crate joined the workspace, while the same test passed under an explicit
  `LIBCLANG_PATH=...` prefix.
- **Root cause**: libclang lives in the pixi `ffi-spike` environment by design (D54 keeps
  spikes out of `base`), and a bare `cargo build` inherits no `LIBCLANG_PATH`. The gate legs
  run cargo directly, so they never saw the spike's exports.
- **Solution**: `build.rs` discovers the library itself -- when `LIBCLANG_PATH` is unset it
  probes `.pixi/envs/ffi-spike/lib` then `default/lib` and sets the variable before bindgen
  runs. The default environment stays clean and the plain legs work.
- **Verification**: `bash scripts/check.sh cargo-test` passes with no `LIBCLANG_PATH` in the
  environment; `p1-2-bindgen` reports the frozen ABI held.
- **Forbidden**: adding libclang to the `base` feature to make a build script work (that
  drags the spike into every environment, exactly what D54 split it out to avoid).

## PIT-9: the C loader keeps a pointer into the caller's image buffer (2026-12-10)
- **Symptom**: the first `step` on every golden through the safe wrapper faulted with
  `ODI_BC_ERR_OP_UNKNOWN` (0xA3) even though the image decoded correctly and
  `odi_vm_load` returned 0. A standalone trace of the same load showed a valid ctx
  (`ctx.code` first byte 0x11, `code_len` 28) and executed fine.
- **Root cause**: `odi_vm_load` stores a pointer to the code SEGMENT inside the caller's
  buffer (`ctx.code = seg`). The wrapper built `Image` in `from_hex`, passed
  `image.image.as_ptr()`, then let the `Image` drop when `load` returned -- so `ctx.code`
  pointed at freed heap. The standalone trace passed only because its `img` outlived the
  call. This is exactly the D23 hazard in reverse: the register file is caller-owned, and
  so is the image.
- **Solution**: `Vm` owns the bytes (`_image: Box<[u8]>`), cloned into a box before the
  load call. The field is never read; its only job is ownership, so it is named with a
  leading underscore and documented.
- **Verification**: all six `opendiads-rte` golden tests pass, including g001's loop and
  g003's two-pass persistence; before the fix, all six faulted on the first step.
- **Forbidden**: letting a decoded image live only for the duration of the `odi_vm_load`
  call; assuming a successful load means the buffer may be freed.

## PIT-10: a breakpoint is persistent, so a resume loop pauses forever (2026-12-10)
- **Symptom**: after a breakpoint fired at pc 4 and `resume` cleared the pause flag, the
  g001 test never halted: the loop kept returning to pc 4 and pausing again.
- **Root cause**: D36 makes the breakpoint a pc-equality stop held in the ctx table. Clear
  the pause flag and the next arrival at the same pc pauses again -- correct behaviour, a
  wrong test.
- **Solution**: `Vm::clear_breakpoints()` empties the table through the ctx (the host owns
  it per D36), and the test clears before resuming. The `resume` doc now says so.
- **Verification**: the breakpoint test asserts pause at pc 4, clears, resumes, halts, and
  ends with S[0] == 0.
- **Forbidden**: treating `resume` as "run past this breakpoint once"; it only clears the
  pause flag.

## PIT-11: a lenient frontmatter regex let a skill through that the host then dropped (2026-12-11)

- **Symptom**: `decision-lenses` passed `gate-skills` and the full local gate, yet the host
  never listed it as an available skill. The host log showed `skills rescanned` for the file
  and nothing after. The three skills landed in the same commit all loaded.
- **Root cause**: the skill's frontmatter had a double-quoted `description:` containing a
  bare backslash (a `\` used as a separator inside a trigger phrase). In a YAML
  double-quoted scalar a backslash starts an escape, and `\` before an ordinary character
  is a parse error. The host is a strict YAML reader, so it rejected the whole file.
  `skills-links.py` read frontmatter with a per-line regex and `strip('"')`, which accepts
  any bytes: the gate measured "a description exists", not "the host can parse this".
- **Solution**: replace the backslash with `/` in the description. Add `_strict_errors()`
  to `skills-links.py`, which rejects invalid escapes and unterminated quoted values, and
  call it from `_check`. Cover it with `test_invalid_escape_in_frontmatter_is_red`.
- **Verification**: `python3 scripts/agents/skills-links.py check` prints
  `invalid escape` and exits 1 when the broken file from commit `bdda951` is planted, and
  exits 0 with `33 skill(s), 0 finding(s)` once the fix is restored.
  `python3 scripts/agents/test_agents.py` reports `Ran 5 tests ... OK`.
- **Forbidden**: writing a `\` inside a double-quoted frontmatter value; trusting a green
  `gate-skills` as proof that the host loaded a skill. When a skill does not show up, read
  the host log (`skills rescanned` with no load following) and parse the frontmatter with a
  strict reader before anything else.

## PIT-12: a clock that never advanced passed its verification (2026-12-11)

- **Symptom**: the bare-metal clock in `ports/arm-cm/none/gnu/plat.c` was committed as working. A
  firmware built with it produced the right signals under Renode. Later a counter was simulated
  the way SysTick behaves with the reload value that file sets: after 1, 10, 100 and 1,000 us of
  real time the clock's reading had not moved at all.
- **Root cause**: the verification exercised the firmware, not the clock. The test program never
  read time, so a clock that stood still changed nothing it could observe. The defect itself was a
  contradiction inside the file: the reload value made the counter restart every microsecond, while
  the arithmetic assumed it restarted only after its full 24-bit range.
- **Solution**: verify a function with a test that fails when that function is wrong (C0). For the
  clock that is a unit test which feeds a simulated counter and asserts the elapsed time. The
  repair of the clock must add that test.
- **Verification**: `bash ports/arm-cm/none/gnu/test_clock.sh` once the repair lands. Until then
  the clock is a known defect, listed in the backlog as item S.
- **Forbidden**: accepting "the program ran" as proof of a function the program never exercises.

## PIT-13: statements in authoritative text were not backed by their source (2026-12-11)

- **Symptom**: three statements written as facts did not hold. D69 said the watchdog was covered
  by tests, and none existed. D77 cited a document as support for binding tasks to cores, and the
  document says a runtime may reserve a core. An architecture diagram and a review evidence pack
  said tasks run one after another, and no ruling had ever said so.
- **Root cause**: each sentence was written from the author's recollection instead of from the
  thing it pointed at. Nothing required a sentence to name the test, the line, or the ruling.
- **Solution**: C5. A claim that something is covered or tested names the test or command. A
  citation gives the line and says what the line states. A property drawn in a diagram names its
  ruling or is marked as not ruled. D80, D81 and the two addenda of 2026-12-11 correct the record.
- **Verification**: `bash scripts/gate-ruling-evidence.sh`. It plants a coverage claim with no
  test named, asserts that the scan reddens on it, then scans every ledger entry from D91 on.
- **Forbidden**: writing "covered by tests" or "as documented in", or drawing a behaviour as
  settled, without naming the test, the line, or the ruling.

## PIT-14: commit messages drafted by eye were rejected for line length (2026-12-11)

- One-line capture: more than ten commit attempts in one session were stopped by the commit-shape
  hook because a body line ran past 72 characters. Fix: measure the message before committing, with
  `printf '%s\n' "$msg" | bash scripts/check-commit-shape.sh`, or a length check in the script
  that writes the message.
## PIT-15: community-practice lens skipped live web research when search was available (2026-12-15)

- **Symptom**: two consecutive adjudications (D173 and the pending OS-port cycle adjudication) presented community-practice tables sourced from model knowledge and in-repo records while web search was available; the user challenged the missing online investigation.
- **Root cause**: the lens wording only required disclosing "online verification was not run", so disclosure was treated as compliance and the search was skipped for RTOS/PLC behavior assumed to be common knowledge.
- **Solution**: `decision-lenses` now makes live web research mandatory for the community lens whenever web search is available (URL + date + snippet-vs-full-page recorded per row); model knowledge is allowed only when search is actually unavailable and disclosed once per session. `adjudication-walkthrough` landing discipline 3 and its anti-pattern table carry the same rule.
- **Verification**: `grep -nE "live web|live-web" .agents/skills/decision-lenses/SKILL.md .agents/skills/adjudication-walkthrough/SKILL.md` and `python3 scripts/agents/skills-links.py check`.
- **Forbidden**: offering a community-practice table based only on model memory while web search is available, or treating a disclosure sentence as a substitute for running the search.
