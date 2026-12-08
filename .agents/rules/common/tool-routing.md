# Tool Routing -- exploration tool division of labor

> **Target audience**: AI agents searching/exploring this repository.
> This file defines boundaries, not priorities -- the host's own search commands are not overridden.

## Division matrix

| Query type | Tool | Why |
|---|---|---|
| Exact text / known symbol / exact citation | Native Grep / LSP (findReferences / goToDefinition) | Fastest, explainable (~20ms ripgrep class) |
| Call paths / impact surface / pre-edit blast radius / macro-generated items / external-crate or std symbols | LSP -- via `local-serena` MCP or the host LSP | Type-system-backed; resolves the classes a text index cannot |
| In-repo structure overview / unfamiliar-area survey | `codegraph_explore` (MCP `local-codegraph`) | One call returns related symbols + call paths in < 1s; common-name noise possible -- confirm with LSP |
| Browser-facing verification / runtime page behavior | playwright (`local-playwright` MCP) | The only face that sees the running page; procedure owned by the `browser-testing` skill |
| Fuzzy zone solvable by either | Pick **one path** and finish it | Running two retrieval paths for the same question is forbidden (double tokens, zero gain) |

## Usage constraints

- Source code returned by any MCP tool **counts as Read**; do not re-Read the same file.
- When the index is missing or the path is not indexed, fall back to built-in tools -- do not retry the MCP.
- LSP not injected? `local-serena` provides the same semantics; if neither is present, `codegraph_explore`
  is the fallback for structure questions (mind the common-name noise, verify with Grep).
- A server not injected at all degrades to the pure native-tool path -- that is a working configuration, not a failure.

## Lock-in convention

Each code-facing server (`local-codegraph`, `local-serena`, `local-playwright`) and its matrix row
lock each other: a host file naming a server requires this file to carry that server's row, and
removing a server must remove its row in the same change (`gate-mcp` enforces the two-way lock).