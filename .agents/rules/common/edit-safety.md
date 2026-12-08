# Code Edit Safety

> **Target audience**: AI agents editing OpenDIADS source code.
> **Violation causes token waste from repeated fix cycles.**

## Tool selection

| Change size | Tool | Reason |
|---|---|---|
| Rewrite entire function/file | `write` | Guarantees brace balance, no stale lines |
| <= 20 line single-location edit | `edit` | Minimal diff, safe |
| Structural pattern replacement | `ast_grep_replace` | Syntax-aware, preserves matching |
| Complex multi-file refactor | Delegate to a subagent | Isolated context, verify independently |

## Forbidden patterns

- `sed` for code modification (quote escaping, regex silent failures)
- Multiple sequential `edit` calls without re-reading (line drift, stale hashes)
- Deleting a line by replacing with empty and assuming braces still balance
- Appending `}` to "fix" an unclosed delimiter without counting braces first

## Verify immediately

After EVERY code change:

```
Rust:   cargo check -p <crate>       (5-15s)
TS/TSX: npx tsc --noEmit             (3-5s)
Shell:  bash -n <script>             (scripts)
```

If verification fails, STOP -- do not apply another edit on top. `git diff` to see what changed;
`git checkout -- <file>` to revert; re-apply the fix correctly.

## User confirmation before edit (NON-NEGOTIABLE)

- NEVER start editing files without explicit user approval. Describing a plan != approval to execute.
- "What can be done" / "is it possible to" are questions, not instructions to edit.
- Silence / "continue" / timeout != approval. Only explicit "yes" / "do it" / "proceed" counts.

## Verification honesty

- NEVER claim a feature works based on a partial test.
- ALWAYS report exactly what was tested and what was NOT.
- A component test is not end-to-end proof; each layer is verified independently.

## Architectural decision gate

Before implementing ANY architectural change (protocol, data flow, transport mode, API contract):
ask the user first with explicit options; never silently switch the agreed approach.