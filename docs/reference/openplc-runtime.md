# OpenPLC Runtime — Source Research Notes

> Status: source-research, English. An analysis of a third-party codebase, not a
> translation and not a product claim. Peer to `docs/reference/`.

**Repository**: `.refinfo/openplc-runtime` — OpenPLC Runtime, a soft PLC runtime.
**Language**: C / C++ and Python. **Size**: 42,377 lines C/C++ across `core/` + ~1.8k
lines Python under `webserver/`.
**License**: Dual — **GPLv3 + commercial**. See section 6.

## 1. What it is

OpenPLC Runtime is the execution side of a soft-PLC toolchain: a runtime that executes IEC
61131-3 programs on commodity hardware and microcontrollers. It is the closest thing in
the corpus to a working, multi-language soft-PLC runtime, which is why its architecture
matters to OpenDIADS even though its license does not permit code reuse.

## 2. Architecture — core + drivers + app + webserver

```
core/
├── src/
│   ├── plc_app/        IEC 61131-3 runtime skeleton (plc_main.c, plc_boot.c)
│   ├── drivers/        device drivers, plugin bridges (plugin_driver.c)
│   └── lib/            shared libraries
├── strucpp_runtime/    C++ runtime core (runtime_v4_entry.cpp)
webserver/              Python backend (app.py, etherdog_manager.py, ...)
```

The hub is the **driver/plugin boundary**: `plugin_driver.c` / `plugin_types.h` is the
single interface between the runtime and every device protocol. The runtime is C11-ish,
while the surrounding tooling is Python.

## 3. What a reader learns

| Theme | Note |
|---|---|
| IEC 61131-3 runtime | the actual structure of a scan-cycle runtime for ladder/ST programs |
| Plugin driver model | how a runtime stays protocol-agnostic while driving many field buses |
| C + Python split | runtime in C, configuration/tooling in Python — the same split OpenDIADS uses |

## 4. Potential reuse (concepts only — GPL)

- The **plugin-driver boundary** pattern: one `plugin_*` interface, N protocol drivers.
- The **compile-once, run-many** IEC 61131-3 shape.
- The separation of `plc_boot` (startup) from `plc_main` (scan loop).

## 5. Not to reuse

- The GPL code, line for line. Under any circumstance.
- The Python webserver layer as-is; OpenDIADS has its own `scripts/agents/` layer.

## 6. License boundary (CRITICAL)

OpenPLC Runtime is **dual-licensed GPLv3 + commercial**. GPLv3 is **incompatible** with
Apache-2.0. Therefore:

- We may **read** this source to learn the architecture of an IEC 61131-3 runtime.
- We may **not** copy any line into OpenDIADS.
- Any resemblance between our runtime and this one is **coincidental** and must remain
  incidental: an idea derived from public documentation, never a port.

## 7. Bottom line

OpenPLC Runtime is the closest **working** soft-PLC precedent. Study the plugin-driver
pattern and the boot/scan split; copy nothing. The GPLv3 boundary is absolute.