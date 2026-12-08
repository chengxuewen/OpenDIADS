---
name: observability-and-instrumentation
description: "Instrument with useful logs, metrics, and traces: structured fields, RED metrics, spans across boundaries, symptom-based alerts, low-cardinality labels. Use when adding or reviewing runtime visibility."
---

# observability-and-instrumentation — Signals That Answer Questions

> Instrument for the question an operator will ask, not for volume.

## Rules

- **Structured fields** (key=value / JSON), never free-form string soup.
- **RED metrics** (Rate, Errors, Duration) per boundary; low cardinality labels only.
- **Spans** across each crossing (crate boundary, FFI, network) so a slow hop is attributable.
- **Alerts on symptoms** a user feels (latency, error rate), not on internal counters.
- No PII / secrets in logs; redact at the boundary.

## Procedure

1. Name the question the signal must answer.
2. Add the minimum field/metric/span that answers it.
3. Verify the signal fires once in a real run (positive control), not only in unit tests.

## Hand-off

- Tuning a hot path -> `performance-optimization`.
- One failure -> `debugging-and-error-recovery`.