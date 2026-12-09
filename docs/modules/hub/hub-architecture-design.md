# Hub Platform Architecture Design

**Date**: 2026-07-24 | **Source**: `robotics-architecture-design.md (internal archive, not public, executable intent see decisions.md D77-D91)` §38-§41
**Basis**: AUDEBase (microkernel + plugin hot-swap platform)

## Overview

Hub is the unified management hub of OpenDIADS, built on the AUDEBase platform. Through the plugin architecture it supports three deployment roles: Field, Cloud, and Standalone.

AUDEBase provides the microkernel + plugin hot-swap + Schema low-code + ACL + Dashboard foundational capabilities. Hub plugins implement OpenDIADS-specific features such as fleet-manager, opcua-gateway, and edge-connector.

## Three Roles

| | Field Role | Cloud Role | Standalone |
|------|:---:|:---:|:---:|
| Deployment location | Factory floor | Cloud | Single machine |
| Core plugin | fleet-manager(local), opcua-gateway | fleet-manager(global), data-lake, analytics | Both merged |
| Hierarchy | Aggregates upward to Cloud Hub | Aggregates downward to Field Hub | No hierarchy |

## Hub Plugin Inventory

- **fleet-manager**: multi-machine scheduling, traffic control, charging scheduling (FBD programmable)
- **dashboard**: real-time monitoring, trend graphs, alarm panel
- **schema-engine**: low-code data model (quality inspection records, device ledgers)
- **opcua-gateway**: OPC 40501 AGV standard information model
- **edge-connector**: Agent ↔ Hub Zenoh communication hub
- **alerts**: ISA-18.2 alarm engine
- **studio-web**: Web IDE
- **user-management**: user and permission management
- **ota-publisher** (Cloud role): rolling upgrade (Monaco + WASM compiler)
- **data-lake**: long-term time-series storage (Cloud role)
- **analytics**: global analysis (Cloud role)
- **ota-publisher**: rolling upgrade management (Cloud role)

## Relationship with AUDEBase

- Hub = AUDEBase + OpenDIADS plugin set
- AUDEBase handles: plugin lifecycle, authentication/authorization, data modeling, UI framework
- Hub plugins handle: industrial scheduling, OPC UA gateway, Agent communication, real-time monitoring

## Hierarchy Aggregation

Global Hub(Cloud) → edge-connector → Regional Hub(Field) → Agent → Runtime. Depth unlimited.

## References

- Architecture spec: §38 Studio's extensibility toward Hub, §39 cross-repository orchestration, §41 unified platform
- Decision: D81 Hub naming
- AUDEBase: adjacent repository `AUDEBase/`

## Cross-References
- Agent: `docs/modules/agent/agent-architecture-design.md` — Hub manages Agent through Zenoh
- Studio: `docs/modules/studio/project-organization-design.md` — hubs configuration in fleet.toml
- Architecture spec: §41 Hub unified platform, §38 Studio's extensibility toward Hub
