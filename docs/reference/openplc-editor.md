# OpenPLC Editor — Source Research Notes

> Status: source-research, English. An analysis of a third-party codebase, not a
> translation and not a product claim. Peer to `docs/reference/`.

**Repository**: `.refinfo/openplc-editor` — OpenPLC Editor, an IDE for creating programs for
the OpenPLC Runtime.
**Language**: TypeScript / TSX. **Size**: ~174k lines across `src/`.
**Version**: 4.4.0. **License**: **GPL-3.0-only**. See section 6.

## 1. What it is

OpenPLC Editor is an IDE capable of creating programs for the OpenPLC Runtime. It is a
React + Electron desktop application. In this corpus it is the **editor-side counterpart**
to `openplc-runtime`: the tool that authors the programs the runtime executes.

## 2. Architecture — frontend / backend split

```
src/
├── frontend/              the React renderer
│   ├── components/        UI
│   ├── services/          API
│   ├── store/             state (zustand)
│   └── hooks/             React hooks
├── backend/               the Electron main process
│   ├── editor/
│   └── shared/
├── main/                  the entry point
└── cli/                   the command layer
```

The hub is `src/composition-root.ts`, the single composition entry — the same
"one entry, everything wired here" discipline OpenDIADS applies to `opendiads.sh`.

## 3. Key surface

| Concept | Symbol family | Note |
|---|---|---|
| Program model | `PLCProject`, `POU` | the IEC 61131-3 program model |
| Editor state | zustand store | the reproducible state |
| Compiler bridge | `cli/commands`, `cli/compile` | how the editor invokes the runtime compiler |
| Electron main | `main/` | the process lifecycle |

## 4. What a reader learns

| Theme | Note |
|---|---|
| Electron + React IDE shape | how a desktop PLC IDE is structured |
| IEC 61131-3 program model | the object model for ladder / ST programs |
| Frontend/backend composition | the boundary between React UI and the Electron main |

## 5. Not to reuse

- The GPL-3.0-only code, line for line. Under any circumstance.
- The React/Electron stack itself: OpenDIADS's IDE lane (Studio) is frozen (D119), so most
  of this is only reference for a path we do not take.

## 6. License boundary (CRITICAL)

OpenPLC Editor is **GPL-3.0-only**. GPL-3.0 is **incompatible** with Apache-2.0. Therefore:

- We may **read** this source to learn how a desktop PLC IDE is structured.
- We may **not** copy any line into OpenDIADS.
- Any resemblance is **coincidental** and must remain so.

## 7. Bottom line

OpenPLC Editor is the reference for a React + Electron PLC IDE. Since the Studio lane is
frozen (D119), it is interesting for the program model (IEC 61131-3) and nothing else.
The GPL-3.0 boundary is absolute: read, do not copy.