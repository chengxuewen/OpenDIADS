# OpenDIADS — Pitfalls & Gotchas

> On-demand. Five-part form: `## PIT-{n}: Title (date)` — Symptom / Root cause / Solution / Verification / Prevention.
> Append-only; supersede, never delete.

## PIT-1: ASCII-only artifacts carry a mild readability tradeoff (2026-12-08)

- **Symptom**: Generated `.agents/` seed artifacts use em-dashes replaced with plain hyphens and
  ASCII arrows (`->`) to stay safely byte-clean across filesystems and gates.
- **Root cause**: C1 requires English artifacts; avoiding full-width punctuation keeps `gate-i18n`
  green and avoids case-sensitive filesystem surprises.
- **Solution**: Keep artifacts ASCII. Use `-` for ranges, `->` for flow, `>=` for comparisons.
- **Verification**: `bash scripts/gate-i18n.sh` stays green with no `# c1:allow` lines needed.
- **Prevention**: The rule set itself models the style; new artifacts copy it.

## PIT-2: Directory name is `memorys`, not `memories` (2026-12-08)

- **Symptom**: A seed write first landed under `.agents/memories/` (misspelling), splitting memory.
- **Root cause**: Familiar word auto-corrected while typing paths.
- **Solution**: The canonical memory root is **`.agents/memorys/`** everywhere (matches the reference
  `memorys_root` in `targets.json`).
- **Verification**: `grep -n memorys .agents/agents/targets.json` returns the configured root.
- **Prevention**: Generators read `memorys_root` from `targets.json`; never hardcode the path.