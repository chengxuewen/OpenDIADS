# Verification baseline and tool matrix (D247, E0-7)

> Status: **normative verification strategy/tool matrix for the v2-runtime plan, E0-7,
> 2026-12-17 (D247).** Every slice task card cites these tier commands or exact per-slice
> commands/oracles; a missing tool/job is a visible fail/skip, never `ok` (D235). This
> document records the layered baseline, pinned tools/versions/checksums, exact commands and
> flags, hermetic/determinism contracts, coverage baseline and ratchet policy, TSan/helgrind
> decision, fuzz/property conventions and the nightly/T4 job skeleton. No certification or
> production-readiness claim is made; production release requires G3-1/G3-2/G3-3 evidence
> with no waiver (D253).

## 1. Authority and tool pinning

- The single local gate is `bash scripts/check.sh --strict` (CI=1/`--strict`); CI
  `.github/workflows/ci.yml` mirrors that script, never a second gate definition (D235).
- Downloaded binaries are pinned by checksum: `scripts/tool-matrix.env` pins
  `PIXI_VERSION=0.78.0` with `PIXI_SHA256` and GitHub Actions checkout/upload SHAs;
  `scripts/provision-ci-pixi.sh` verifies sha256 before use; only SHA-pinned actions are
  allowed in workflows.
- Dependency/tool packages come from the conda/pixi lock (`pixi.lock` package hashes) and
  frozen installs (`pixi install --frozen -e default`, `-e ffi-spike`); unpinned `latest`
  installs or unverified curl/pip downloads are forbidden in gates and CI.
- Required heavy-tier tool versions are pinned in `scripts/tool-matrix.env`
  (`VERIFY_*_VERSION`); tool versions are verified/provisioned in pinned environments before a
  job may claim pass. A missing tool exits nonzero with `FAIL nightly-heavy: missing required
  tool ...` (or a required-leg fail), never a silent skip.
- Evidence for every command is compact: command, exit status, redirected log path in a
  unique `RUN_DIR`, test counts/names, date, tool version where relevant, artifact reference;
  no secrets/large logs in ledger entries.

## 2. Pinned tool and version matrix

Local verification host baseline (observed 2026-12-17, Linux x86_64):

| Tool | Pinned version | Source / pin verification | Tiers |
|---|---|---|---|
| pixi | 0.78.0 | `PIXI_URL` + `PIXI_SHA256` in `scripts/tool-matrix.env`; `provision-ci-pixi.sh` | T0-T4 provisioning |
| Rust / cargo | rustc 1.100.1 / cargo 1.100.1 | pixi `default` env (`pixi.lock` frozen) | T1-T4 |
| Python | 3.12.16 | pixi `default` env (`pixi.lock` frozen) | T0/T2 stdlib gates/self-tests |
| C compiler / gcov | gcc 9.4.0 / gcov 9.4.0 | host toolchain; C99/C89 flags per RTE CMake (`-std=c89 -pedantic -Wall -Wextra -Werror`) | T1-T3 C build/coverage |
| CMake | 4.5.1 | host toolchain; RTE `cmake_minimum_required(3.16)` | T1-T3 C build/ctest |
| strace | 5.5 | host toolchain; Linux network-syscall audit for hermetic runner | T3 hermetic |
| GNU timeout | 8.30 | host coreutils; `timeout -k 5 <seconds>` | T3 hermetic |
| bindgen-cli | 0.73.x | pixi `ffi-spike` env (`pixi.lock` frozen; P1-2 idempotence) | T2 |
| cargo-llvm-cov | 0.6.16 | `VERIFY_CARGO_LLVM_COV_VERSION` in `tool-matrix.env`; provisioned in pinned env before T3 job | T3/T4 Rust coverage |
| cargo-fuzz | 0.13.1 | `VERIFY_CARGO_FUZZ_VERSION`; provisioned in pinned nightly job | T3 smoke/T4 long fuzz |
| cargo-mutants | 25.3.1 | `VERIFY_CARGO_MUTANTS_VERSION`; provisioned in nightly job | T4 mutation/sabotage |
| cppcheck | 2.16.0 | `VERIFY_CPPCHECK_VERSION`; provisioned in pinned env | T3 C static analysis |
| clang-tidy | 18.1.8 | `VERIFY_CLANG_TIDY_VERSION`; ffi-spike clang major 18 in `pixi.lock` | T3 C static analysis |
| Miri | pinned Rust nightly (nightly-2026-12-01) | pinned rustup/pixi nightly toolchain recorded with per-job lock; fail visible until provisioned | T3 eligible Rust tests |
| Renode/steel target | kit archive pinned by E0-5/G3-2 | E0-5 lockstep/tool pin; G3-2/G3-3 own execution | T4 (NA for E0-7 execution) |

Unprovisioned T3/T4 tools are not silently skipped: their commands are required for the
owning slices, and `scripts/run-nightly-heavy.sh` fails visibly when a tool is missing.

## 3. Tier commands, skip/fail behavior and sabotage proof

All commands use a unique temp/run directory with redirected output (PIT-9/27):

```bash
RUN_DIR="$(mktemp -d)"; trap 'rm -rf "$RUN_DIR"' EXIT
```

| Tier | Exact commands/flags | Skip/fail behavior | Evidence and red/green proof |
|---|---|---|---|
| T0 hygiene/gates (every commit) | `git diff --check`; `bash scripts/gate-i18n.sh`; `bash scripts/gate-memory-digest.sh`; `bash scripts/gate-ruling-evidence.sh`; `bash scripts/gate-doc-recon.sh`; `bash scripts/gate-traceability.sh`; `bash scripts/gate-contract-sync.sh`; `bash scripts/gate-selftest.sh`; `bash scripts/gate-verification-baseline.sh`; `bash scripts/gate-scheduling-contract.sh` (P1-3); `bash scripts/check.sh --strict`; commit-shape check | Missing required file/anchor/leg, zero-test leg, skip on required leg = FAIL; optional whitelist only `provenance` until E0-13, recorded and never `ok` | `gate-selftest.sh` 68 C0 checks; traceability 16 checks; contract-sync 25 checks; verification-baseline C0 mutations + hermetic self-test; each gate's planted negative observed red then green |
| T1 unit/static (every code slice) | `pixi run cargo check --workspace`; `pixi run cargo test --workspace > "$RUN_DIR/opendiads-test.txt" 2>&1` then inspect redirected file; `pixi run cargo test -p <crate> <test>`; `pixi run cargo clippy --workspace --all-targets -- -D warnings`; `pixi run rustfmt --edition 2024 <changed.rs> --check` if touched; RTE legacy v1 baseline `(cd 3rdparty/OpenDIADS-RTE && bash check.sh)` until E0-5 extended harness | Missing cargo/toolchain = required-leg skip/fail per D235; zero collected tests = FAIL; no unwrap/debug prints in production | Redirected test log with suite/test counts; clippy/check logs; RTE check output |
| T2 contract/golden/differential | `bash scripts/gate-contract-sync.sh`; bindgen idempotence `pixi run -e ffi-spike bindgen ...` via existing p2-2 leg; header/vendored/bindings projection checks; C core vs Rust `Interp` differential tests (`pixi run cargo test -p opendiads-sim --test cross_check`); C/Rust loader parity; golden C tests; 32/64-bit layout assertions; named negative fixtures | Contract mutation/drift = FAIL; golden/differential mismatch = FAIL; missing fixture/corpus = FAIL | Contract-sync C0 mutations (25 checks); golden/differential test names; layout matrix and negative red logs in slice records |
| T3 sanitizers/static/32-bit/fuzz-smoke/hermetic/artifacts/coverage (per-change per D247) | ASan+UBSan C: `cmake -S 3rdparty/OpenDIADS-RTE -B "$RUN_DIR/rte-asan" -DCMAKE_C_FLAGS="-fsanitize=address,undefined -fno-sanitize-recover=all -fno-omit-frame-pointer -O1 -g" -DCMAKE_EXE_LINKER_FLAGS="-fsanitize=address,undefined"`; `cmake --build "$RUN_DIR/rte-asan"`; `ctest --test-dir "$RUN_DIR/rte-asan" --output-on-failure`; C static analysis `cppcheck`/`clang-tidy` pinned versions; eligible Rust Miri `pixi run cargo +nightly miri test -p <crate> <test>` with documented exclusion list; 32-bit Rust `pixi run cargo test --target i686-unknown-linux-gnu -p <crate>` and C `-m32` ASan build/ctest where multilib exists; fuzz-smoke `pixi run cargo test -p <crate> --test fuzz_smoke` or bounded `cargo fuzz run <target> -- -runs=1000 -max_total_time=30` with seed recorded; hermetic `bash scripts/run-hermetic.sh -- <command>`; coverage `gcov` / `pixi run cargo llvm-cov --workspace --json --output-path "$RUN_DIR/coverage.json"`; JUnit/artifact upload | Missing sanitizer/static/Miri/32-bit/fuzz tool = visible FAIL for the required slice (no skip-as-ok); ASan/UBSan finding = FAIL; network/HOME/temp leak in hermetic runner = FAIL; coverage regression without judged rationale = FAIL review | Sanitizer/static logs; hermetic negative probes; fuzz seed/corpus + regression; gcov/llvm-cov JSON; artifacts uploaded in `gate-artifacts/`; slice records name red/green sabotage proof |
| T4 nightly/release heavy tier (nightly and pre-release) | `bash scripts/run-nightly-heavy.sh` (invoked by `.github/workflows/nightly.yml` and G3-3 jobs): long fuzz/property campaigns, `cargo mutants`/C sabotage, Renode/steel HIL and supervisor fault injection (G3-2/G3-1), NFR target soak/measurements (G3-1), expanded OS/compiler/platform matrix, coverage ratchet report | Missing required T4 tool = FAIL (visible, never skip ok); nightly failure blocks production release with no waiver (D253); R1-7 preview is separate labeled non-production channel | Nightly job link/artifact; D230 ledger evidence; G3-3 owns campaign execution; E0-7 provisions the skeleton and tool check |
| T5 release only (separate approval) | D249 release checklist, SBOM/signing/provenance/checksums, SemVer/CHANGELOG, D228 license/attribution, D227/D250 public status/docs, D231 cleanup, packaging/install/export | NA for E0-7; requires separate explicit publication approval (D252/D253) and R1-5/R1-6 gates | R1-5 preflight + R1-6 production approval record; R1-7 preview cannot satisfy production T5 |

Red/green sabotage proof: every new gate/check is observed red on a planted failure before it
is trusted (C0). E0-7 records these proofs: contract/verification C0 mutations observed red
then green; hermetic probes detect HOME/temp/network leaks and cleanup on panic; a missing
nightly tool exits nonzero with a named error; the strict gate self-test keeps 68 checks.

## 4. Hermetic runner contract

`bash scripts/run-hermetic.sh -- <command...>` is the single hermetic wrapper for T3/slice
claims:

- Creates a unique temporary sandbox (`mktemp -d`) and fresh `HOME`, `TMPDIR`/`TMP`/`TEMP`,
  `XDG_*` directories inside it; never inherits the caller's HOME/temp paths.
- Enables `strace -f -qq -e trace=network -o <sandbox>/net.strace` syscall audit; any
  `socket`, `connect`, `bind`, `listen`, `accept`, `sendto`, `recvfrom`, `sendmsg`, `recvmsg`,
  `setsockopt`, `getsockopt`, `getsockname` or `getpeername` syscall fails the run (exit 97)
  even if the command exited 0. It also sets proxy variables to `http://127.0.0.1:9` and
  empty `no_proxy` as defense-in-depth. `strace`/`timeout` missing = fail closed (exit 125).
- Injects a fixed clock: `SOURCE_DATE_EPOCH=1700000000`, `OPENDIADS_TEST_CLOCK=1700000000`,
  `TZ=UTC`; tests must use the injected clock and never busy-spin on real wall time.
- Applies `timeout -k 5 <seconds> <command>` (default 300s, `OPENDIADS_HERMETIC_TIMEOUT`)
  and `trap cleanup EXIT` plus INT/TERM handlers, so sandbox cleanup runs on success, exit 7,
  signal, timeout or panic/abort; child exit code (or timeout/network-failure code) is returned.
- Scope/limitation: Linux/POSIX with `strace` and GNU coreutils available; macOS/Windows need
  an equivalent pinned sandbox backend before hermetic claims there. A missing backend fails
  visibly, never silently.

C0 proof lives in `scripts/hermetic-selftest.sh` and runs inside
`gate-verification-baseline.sh`: probes assert unique HOME/TMPDIR, fixed clock env, writable
isolation, cleanup after normal/panic exit, timeout cleanup, and network-syscall detection
(a probe making a local TCP connect is rejected with exit 97 and no sandbox left behind).

## 5. Deterministic and fault-injection harness contract

Reusable by E0-7/C1-1/C1-2/C1-5/C1-13/C1-14/C1-15/C1-16/C1-17/C1-19/D1-1/D2-6/D2-7:

- Seam hook points: atomic load/store/RMW/memory-barrier/thread-switch/critical-section
  injection, deterministic step/barrier control and virtual clock; seeded replay with the
  seed recorded in slice evidence; fixed iteration/repeat counts and timeout budgets per test
  class.
- Fault injection: heartbeat/timeout/loss, clock reset, memory exhaustion, disk-full/fsync
  failure, power/brown-out/reset, corrupted images/frames and OTA interruption; each fault has
  a named test and expected fail-closed/safe-output result.
- Shared-cooperative 4b tests add owner/barrier/lease trace seeds and no-TLS/sibling-isolation
  negatives; thread scheduling is deterministic under the injected clock/barrier.
- Threaded C concurrency tests run under ASan+UBSan and either TSan/helgrind or a documented
  exclusion/runtime limitation (section 8); flaky tests are quarantined with an issue/ruling
  and never silently green (capture before touching timing tests, PIT-32).
- Every hermetic claim cites `bash scripts/run-hermetic.sh -- <command>`.

## 6. Coverage baseline and ratchet policy

Coverage is judged, not a blind universal percentage target (D247). The v1 C core baseline
was measured on 2026-12-17 with the pinned command:

```bash
RUN_DIR="$(mktemp -d)"; trap 'rm -rf "$RUN_DIR"' EXIT
cmake -S 3rdparty/OpenDIADS-RTE -B "$RUN_DIR/build" \
  -DCMAKE_C_FLAGS="--coverage -O0 -g" -DCMAKE_EXE_LINKER_FLAGS="--coverage"
cmake --build "$RUN_DIR/build"
ctest --test-dir "$RUN_DIR/build" --output-on-failure
# gcov over build/CMakeFiles/opendiads_rte.dir/src/<file>.gcda
```

Observed baseline: 8/8 C tests passed; total line coverage **70.65% (195/276 executable
lines)** across `src/*.c`: `vm.c` 73.63% of 182 lines, `sched.c` 50.00% of 34 lines,
`hal.c` 0.00% of 14 lines, `ring.c` 95.65% of 46 lines. This is a v1 baseline for ratchet
tracking, not a v2 acceptance claim; `hal.c` is exercised outside the default test suite and
is recorded honestly as 0%.

Ratchet/threshold policy:

- Record per-file/region/line/branch/function coverage (MC/DC where supported for
  safety-relevant code) per slice with the pinned command; reports stay in CI artifacts.
- Overall/per-file coverage must not decrease without a review justification in the slice
  record; new/changed critical paths (loader/parser/error paths, safety-stop/force/debug/
  update/security paths) must have direct tests or a documented unreachable/owed judgement.
- Coverage supplements (never replaces) tests, differential, sanitizer, fuzz/property,
  mutation/sabotage and hermetic evidence; a bare percentage is not coverage evidence.
- Production safety/security certification-grade coverage remains separate and out of scope.

## 7. Fuzz-smoke and property harness conventions

- Every parser/format (ST, project/sim/platform/deployment YAML, hex/bytecode/image,
  JSON/DAP, CSV, future config/network parsers) ships a bounded fuzz-smoke/property target
  before acceptance: Rust property tests via `proptest` in `pixi run cargo test -p <crate>
  --test fuzz_smoke` (deterministic seed/iterations, default bounded runs <= 1000/30s) and/or
  a pinned `cargo-fuzz` target (`cargo fuzz run <target> -- -runs=1000`) with persistent
  corpus under `crates/<crate>/fuzz/corpus/<target>/` and named seeds checked in.
- Properties: no panic/OOM, bounded resource use, invalid input rejected before
  execution/allocation, round-trip where applicable, C/Rust loader parity, and deterministic
  output/log ordering. Every discovered bug becomes a fixed regression case and corpus entry.
- Fuzz-smoke/property output records seed, target/crate, iterations, duration, corpus path and
  exit status; missing target/corpus/tool is a visible FAIL, not success. Nightly runs long
  campaigns with the same seeds/corpus (T4/G3-3).

## 8. TSan/helgrind decision

- The committed v1 C89 core (`3rdparty/OpenDIADS-RTE/src/{vm,sched,hal,ring}.c`) is
  single-threaded and has no pthread/concurrency target; TSan/helgrind is therefore a
  **documented exclusion** for the v1 baseline (rationale: no shared-memory concurrency to
  instrument; adding TSan flags to single-threaded tests would produce no signal).
- When host/scheduler concurrency lands (P1-2 host threads, C1-1 seam/atomics, C1-15/C1-17/
  C1-19 OS/multi-VM/preemptive ports), threaded C concurrency tests MUST run under TSan
  (`-fsanitize=thread -fno-omit-frame-pointer -O1 -g` with clang/gcc supporting TSan) or, when
  TSan cannot instrument a port/runtime combination, under helgrind with the documented
  exclusion and runtime limitation in this document and the slice record. TSan/helgrind
  failures block acceptance; sanitizer coverage is not waived by passing functional tests.

## 9. Nightly/T4 job skeleton

- `.github/workflows/nightly.yml` runs on `schedule` (`cron: "0 3 * * *"`) and
  `workflow_dispatch`, provisions pinned pixi from `scripts/tool-matrix.env`/pixi.lock, and
  runs `bash scripts/run-nightly-heavy.sh`.
- `scripts/run-nightly-heavy.sh` checks required heavy tools (`cargo-mutants`, `cargo-llvm-cov`,
  `cppcheck`, `clang-tidy`) and fails visibly with `FAIL nightly-heavy: missing required tool`
  when any is absent (no skip-as-ok). `--check-tools` provides the provisioning predicate used
  by the verification-baseline gate. When provisioned, its skeleton runs long fuzz/property
  campaigns, mutation/sabotage, coverage ratchet report and platform/matrix jobs; G3-3 owns
  campaign execution and G3-1/G3-2 own NFR/HIL/steel evidence.
- Missing tool/job provisioning is a visible failure; T4 evidence is required for production
  release with no waiver (D253). E0-7 provisions the skeleton/tool gate only; it does not
  execute heavy campaigns (none are required for documentation-only slices).

## 10. Evidence, rollback and owed work

- `scripts/gate-verification-baseline.sh` validates this document, the threat model, hermetic
  runner/self-test, nightly skeleton and tool-matrix pins, and runs C0 mutations
  (`tests/gates/fixtures/verification-baseline/cases.json`) plus the hermetic self-test.
- E0-7 task-card evidence: verification-baseline self-test checks; hermetic self-test probes;
  nightly `--check-tools` red on this unprovisioned host; coverage baseline above.
- Rollback: revert `docs/security/threat-model.md`, `docs/plans/v2-runtime/VERIFICATION.md`,
  hermetic/nightly scripts, workflow, verification-baseline checker/gate/fixtures and doc/ledger
  updates; existing gate baseline and tool matrix entries remain; slice row back to owed.
- Owed with explicit approval: T3/T4 tool provisioning in CI/nightly, parser fuzz/property
  targets/tests (B0-2/B0-3/P1-2/C1-*/G1-*), G3-3 long campaigns, G3-1/G3-2 NFR/HIL/steel
  evidence, and platform-specific hermetic backends beyond Linux/strace.
