# Alarm Management Design (ISA-18.2)

> Provenance: reference-port from the donor corpus (see `PROVENANCE.md`); donor design, not an OpenDIADS ruling surface.


**Date**: 2026-07-24 | **Source**: `robotics-architecture-design.md (internal archive not published; executable intent see decisions.md D77-D91)` §26

## Overview

Follows the ISA-18.2 industrial alarm management standard. An alarm requires an operator response (distinct from an event).

## Alarm Lifecycle

Normal → Active (unacknowledged) → Acknowledged (acknowledged) → Return to normal → Cleared

## Alarm Types

HI_HI / HI / LO / LO_LO / DEV — five standard types.

Attributes: signal, limit, deadband (anti-chatter), on_delay, off_delay, priority, message, consequence, corrective_action.

## Priority and Rate Limiting

| Priority | Rate | Color | Response Time |
|----------|:---:|:---:|:---:|
| CRITICAL | <5/min | 🔴 | <1min |
| HIGH | <10/min | 🟠 | <5min |
| MEDIUM | <20/min | 🟡 | <15min |
| LOW | <50/min | 🔵 | <60min |

ISA-18.2 requires an operator to receive no more than 150 alarms per hour.

## Standard Alarm FBs

`Alarm_HI_HI`, `Alarm_HI`, `Alarm_LO`, `Alarm_LO_LO`, `Alarm_DEV` — can be dragged directly into FBD.

## Suppression and Shelving

When a device stops, subordinate alarms are suppressed automatically. An operator may temporarily shelve a known alarm (auto-restored), recorded in the audit log.

## M1 Printer Alarms

Temperature too high (CRITICAL), door open (HIGH), resin low (MEDIUM), print complete (LOW).

## Alarm Panel

- Active alarm list + detail panel (real-time)
- Alarm flood detection (>10/min auto-alarm)
- Alarm archiving to long-term storage
- ISA-18.2 compliance report (alarm frequency TOP10, operator response time, flood detection)
