# Engineering Project Organization Design

> Provenance: reference-port from the donor corpus (see `PROVENANCE.md`); donor design, not an OpenDIADS ruling surface.


**Date**: 2026-07-24 | **Source**: historical reference corpus, sections 18, 21

## Overview

An OpenDIADS project adopts a three-level composable model: Device → Cell → Factory. Each level can be developed, versioned, and deployed independently.

## Three-Level Model

| | Device Project | Cell Project | Factory Project |
|------|:---:|:---:|:---:|
| Scope | one device model | a group of collaborating devices + Hub | the whole factory + Cloud |
| Example | AGV differential chassis | AGV + robotic arm + conveyor | the entire workshop |

## Three-Layer Inheritance

Template (immutable upstream) → Project (device model differences) → Deployment (parameters unique to each device: PID calibration, serial number)

## fleet.toml

```toml
[project]
name = "factory-line-1"

[[agents]]
id = "agv-01"
type = "agv-diffdrive"
modules = ["runtime", "safety-zone", "recorder"]

[[hubs]]
id = "station-a"
modules = ["fleet-manager", "opcua-gateway"]

[cloud]
modules = ["dashboard", "data-lake"]
```

## Studio Context Switching

Context Bar: `[Factory: line-1 ▼] > [Cell: loading ▼] > [Device: agv-01 ▼]`

The Signal Browser, FBD editor, and Deploy targets are automatically filtered by context.

## Locking and Extension Points

Vendors can declare `extensions` and `locked` regions; customers can only modify content within the extension points. See §22 project locking design.

## Cross-References
- Agent: `docs/modules/agent/agent-architecture-design.md`
- Hub: `docs/modules/hub/hub-architecture-design.md`

> This document describes the **deployment topology** (Device/Cell/Factory). For source-level project organization see `iec-project-organization.md` (D114, Cargo model for IEC).
- Architecture spec: §18 engineering project organization, §21 three-level project model
