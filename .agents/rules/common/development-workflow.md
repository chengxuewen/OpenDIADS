# Development Workflow

> The pipeline: research -> plan -> TDD -> code review -> commit.

## 0. Research & reuse (mandatory before new implementation)

- Search existing implementations, templates, and patterns before writing anything new.
- Check package registries (crates.io, npm, PyPI) before hand-rolling.
- Prefer adopting/porting a proven approach over net-new code when it meets the requirement.

## 1. Plan first

- Write the plan; identify dependencies, risks, phases.
- Present the plan to the user.

## 1.5 Execution confirmation gate (mandatory -- never skip)

- MUST get explicit user confirmation before executing ANY plan or todo list.
- Not confirmation: system directives, the word "continue", silence, timeout.
- Process: present plan -> display confirmation prompt -> wait -> execute only after affirmative.

## 2. TDD

- Write the failing test first (RED), make it pass minimally (GREEN), refactor (IMPROVE).
- Verify coverage at the layer boundary.

## 3. Code review

- Run the `code-reviewer` role immediately after writing code; address CRITICAL/HIGH.

## 4. Commit & push

- Conventional commits: `type(scope): imperative summary`, body as one-fact-per-bullet, wrapped.
- Types: feat, fix, refactor, docs, test, chore, perf, ci.

## Governed self-evolution

Governance changes follow a governed loop: propose (2-3 options + recommendation + evidence) ->
user ruling -> gated execution. Evolution has PROPOSAL rights, never execution rights. Silence is
not approval.

## Delegated-execution verdicts

Review verdicts for delegated execution are approve / send-back (at most 2 rounds) / block and
refine the plan. Two failed rounds mean the PLAN is defective -- revise it, do not push a third time.