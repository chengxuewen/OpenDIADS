# Agent + Hub — Source Analysis

> Status: source analysis of `.refinfo/weftik/docs/modules/agent/` (1 file, 70 lines) and
> `hub/` (1 file, 54 lines). Read directly; records the donor supervision/fleet layer,
> what OpenDIADS takes, and where we differ. Not a translation, not a product claim.

## 1. Agent — the supervision tree

The Agent (formerly Supervisor) runs on every device and manages runtime lifecycle, container
orchestration, field connection, MCAP recording, and OTA. The Agent/Runtime split is a
safety requirement: Agent runs at non-RT priority, Runtime at SCHED_FIFO hard real-time, so
an Agent failure cannot affect motor control.

### The supervision model

```toml
[agent]
node_id = "AGV-01"

[[components]]
id = "runtime"
type = "process"
binary = "/opt/weftik/bin/weftik-runtime"
restart = { max_retries = 3, backoff_ms = [100, 500, 2000] }
```

**Crash backoff**: 100ms -> 500ms -> 2000ms -> max_retries -> Dead -> notify Hub. A
dependent restarting does not cascade-restart its dependency; it waits for auto-reconnect.

**Health checks**: process = periodic RPC ping (500ms timeout); container = podman
healthcheck; remote = Zenoh queryable heartbeat.

**Deployment modes**: A dev (Studio+Agent+Runtime+Panel), B run (no Studio), C thin (Panel
only), D debug, E headless (no Panel).

**Platform tiers**: PC-GUI / PC-headless full; SBC lightweight (no containers); MCU has no
Agent (managed by a PC).

## 2. Hub — the fleet management platform

Hub is the unified management middle platform, built on AUDEBase (microkernel + plugin
hot-swap). It has three deployment roles: Field (factory floor), Cloud, Standalone.

| | Field | Cloud | Standalone |
|---|---|---|---|
| Core plugins | fleet-manager (local), opcua-gateway | fleet-manager (global), data-lake, analytics | both merged |
| Hierarchy | aggregates up to Cloud Hub | aggregates down from Field Hubs | none |

**Plugin list**: fleet-manager, dashboard, schema-engine, opcua-gateway, edge-connector,
alerts, studio-web, user-management, ota-publisher, data-lake, analytics.

**Hierarchy**: Global Hub (Cloud) -> edge-connector -> Regional Hub (Field) -> Agent ->
Runtime, unbounded depth.

## 3. What OpenDIADS takes

| Concept | Take it? | Note |
|---|---|---|
| Agent as control-plane supervisor over a data-plane runtime | **yes** — this is D14 | the donor validates D14's shape |
| Crash backoff + restart budget | yes (P3) | not needed until there is a multi-process runtime |
| Agent/Runtime priority split (non-RT vs SCHED_FIFO) | yes (P3) | a safety property, same as our RT-path rule |
| Health check: RPC ping / container / Zenoh heartbeat | yes (P3) | needs a distributed deployment |
| Hub / AUDEBase / fleet management / OPC UA gateway | **no** | P3 distributed track (F-3 defers it) |

## 4. Why this stays out of Phase 1

Both Agent and Hub exist to manage a **multi-device, multi-process fleet**. Our Phase-1
shape is a single VM executable (D3: single-threaded) with no subprocess, no container, no
network. Agent/Hub have nothing to supervise yet.

The right move is to record the shape (control-plane vs data-plane split) and build neither.
D14 already ruled the shape; this doc is the corroborating evidence.

## 5. Source

`.refinfo/weftik/docs/modules/agent/agent-architecture-design.md` (70 lines);
`.refinfo/weftik/docs/modules/hub/hub-architecture-design.md` (54 lines), 2026-07-24.
Read-only donor under `.refinfo/`.