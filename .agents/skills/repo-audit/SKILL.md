---
name: repo-audit
description: "Whole-repo engineering audit across domains (skills, rules, MCP, scripts, docs, tests, structure, naming, agents/teams) plus a governance inventory, producing a ranked finding ledger. Use when the user asks for a repo audit, a whole-repo review, or to find drift/bloat."
---

# repo-audit — Whole-Repo Engineering Audit

> One sweep, a ranked verdict per domain. Audits propose; they never execute or schedule.

## Domains

skills, rules, MCP, scripts, docs, tests, structure, naming, agents/teams, memory, gates.

## Procedure

1. Establish a baseline (commit, gate result) before reading.
2. Sweep each domain with evidence (`file:line`), not impressions.
3. Rank findings by severity; each carries one reproducible check.
4. Emit a finding ledger: domain | finding | severity | evidence | suggested fix.
5. Do not fix in this pass -- the ledger is the output; fixes are separate ruled batches.

## Anti-patterns

- Reporting a "0 issues" verdict without a positive control (prove the scan ran).
- Listing style nits as CRITICAL.

## Hand-off

- Doc consistency subset -> `doc-audit`.
- One plan/decision review -> `expert-panel-review`.
- Security depth -> `security-hardening`.