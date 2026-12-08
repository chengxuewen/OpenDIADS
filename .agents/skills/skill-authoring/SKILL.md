---
name: skill-authoring
description: "Add, revise, or retire a project skill in .agents/skills: SKILL.md frontmatter, TRIGGERS.md registry row, host activation, lint and gates. Use when creating a new skill, changing a skill's scope, or removing one."
---

# skill-authoring — Add a Skill Without Breaking Routing

> A skill enters through the registry gate, not by dropping files in.

## Checklist

1. `SKILL.md` frontmatter: `name` (== dir name), a `description` carrying the trigger phrases.
2. Body: overview, triggers, procedure, anti-patterns, hand-off to neighbours.
3. `TRIGGERS.md`: add exactly one owning row (one phrase, one owning skill).
4. Native mount: opencode reads `.agents/skills`; no host copy needed.
5. Run `python3 scripts/agents/skills-links.py check` (skill-lint) -- must be 0 findings.
6. Retiring: remove the row and the dir; do not leave a dangling owner.

## Anti-patterns

- A skill whose trigger overlaps an existing owner (skill-lint flags it).
- A `description` with no trigger phrase (the loader cannot route it).

## Hand-off

- Trigger boundary confusion -> `skill-router`.
- Whole skill tree audit -> `repo-audit`.