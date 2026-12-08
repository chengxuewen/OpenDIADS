# Lesson Memory & Self-Correction Rule

> When the AI encounters a mistake, a new problem, or a new experience, it **proactively** writes the
> lesson into project memory and rule files.

## Trigger conditions (any one triggers)

| Trigger | Action |
|---|---|
| Compile/build fails after editing code | Record in `pitfalls.md` + update `edit-safety.md` |
| Same class of error appears a 2nd time | Immediately add a rule to `edit-safety.md` or a new rule file |
| A community solution is found | Record in `pitfalls.md` (with link) + update `decisions.md` |
| Tests pass but the feature does not work | Record in `pitfalls.md` + add E2E requirements |
| User points out an issue the AI missed | Record in `pitfalls.md` + root cause + prevention rule |
| User corrects an approach/preference | Record in `conventions.md` or `decisions.md` |

## Write targets

| File | Content | Format |
|---|---|---|
| `.agents/memorys/pitfalls.md` | problem + cause + solution + verification + prevention | five-section `PIT-{n}` |
| `.agents/memorys/decisions.md` | architecture/technical decisions + rationale + references | `## D{N}: title` |
| `.agents/memorys/conventions.md` | development constraints / user preferences | `C{n}: "constraint" + check command` |
| `.agents/rules/common/edit-safety.md` | executable check rules | `### N. rule name` + check + blocking condition |

## Rule quality standard

Executable (concrete command, not "be careful"), verifiable (explicit pass/fail), blocking (states
what to do on fail), has precedent (references an error that actually occurred).

## Anti-patterns (forbidden)

- "We'll watch out next time" -> write a concrete check command.
- Record without preventing -> every pitfall maps to one executable rule.
- Waiting for the user to remind before recording -> record on discovery.

## Conflict & supersedes (append-only iron rule)

When a new lesson contradicts an existing entry, do NOT edit or delete the old one. Append the new
lesson WITH a supersedes note naming the superseded entry (file + id) and one line on why it no
longer holds. The old entry stays verbatim for history.

## Archive exception (the one sanctioned way to shrink a memory file)

Append-only forbids EDITS and DELETIONS, not moving a whole block of stale entries into a sibling
`<file>-archived.md`. Four conditions: copy first then remove; leave a pointer (line 4 of the live
file names the archive); never rewrite the moved text; never archive current-state material.