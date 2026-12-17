# Agent — L5 Host Extension

> Ruling sync (D227-D251): D243 scopes the ported agent page as non-normative donor reference;
> D191/D207/D239/D240/D241/D242 apply to agent privileged actions, key/session auth, safe-stop
> priority, privacy/secure endpoints and untrusted input; D244 keeps protocol adapters
> host/L5; D246/D247/D251 set NFR/verification/slice obligations. Implementation owed.

> Status: reference ported. The control-plane supervisor over the runtime.

## Documents

| File | Source | What it covers |
|---|---|---|
| [`agent-architecture-design.md`](agent-architecture-design.md) | reference `agent/agent-architecture-design.md` | Supervision tree, crash backoff, health checks, deployment modes |

Full translation of the reference design doc (brand normalised to OpenDIADS).

## Our ruling

The agent is a control-plane supervisor over the runtime (D14). Runtime is the data plane;
agent owns lifecycle, configuration, health. It enters through the runtime capability table,
never by reaching into internals.

## Dependencies

`runtime` — the public capability interface only.