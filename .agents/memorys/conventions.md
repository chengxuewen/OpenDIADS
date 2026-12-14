# OpenDIADS — Conventions

> Loaded into `instructions[]` on every turn. Keep it short.
> Format per `.agents/rules/common/lesson-memory.md`: `C{n}: "<constraint>" + a runnable check command`.
> A convention without a runnable check is not a convention; a check is not trusted until it has
> been OBSERVED to fail at least once (negative proof).

## C0: "Constraints must be executable"

Every constraint carries a concrete command and a pass/fail criterion. "Be careful about X" is not a
constraint.

```bash
test -f .opencode/opencode.json && python3 -m json.tool .opencode/opencode.json > /dev/null && echo "config valid"
```

## C1: "All artifacts English; only agent chat may be Chinese"

Every file this project produces — code, comments, memory, markdown docs, rules, configuration — is
written in English. Only AI-session replies follow the user's language (Chinese in, Chinese out).
Functional CJK literals are exempted per line with a trailing `# c1:allow:trigger` / `<!-- c1:allow:trigger -->`.

```bash
# Check: no CJK in tracked artifacts (chat is exempt; this rule set carries no CJK)
bash scripts/gate-i18n.sh
# Red/green observed: plant a CJK comment in README.md -> red; remove -> green.
```

## C2: "OpenDIADS lands on master; gitlinks pin exact commits"

Milestone work is committed on `master`. Family submodules under `3rdparty/` are gitlinks; the parent
pins an exact commit (no `branch=` field, no floating refs). Each bump is a standalone
`chore(deps): bump <sub> <old>..<new>` commit. Family integration is MANUAL (R10).

```bash
# Check 1: work lands on master
git branch --show-current | grep -qx master && echo "C2 master OK" || echo "C2 VIOLATION"
```

## C3: "Commit shape"

Subject `type(scope): doing`, imperative, no trailing period, one fact per body line, wrapped.

```bash
# Check: run the commit-shape linter on a candidate message
printf 'feat(agents): land governance skeleton\n' | bash scripts/check-commit-shape.sh
```

## C4: "Never hand-edit a generated layer; edit the source, then re-sync"

`AGENTS.md` regions, `CONSTRAINTS.md`, `SKILL.md`, `.mcp.json`, and `.opencode/opencode.json` `mcp{}`
are generated from `.agents/`. Edit the source under `.agents/`, then `agents sync`.

```bash
# Check: generated layers match the source
python3 scripts/agents/agents-cli.py check
```

## C5: "A claim names its evidence"

In `.agents/memorys/decisions.md`, a sentence that says something is covered, tested or proven
names the test or the command that does it. A citation of a repository document gives the line and
says what that line states. A property shown as settled in an architecture diagram names its
ruling; what no ruling settles is marked as open.

```bash
# Check: no coverage claim without a named test, in every ledger entry from D91 on
bash scripts/gate-ruling-evidence.sh
# Red/green observed: a planted "covered by the tests" with no test named -> red; the same
# sentence with a named test -> green. The gate repeats that proof on every run.
```
