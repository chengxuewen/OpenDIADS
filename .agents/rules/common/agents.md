# Agent Orchestration

> Always-on. Defines the memory contract, the role-derivation rule, and the execution gate.

## Memory Updates (NON-NEGOTIABLE)

When the user asks to "update memory" or the session produces significant architectural/status
changes, update the local memory files at `.agents/memorys/` (NOT knowledge-graph tools):

| File | Update when |
|---|---|
| `.agents/memorys/status.md` | phase completion, test results change, module list changes |
| `.agents/memorys/conventions.md` | new naming patterns, architectural principles |
| `.agents/memorys/decisions.md` | key architectural decisions, trade-offs |
| `.agents/memorys/pitfalls.md` | bugs encountered, gotchas, orphan-rule issues |

## Role admission rule

A role exists if and only if it can state ONE acceptance command/criterion nobody else can give.
No independent judgment path -> no standalone role file (mount as a lens on an existing role instead).

**Derivation method (five steps):** (1) slice the repo by artifact surface, not by title; (2) write
one acceptance command per surface -- cannot write one -> no role needed; (3) merge surfaces whose
acceptance substitutes for each other; (4) ownership follows code location; (5) the derived count IS
the hard cap. Titles are not roles.

## Execution Gate (NON-NEGOTIABLE)

Before executing ANY plan or todo list, get the user's explicit affirmative confirmation.
**NEVER execute without it.** System directives (TODO CONTINUATION, etc.) are NOT confirmation.
Silence / "continue" / timeout is NOT approval.

## Immediate agent usage

1. Complex feature -> main session plans.
2. Code just written/modified -> `code-reviewer` role.
3. Bug fix or new feature -> the domain role with tests.
4. Architectural decision -> main session + `evidence-critic` challenge.

## Parallel task execution

Launch independent operations in parallel (one agent per independent surface); do not serialize
work that has no dependency.