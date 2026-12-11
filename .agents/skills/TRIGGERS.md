# Skill Trigger Matrix

> This is a boundary map, not a skill. A phrase has exactly ONE owning skill.
> Before adding a skill, add its row here; `skills-links.py` machine-checks ownership.

| Intent | Trigger phrases | Owning skill | Hand-off / non-goal |
|---|---|---|---|
| Investigate before a non-trivial action | `think first`, `should we act`, `is it possible` | `think-before-act` | One-at-a-time ruling -> adjudication-walkthrough; multi-role review -> expert-panel-review (P2) |
| Write a failing test first | `write a test`, `red green`, `tdd` | `test-driven-development` | Coverage -> rust-testing (no test-harness skill here) |
| Reproduce and fix a failure | `fix this`, `debug`, `it does not work` | `debugging-and-error-recovery` | Whether to act -> think-before-act; performance -> none (no performance-optimization skill here) |
| Review a diff or merge verdict | `review this`, `code review`, `merge verdict` | `code-review-and-quality` | Deep security -> security-hardening |
| Audit and harden security | `security audit`, `hardcoded secret`, `owasp` | `security-hardening` | Full change verdict -> code-review-and-quality |
| Land a change in slices | `slice by slice`, `multi-crate`, `incremental` | `incremental-implementation` | Test first -> test-driven-development; contract -> api-interface-design |
| Design a contract before code | `api design`, `protocol message`, `trait design` | `api-interface-design` | Retire an old surface -> deprecation-and-migration (P2) |
| Record a decision / fix docs | `add a decision`, `record this`, `update docs` | `documentation-and-adrs` | Whole-corpus audit -> doc-audit (P2) |
| Bank session lessons | `lessons learned`, `session review` | `lesson-review` | One failure -> debugging-and-error-recovery |
| Route ambiguous intent to skills | `which skill`, `how to approach`, `what fits` | `skill-router` | Symbol impact -> lsp via tool-routing |
| Find the layer for a broad ask | `where is this`, `which layer`, `triage` | `repo-triage` | Which skill -> skill-router |
| Feed the right context to agents | `context budget`, `what to mount`, `polyglot` | `context-engineering` | Layer map -> repo-triage |
| Audit the whole repo | `repo audit`, `whole-repo audit`, `find drift` | `repo-audit` | Doc consistency -> doc-audit; one artifact -> expert-panel-review |
| Audit docs / architecture | `audit docs`, `document consistency` | `doc-audit` | Durable ADR -> documentation-and-adrs; whole repo -> repo-audit |
| Run a bounded multi-role review | `expert panel`, `multi-role review`, `red-team this plan` | `expert-panel-review` | Whether to act -> think-before-act; item rulings -> adjudication-walkthrough |
| Present decisions one at a time | `adjudicate one by one`, `one at a time`, `裁决逐项` <!-- c1:allow:trigger --> | `adjudication-walkthrough` | Multi-role review -> expert-panel-review; whether to act -> think-before-act |
| The three lenses on any option set | `社区\主流项目做法?` <!-- c1:allow:trigger -->, `长远考虑` <!-- c1:allow:trigger -->, `最合理优雅方案?` <!-- c1:allow:trigger -->, `community practice`, `long-term`, `most reasonable option` | `decision-lenses` | Lens content rides adjudication-walkthrough; the phrases are the fallback, not the interface |
| Explore before building something new | `brainstorm`, `what do I actually want`, `design discussion` | `brainstorming` | Discrete either/or -> adjudication-walkthrough; after design approval -> writing-plans |
| Write an implementation plan from a spec | `write a plan`, `implementation plan`, `task breakdown` | `writing-plans` | Spec discovery -> brainstorming; execution faces -> executing-plans / parallel-subagent-delivery |
| Execute a plan inline, task by task | `execute the plan`, `inline execution`, `run the plan myself` | `executing-plans` | Per-task subagent review -> parallel-subagent-delivery; branch close -> shipping-and-launch |
| Simplify hard-to-hold code | `simplify`, `reduce complexity`, `dead code` | `code-simplification` | Review result -> code-review-and-quality; bulk rewrite -> ast-grep-rewrites |
| Ground external usage in official docs | `official docs`, `which version`, `api usage` | `source-driven-development` | Contract design -> api-interface-design |
| Borrow before building | `reuse first`, `do we already have`, `before writing new` | `reuse-first` | Approval -> think-before-act |
| Release / tag / rollback | `release`, `tag`, `rollback` | `shipping-and-launch` | Pipeline -> build-ci role; security -> security-hardening |
| Retire a public surface | `deprecate`, `migrate off`, `remove api` | `deprecation-and-migration` | New contract -> api-interface-design; release -> shipping-and-launch |
| Add logs / metrics / traces | `observability`, `metrics`, `tracing`, `alert` | `observability-and-instrumentation` | Tuning -> none (no performance-optimization skill here); one failure -> debugging-and-error-recovery |
| Compress a plan to a brief | `plan brief`, `one screen plan`, `plan brief` | `plan-brief` | Audit plan -> doc-audit; repo scan -> repo-audit |
| Execute a plan via subagents | `dispatch subagents`, `parallel delivery` | `parallel-subagent-delivery` | Slicing -> incremental-implementation; review -> expert-panel-review |
| Port a ruled external mechanism | `port mechanism`, `land the ruled pattern` | `mechanism-porting` | Discovery -> repo-audit; adopt? -> think-before-act |
| Author or retire a skill | `new skill`, `add skill`, `retire skill` | `skill-authoring` | Routing confusion -> skill-router; skill audit -> repo-audit |
| Rust gates / unsafe / ABI baseline | `rust gates`, `clippy`, `msrv`, `c abi review` | `rust-engineering` | Idioms -> rust-patterns; tests -> rust-testing |
| Idiomatic Rust patterns | `rust pattern`, `ownership`, `error handling rust` | `rust-patterns` | Gate baseline -> rust-engineering; tests -> rust-testing |
| Rust tests / coverage | `rust test`, `property test`, `coverage` | `rust-testing` | Coverage -> rust-testing; diagnose -> debugging-and-error-recovery |

## Rules

- A phrase may have only one owning skill.
- A new skill must add its row before it is mounted.
- `TRIGGERS.md` defines boundaries; it is not a router implementation.