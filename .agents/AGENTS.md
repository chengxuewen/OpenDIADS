# .agents — Agent Governance Tree

Parent: `/AGENTS.md` (project knowledge hub). This file covers only the governance subsystem —
do not repeat parent content.

## OVERVIEW

Memory + rule packs + project skills, injected into every AI turn through
`.opencode/opencode.json` `instructions[]`. Single source of truth = `.agents/`; host layers are
generated, never hand-edited (conventions C4).

## STRUCTURE

```text
.agents/
├── AGENTS.md                   # this file (governance subtree hub)
├── mcp.json                    # canonical local MCP registry (mcpServers)
├── mcp.local.json.example      # local-only overlay template
├── agents/targets.json         # host declarations (single source of targets)
├── memorys/                    # live project memory (NOT knowledge-graph tools)
│   ├── status.md               # loaded EVERY TURN; hard size discipline (< 8000 bytes)
│   ├── conventions.md          # C0-C4 (live)
│   ├── decisions.md            # D{n}, on-demand
│   ├── pitfalls.md             # PIT{n} five-part, on-demand
│   ├── backlog.md              # agent-system track only, on-demand
│   └── history-archive.md      # full history log (on-demand; status.md keeps a pointer)
├── rules/
│   ├── common/                 # 15 common rules (mounted: the always-on set)
│   ├── rust/                   # Rust pack (mounted: this repo = Rust toolchain)
│   └── <other>/                # cpp/dart/golang/java/kotlin/perl/php/python/swift/
│                               #   typescript/web — on disk, mounted on a named trigger
├── skills/                     # curated skill dirs + TRIGGERS.md (registry by agents sync)
├── agents/                     # derived roles (P2)
└── teams/                      # orchestration-intent teams (P2)
```

## WHERE TO LOOK

| Task | Location |
|---|---|
| Record a decision / pitfall / convention | `.agents/rules/common/lesson-memory.md` (templates + triggers) |
| Edit-tool corruption defenses | `.agents/rules/common/edit-safety.md` |
| Pre-action research protocol | `.agents/skills/think-before-act/SKILL.md` |
| Tool choice (grep vs LSP vs codegraph) | `.agents/rules/common/tool-routing.md` |
| Why a memory file was archived | `.agents/memorys/history-archive.md` |

## CONVENTIONS (this subtree)

- `instructions[]` files load EVERY TURN — length is latency and cost; mount sparingly.
- Mounting a rule pack = add its paths to `opencode.json` `instructions[]` AND to `targets.json` host config.
- Functional CJK is allowed only as marked literals (`# c1:allow:trigger`); all prose is English (C1).
- Memory root is `.agents/memorys/` (PIT-2: never `memories`).
- Numbering: `C{n}` conventions, `D{n}` decisions, `PIT-{n}` pitfalls — fresh for OpenDIADS;
  donor originals live under `.refinfo/` read-only references, never synced here.

## ANTI-PATTERNS

- Hand-editing a generated layer (`AGENTS.md` regions, `CONSTRAINTS.md`, `SKILL.md`, `.mcp.json`,
  `.opencode/opencode.json` `mcp{}`) — edit `.agents/` then `agents sync` (C4).
- Using knowledge-graph / `memory_create_entities` tools — memory is these files, not that system.
- Editing or `git add`-ing anything under `.refinfo/` — read-only reference.
- Treating family projects as auto-integrated — they are `3rdparty/` submodules, wired manually (R10).