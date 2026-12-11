# SKILL.md -- OpenDIADS Skill Registry

> Single source: `.agents/skills/<name>/SKILL.md`. Trigger ownership: `.agents/skills/TRIGGERS.md`.
> Mounted natively via `.opencode/opencode.json` `skills`. Regenerate counts from disk, not prose.

| Skill | Purpose |
|---|---|
| `adjudication-walkthrough` | One-at-a-time adjudication: present exactly one decision, its options, and a recommendation, then wait for the |
| `api-interface-design` | Contract-first design: define traits, protocol messages, and API boundaries BEFORE implementation; enforce bac |
| `brainstorming` | Socratic pre-build exploration: find out what the partner actually wants, and why, before anything g |
| `code-review-and-quality` | Five-axis review of a change (correctness, safety, clarity, tests, gate health); label findings Blocking/Optio |
| `code-simplification` | Reduce complexity without changing behaviour: Chesterton's Fence (understand before deleting), dead-code remov |
| `context-engineering` | Feed agents the right context for a polyglot Rust+contract workspace: what to mount, what to read on demand, w |
| `debugging-and-error-recovery` | Systematic debugging: reproduce, capture evidence, localize the layer, narrow with bisect or a minimal input,  |
| `decision-lenses` | Three lenses are ALWAYS ON whenever options are presented for a choice: community/mainstream practic |
| `deprecation-and-migration` | Deprecate and migrate a surface safely: mark the old, publish a migration path, keep an alias until consumers  |
| `doc-audit` | Document and architecture audit: parallel checks of self-consistency, completeness, gaps, and optimization acr |
| `documentation-and-adrs` | Record decisions and keep docs consistent: D-series entries, architecture/module updates, changelog, and livin |
| `executing-plans` | Execute an implementation plan inline, task by task, in the current session: ledgered rulings, TDD p |
| `expert-panel-review` | Multi-role expert panel reviewing ONE artifact (a plan, a decision, a conclusion, a design): announce the line |
| `incremental-implementation` | Thin vertical slices: implement -> test -> verify -> commit per slice, each leaving the workspace compilable a |
| `lesson-review` | Batch session review: systematically extract lessons learned and write them to project memory. Use at the end  |
| `mechanism-porting` | Execute a user-ruled adoption of an external mechanism: verify the source, extract the mechanism (not the prod |
| `observability-and-instrumentation` | Instrument with useful logs, metrics, and traces: structured fields, RED metrics, spans across boundaries, sym |
| `parallel-subagent-delivery` | Dispatch a multi-task plan to subagents: one fresh implementer per task, a spec-and-quality review after each, |
| `plan-brief` | Compress one plan document into a browsable brief: status card, condensed ruling ledger, ASCII task graph, acc |
| `repo-audit` | Whole-repo engineering audit across domains (skills, rules, MCP, scripts, docs, tests, structure, naming, agen |
| `repo-triage` | Triage an ambiguous task into the right layer and files before editing: Rust crates, agent governance, docs, s |
| `reuse-first` | Borrow before build: prove the existing supplier face (a script verb, crate, helper, config, generator) cannot |
| `rust-engineering` | Rust workspace workflow: fmt/clippy/test gates, unsafe and C ABI review, MSRV/edition awareness, deny/licenses |
| `rust-patterns` | Idiomatic Rust: ownership/borrowing, error handling (thiserror/anyhow), traits vs enums, concurrency, and safe |
| `rust-testing` | Rust testing patterns: unit/integration tests, async testing, property-based testing, mocking, coverage, TDD d |
| `security-hardening` | Security audit and hardening: OWASP top 10, hardcoded secrets/ports/URLs, auth flow, unsafe/FFI boundaries, un |
| `shipping-and-launch` | Release checklist: full gates green, version/tag policy, changelog decision, artifact and pin verification, st |
| `skill-authoring` | Add, revise, or retire a project skill in .agents/skills: SKILL.md frontmatter, TRIGGERS.md registry row, host |
| `skill-router` | Analyze user intent and recommend a skill list. Auto-activates when intent is ambiguous or several skills comp |
| `source-driven-development` | Ground every external dependency decision in official docs/source/examples before using it; no invented or min |
| `test-driven-development` | Red-green-refactor: write the failing test first, make it pass minimally, then refactor under the gate. Use be |
| `think-before-act` | Meta-constraint: investigate before acting, list options for user approval, never brute-force. Auto-triggers b |
| `writing-plans` | Write implementation plans a fresh engineer could execute without seeing the codebase or the spec. U |
