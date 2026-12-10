# Recipe Management Design

> Provenance: reference-port from the donor corpus (see `PROVENANCE.md`); donor design, not an OpenDIADS ruling surface.


**Date**: 2026-07-24 | **Source**: `robotics-architecture-design.md (internal archive not published; executable intent see decisions.md D77-D91)` §25

## Overview

A recipe is a parameter set mapped to HAL signals. TOML format, versioned, managed by an approval flow.

## Recipe Structure

```toml
[recipe]
name = "standard-batch"
version = "2.1"
status = "approved"       # draft → review → approved → active → archived

[params]
mixer.speed = 1200
heater.setpoint = 185.0

[signals]                 # parameter → HAL signal mapping
"mixer.speed" = "mixer.velocity_setpoint"

[validation]              # parameter range validation
"mixer.speed" = { min = 500, max = 3000 }
```

## FBD Integration

Standard `RecipeLoad` FB: select recipe name → trigger → parameters written to HAL signals. Supports busy/done/error states.

## Studio Recipe Manager

Tree view + version comparison + approval status. An activated recipe cannot be edited directly; a new version must be created. All changes recorded in the audit log.

## Lifecycle

draft → review → approved → active → archived

M1 printer scenario: standard-print.toml (standard print), fine-detail.toml (fine detail), fast-print.toml (fast print).
