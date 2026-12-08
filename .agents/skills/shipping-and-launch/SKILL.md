---
name: shipping-and-launch
description: "Release checklist: full gates green, version/tag policy, changelog decision, artifact and pin verification, staged rollout, and rollback. Use before a tag, a release, or a delivery."
---

# shipping-and-launch — Release, Then Be Able to Undo It

> Never tag from a dirty tree; always know the rollback.

## Checklist

1. **Gates**: `bash scripts/check.sh` green; heavier set if the change is large.
2. **Version**: bump the single source (`[workspace.package] version`), never a per-crate literal.
3. **Changelog**: add the entry in the same commit as the bump.
4. **Artifacts**: build from the tagged tree; verify embedded version and output paths.
5. **Rollback**: record previous tag + artifact location.
6. **Rollback procedure**: check out the previous tag, rebuild, re-run the gate -- do not debug forward.

## Anti-patterns

- Tagging with a dirty worktree.
- A release that skips the gate "just this once".

## Hand-off

- Gate mechanics -> `ci-cd-automation` (P2).
- Security sign-off -> `security-hardening`.
- Shell pin/pointer -> the `release-captain` role.