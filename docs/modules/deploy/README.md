# L4 — Deploy

> Status: not started.
> Package L3 into an environment. Same L3, two resource tiers.

## What it is

The delivery form. It wraps the runtime into runnable artifacts for two tiers:
a full local form and a reduced low-resource form.

## Responsibilities

- Full form: local process, full capability set.
- Reduced form: resource-constrained environment, capabilities degraded to a
  protocol shim.
- Packaging, launch scripts, health checks, and smoke tests.

## Not responsibilities

- No change to L3 semantics.
- No introduction of a second runtime implementation.

## Dependencies

`runtime` (artifact), `host` (optional extensions).

## Status

Not started. P2.

## Acceptance

```
./deploy/smoke.sh
both tiers run hello; assert outputs match
```

## Open questions

Who maintains the reduced-form capability-degradation list (lean: generated
from the L3 capability table, not hand-written).