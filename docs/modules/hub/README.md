# Hub — L5 Fleet Platform (P3)

> Ruling sync (D227-D251): D243 scopes this ported page as non-normative donor reference;
> distributed/fleet capability remains deferred under F-3; D244 host/L5 standards adapters and
> D251 slice ordering leave hub outside the walking skeleton; implementation owed.

> Status: reference ported, deferred to P3 (F-3). The fleet management middle platform.

## Documents

| File | Source | What it covers |
|---|---|---|
| [`hub-architecture-design.md`](hub-architecture-design.md) | reference `hub/hub-architecture-design.md` | Field / Cloud / Standalone roles, plugin list, hierarchy aggregation |

Full translation of the reference design doc (brand normalised to OpenDIADS).

## Why deferred

Hub manages a multi-device fleet. Our Phase-1 shape is a single VM executable with no
subprocess, container, or network — nothing for Hub to manage yet. F-3 defers the
distributed track.

## Dependencies

`agent` (P3), `runtime` (P3).