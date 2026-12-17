# L4 — Deploy

> Ruling sync (D227-D251): D231 makes v2 the sole mainline and v1 an unsupported prototype
> reference; D234 adds core-owned lifecycle zeroing and host storage ownership; D237 coordinates
> main/RTE slices via the lockstep manifest; D242 treats deployment manifests/config/images as
> untrusted signed inputs with checked bounds/path confinement; D245 keeps the safety supervisor
> active through all updates/OTA; D246 adds per-target NFR profiles (storage wear/endurance,
> boot/update latency, availability) with evidence/admission gates; D247 adds verification
> tiers; D251 orders deploy slices after the walking skeleton. D204/D205/D208/D209/D211/D212
> rules remain; files/tooling/tests owed.

> Status: not started. Package L3 into an environment; the platform matrix (D24) is the
> tier vocabulary: core + per-platform shim + host persona, spanning bare-metal, FreeRTOS,
> Linux, Windows, macOS.
>
> This page states what is **ruled**, what is **missing**, and what unlocks each gap.

## What is ruled

| Item | Ruling | Source |
|---|---|---|
| Two tiers exist: L4a Linux/edge full runtime, L4b MCU/RTOS minimal runtime | yes | architecture.md overview, roadmap §6 |
| Platform matrix: freestanding core + compile-time shim + host persona (5 platforms) | yes | D24 |
| 61499 event routing on MCU is execution, not a management plane | yes | D25 |
| The same bytecode runs on both; L4 does not change L3 semantics | yes | architecture.md overview |
| "One program. Simulator and steel." holds only if one VM runs both | risk noted | roadmap §8 |
| L4b executes programs on the C89 VM; no 61499 management plane, no network, no hot update | yes | D17 (supersedes D6) |
| Cross-target golden (x86 vs STM32) is Phase 2, needs hardware or Renode CI (D39) | R-5 | decisions D2 |
| v2 deployment manifest is a separately signed artifact bound to exact image hash/version/epoch, verified through the D167 trust chain before applying declarations; unsigned only explicit non-production simulation (D204) | yes, owed | D204 |
| v2 anti-rollback uses an independent monotonic security version/floor in protected storage advanced only after trial health confirmation; rollback only in trial window (D205) | yes, owed | D205 |
| v2 warm update is host/L4a-orchestrated, layout/role-compatible only, with preallocated resources, image/version epoch, peak-RAM budget, D206 commit capability/fencing/write-ahead audit, automatic D209 preservation, incompatible fallback to stop+full reload (D199/D208/D209) | yes, owed | D199, D208, D209 |
| Real-output ports require the independent D211 hardware safety supervisor, protected D212 boot token/epoch/reset cause, D192 measured RAM budget, and D196/D203 target measurement/RTA evidence | yes, owed | D192, D196, D203, D211, D212 |

## What is missing, and what unlocks it

| Gap | Blocking? | Unlocked by |
|---|---|---|
| MCU memory budget per tier (VM + scheduler + HAL + N instance ctxs + D213 snapshot pool + FB/native/call-stack state) | **yes, before MCU code lands** | each port's measured fixed+per-item D192 RAM budget table; platform/deployment check before load/deploy, not a ~1KB guess (D163/D192/D223) |
| Packaging form for L4a (process layout, init system, config file shape) | no | a small ruling at P1 exit |
| The reduced-form capability-degradation list and who maintains it | no | lean: generate from the L3 capability table, do not hand-write |
| Smoke-test contract ("both tiers run hello, outputs match") | no | `deploy/smoke.sh` when P2 starts |

L4b is a real runtime tier, but a narrow one: it executes bytecode with the cycle scheduler and a
minimal HAL, and it deliberately carries no management plane, no network transport and no hot
update (D17). A program reaches it by flashing or by a local media swap, not by online deploy.
The 61499 management model therefore lives only in L4a; the MCU runs the same bytecode the
edge runtime does.

## Dependencies

`runtime` (the artifact being packaged), `host` (optional extensions).

## Not responsibilities

- No change to L3 semantics.
- No second runtime implementation.
- No target-specific forks of the VM: a port is a build configuration, never a source fork
  (the "port = include shim" lesson from the reference corpus, see `docs/reference/qpc.md`).

## Acceptance (when it exists)

```
./deploy/smoke.sh
# both tiers run hello; assert outputs match
# cross-target: same .hex -> identical output on x86 and the MCU target (Phase 2)
```

## Open questions

1. L4b: executes programs, no management/network/hot update (D17). A tier, not a bridge.
2. Packaging/config form for L4a: single process + config file (D7).
3. Who owns the degradation list: generated from L3 (D8).