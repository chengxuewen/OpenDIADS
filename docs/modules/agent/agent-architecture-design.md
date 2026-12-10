# Agent Architecture Design

> Provenance: reference-port from the donor corpus (see `PROVENANCE.md`); donor design, not an OpenDIADS ruling surface.


**Date**: 2026-07-24 | **Source**: historical reference corpus, sections 3 and 32

## Overview

Agent is the vehicle-side management agent (formerly Supervisor). It runs on every device, managing the Runtime lifecycle, container orchestration, Field connectivity, MCAP recording and OTA upgrades.

The Agent / Runtime separation is mandatory for industrial safety — Agent runs at non-RT priority, Runtime runs SCHED_FIFO hard real-time. No Agent failure affects the Runtime's motor control.

## supervision tree

```toml
# supervisor.toml — Agent configuration
[agent]
node_id = "AGV-01"

[[components]]
id = "runtime"
type = "process"
binary = "/opt/opendiads/bin/opendiads-runtime"
restart = { max_retries = 3, backoff_ms = [100, 500, 2000] }

[[components]]
id = "ros2-bridge"
type = "container"
image = "ghcr.io/opendiads/ros2-bridge:humble"
restart = { max_retries = 3, backoff_ms = [1000, 2000] }
```

## Crash Backoff

1st crash → 100ms → restart → crashes again → 2nd → 500ms → restart → crashes again → 3rd → 2000ms → restart → crashes again → max_retries limit reached → Dead → notify Hub.

After a dependent party restarts, the depended-on party does not trigger a cascading restart; it waits for automatic reconnection.

## Health Check

- Process: periodic RPC ping (500ms timeout)
- Container: podman healthcheck run
- Remote: Zenoh queryable heartbeat

## Deployment Modes

| Mode | Studio | Agent | Runtime | Panel | Purpose |
|------|:---:|:---:|:---:|:---:|------|
| A: Development | ✅ | ✅ | ✅ | ✅ | Engineer station |
| B: Operation | ❌ | ✅ | ✅ | ✅ | Operator station |
| C: Thin client | ❌ | ❌ | ❌ | ✅ | Mobile tablet |
| D: Debug | ❌ | ✅ | ✅(Sim) | ✅ | On-site commissioning |
| E: Deployment | ❌ | ✅ | ✅ | ❌ | Headless device |

## Platform Adaptation

Platform tiers below use the historical reference vocabulary. The current platform
matrix is the D24 five-platform form (bare-metal, FreeRTOS, Linux, Windows, macOS).

| Platform | Agent capability |
|------|------|
| P1 PC-GUI | Full |
| P2 PC-HDL | Full |
| P3 SBC | Lightweight (no containers) |
| P4/P5 MCU | No Agent (managed by PC) |

## References

- Architecture spec: §3 opendiads-supervisor, §32 deployment forms, §31 platform adaptation
- Decision: the Agent naming (historical reference id; the local ledger is D1-D47)

## Cross References
- Hub platform: `docs/modules/hub/hub-architecture-design.md` — Agent connects to Hub (Field role) via Zenoh
- Engineering project: `docs/modules/studio/project-organization-design.md` — agents configuration in fleet.toml
- Architecture spec: §3 Agent architecture, §32 deployment modes, §48 M1.0 implementation