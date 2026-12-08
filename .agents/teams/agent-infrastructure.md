# Agent-infrastructure team (orchestration intent, host-neutral)

> A team is an orchestration intent, not a host file format. The main session is the lead; there is
> no separate lead role. Members below must be existing roles. Discipline follows `expert-panel-review`
> (P2 skill).

## Members
- agent-infra
- code-reviewer
- evidence-critic

## Product
`agents sync` / `agents check` green plus negative-case evidence.

## Flow (change -> idempotence -> negatives -> merge)
1. agent-infra makes the generator/gate change.
2. agent-infra proves idempotence (second sync = no change).
3. agent-infra proves a negative (planted drift -> red).
4. code-reviewer gives the five-axis verdict; evidence-critic challenges claims.
5. The maintainer merges; the lead does not self-approve.