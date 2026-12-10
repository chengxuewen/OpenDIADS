# Family submodules (manually wired)

This directory holds the OpenDIADS family projects as git submodules:

| Path | Project | Role |
|---|---|---|
| `3rdparty/ModuKit` | ModuKit | plugin host (D45: optional cockpit-class host persona -- bundle/service/script/WebRTC faces; imported at P3-class scene inception, never on the P1/P2 mainline) |
| `3rdparty/OmniLet` | OmniLet | HMI container |
| `3rdparty/MediaServo` | MediaServo | real-time media |
| `3rdparty/OpenDIADS-RTE` | OpenDIADS-RTE | C89 runtime core |

**Integration is MANUAL (R10).** Submodules are added with `git submodule add <url> <path>` and
pinned to an exact commit; the parent never auto-wires them. Each bump is a standalone
`chore(deps): bump <sub> <old>..<new>` gitlink-only commit (N13a).

Until a submodule is added, this file documents the intended layout.