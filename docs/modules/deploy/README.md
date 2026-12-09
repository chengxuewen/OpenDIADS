# L4 — Deploy

> Status: not started. Package L3 into an environment; same L3, two resource tiers.
>
> This page states what is **ruled**, what is **missing**, and what unlocks each gap.

## What is ruled

| Item | Ruling | Source |
|---|---|---|
| Two tiers exist: L4a Linux/edge full runtime, L4b MCU/RTOS minimal runtime | yes | architecture.md overview, roadmap §6 |
| The same bytecode runs on both; L4 does not change L3 semantics | yes | architecture.md overview |
| "One program. Simulator and steel." holds only if one VM runs both | risk noted | roadmap §8 |
| L4b may degrade to a protocol bridge rather than run full programs | **open** question 4 | roadmap §9 |
| Cross-target golden (x86 vs STM32) is Phase 2, needs hardware or QEMU | R-5 | decisions D2 |

## What is missing, and what unlocks it

| Gap | Blocking? | Unlocked by |
|---|---|---|
| Whether L4b runs full control programs or is acquire-and-report only | **decides whether L4b exists at all** | roadmap §9 open question 4 |
| Packaging form for L4a (process layout, init system, config file shape) | no | a small ruling at P1 exit |
| The reduced-form capability-degradation list and who maintains it | no | lean: generate from the L3 capability table, do not hand-write |
| Smoke-test contract ("both tiers run hello, outputs match") | no | `deploy/smoke.sh` when P2 starts |

The L4b question is the important one: if the MCU only acquires and reports, then L4b is a
**protocol bridge to a peer runtime**, not a runtime tier — and that changes the module's
whole shape. That is why the page does not pretend to describe L4b yet.

## Dependencies

`runtime` (the artifact being packaged), `host` (optional extensions).

## Not responsibilities

- No change to L3 semantics.
- No second runtime implementation.
- No target-specific forks of the VM: a port is a build configuration, never a source fork
  (the donor's "port = include shim" lesson, see `reference/qpc.md`).

## Acceptance (when it exists)

```
./deploy/smoke.sh
# both tiers run hello; assert outputs match
# cross-target: same .hex -> identical output on x86 and the MCU target (Phase 2)
```

## Open questions

1. L4b: acquire-and-report only (D6). L4b is a protocol bridge, not a runtime tier.
2. Packaging/config form for L4a: single process + config file (D7).
3. Who owns the degradation list: generated from L3 (D8).