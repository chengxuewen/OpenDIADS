# Agent — L5 Host Extension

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