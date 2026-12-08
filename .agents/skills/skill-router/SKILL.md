---
name: skill-router
description: "Analyze user intent and recommend a skill list. Auto-activates when intent is ambiguous or several skills compete. Use when the user asks which approach fits, or the request mixes implement/fix/design/audit."
---

# skill-router — Route Intent to Skills

> When intent is fuzzy, classify it, then recommend. Do not guess a single skill.

## Intent classes

| Class | Signals | Default recommendation |
|---|---|---|
| Implement | add / build / create / modify | `think-before-act` + `test-driven-development` |
| Fix | fix / bug / error / broken | `debugging-and-error-recovery` |
| Refactor | refactor / simplify / cleanup | `think-before-act` + `code-review-and-quality` |
| Design | design / architecture / contract | `api-interface-design` + `think-before-act` |
| Test | test / coverage / E2E | `test-driven-development` |
| Docs | docs / README / record | `documentation-and-adrs` |
| Security | security / auth / secrets | `security-hardening` |
| Explore | research / compare / audit | `repo-triage` + `repo-audit` (P2) |
| Ambiguous | no clear keyword | propose 2-3 directions; let the user choose |

## Procedure

1. Classify the intent.
2. Check current state (what is already in progress).
3. Recommend a skill combination, not one skill, when several apply.
4. Hand off to the chosen skill and stop routing.

## Boundary

Ownership of each trigger phrase lives in `.agents/skills/TRIGGERS.md` (one owning skill per phrase).