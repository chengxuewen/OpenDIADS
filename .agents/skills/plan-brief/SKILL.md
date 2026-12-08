---
name: plan-brief
description: "Compress one plan document into a browsable brief: status card, condensed ruling ledger, ASCII task graph, acceptance progress, and every open item kept verbatim. Use when a plan is long and needs a one-screen orientation."
---

# plan-brief — One Screen Over a Long Plan

> The PLAN stays the source of truth; the brief is a navigation aid, never a replacement.

## Contents (fixed order)

1. **Status card**: status, date, supersedes/successor, recovery anchor.
2. **Ruling ledger**: condensed (id | decision | status).
3. **Task graph** (ASCII) with dependencies.
4. **Acceptance progress**: done / total per task.
5. **Open items**: verbatim, never summarized away.

## Rules

- Never drop an open item; if space is tight, point to the PLAN section.
- Numbers (ids, counts) must match the PLAN exactly.

## Hand-off

- Auditing the plan -> `doc-audit`.
- Scanning the repo -> `repo-audit`.