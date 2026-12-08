---
name: lesson-review
description: "Batch session review: systematically extract lessons learned and write them to project memory. Use at the end of a session or after a delivery round to bank durable lessons."
---

# lesson-review — Bank the Lessons

> A session that taught something and recorded nothing will teach it again.

## Procedure

1. Scan the session for: mistakes made, corrections received, approaches that failed, decisions taken.
2. For each durable item, pick the write target (`.agents/rules/common/lesson-memory.md`):
   - pitfall -> `pitfalls.md` (five-part `PIT-{n}`)
   - decision -> `decisions.md` (`D{n}`)
   - convention -> `conventions.md` (`C{n}` + check)
   - prevention -> `edit-safety.md` (executable check)
3. Dedup first: `grep` the target file before writing.
4. Verify each written rule is executable (a concrete command, not "be careful").
5. List what stays unrecorded and why.

## Quality bar

Executable, verifiable, blocking, has precedent. A pitfall with no prevention rule is incomplete.

## Hand-off

- One concrete failure -> `debugging-and-error-recovery`.
- A durable decision -> `documentation-and-adrs`.