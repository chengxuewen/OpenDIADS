# Theia Industrial IDE Ecosystem Analysis + Neuron Automation Comparison

> Data sources: Eclipse Theia official site, GitHub, OpenDIADS architecture documents, Neuron Automation official site (2026-06-30 product release), industry media reports
> ⚠️ Key correction: Neuron Smart Engineer uses the **VS Code extension architecture**, not Eclipse Theia. OpenDIADS D71 may cite the wrong source.

## 1. Theia Industrial IDE Ecosystem

### 1.1 Industrial projects confirmed to use Theia

| Project/Company | Domain | Theia version | Status |
|----------|------|-----------|:----:|
| **OpenDIADS Studio** | Industrial control IDE (IEC 61131-3) | 1.73.0 | Open source (Apache 2.0) |
| **STM32CubeMX2** | Embedded MCU configuration | 1.x | Commercial |
| **TI Code Composer Studio** | Embedded DSP/MCU | 1.x | Commercial |
| **Arm Keil MDK** | Embedded MCU development | 1.x | Commercial |
| **CDT Cloud Blueprint** | C/C++ embedded | 1.x | Open source |
| **MVTec HDevelopEVO** | Machine vision IDE | 1.x | Commercial |
| **Logi.cals** | IEC 61131-3 programming | 1.x | Commercial |
| **Ericsson Code RealTime** | Real-time systems | 1.x | Commercial |
| **Renesas QuickConnect** | Embedded MCU | 1.x | Commercial |

### 1.2 Theia architecture pattern in industrial control

```
Theia Frontend (Browser/Electron)
  ├─ Monaco Editor (ST/IL/G-code)
  ├─ GLSP Diagram Widget (LD/FBD)
  │   ├─ Sprotty (SVG rendering)
  │   └─ ContainerModule (DI binding)
  └─ Custom Widgets
         ↕ JSON-RPC / WebSocket
Theia Backend (Node.js)
  ├─ GLSP Server subprocess
  └─ napi-rs Bridge → Rust compiler
```

**OpenDIADS implementation lessons**:
1. `@eclipse-glsp/sprotty` vs `sprotty` imports cause DI Symbol mismatch
2. GLSP ActionHandler must be registered explicitly (StatusAction, SetDirtyStateAction)
3. Extension node_modules deletion principle (D97)
4. Browser mode requires patching (fix-tokens.py)

## 2. Neuron Automation — Smart Engineer

### 2.1 Company overview

| Dimension | Content |
|------|------|
| **Company** | Neuron Automation GmbH (St. Pölten, Austria) |
| **Founded** | 2019 (merger of logi.cals + ISH, 30+ years of industry experience) |
| **Employees** | 61 |
| **Products** | Power Engineer (desktop) + Smart Engineer (web, released 2026-06-30) |
| **Core business** | Functional safety certification toolkits (SIL 3 / PL e / ASIL C) |
| **Website** | https://www.neuron-automation.eu |

### 2.2 Smart Engineer product profile

| Dimension | Content |
|------|------|
| **Positioning** | Next-generation web engineering environment, IEC 61131-3 IDE |
| **Frontend architecture** | **VS Code extension architecture** (not Eclipse Theia) |
| **Safety certification** | T3 certified, SIL 3 (IEC 61508) / PL e (ISO 13849) / ASIL C (ISO 26262) |
| **Release date** | 2026-06-30 |
| **Deployment** | Desktop / Server / Cloud |

> ⚠️ OpenDIADS D71 records "Neuron Automation has verified that Theia+GLSP can be used for IEC 61131-3 industrial programming". **But the actual Smart Engineer uses the VS Code extension architecture + a proprietary FBD editor** (not Theia + GLSP). D71 may be citing an early Neuron prototype or another product line.

### 2.3 Technical features

| Feature | Description |
|------|------|
| **IEC 61131-3 languages** | Full support for ST, FBD, LD, SFC |
| **Graphical editors** | Smart-FBD (proprietary simplified FBD) + LD editor |
| **AI Transforma** | ST code generation, FBD diagram generation, test case creation, error analysis |
| **Web frontend** | VS Code extension architecture, direct browser access |
| **Multi-language** | Python, C/C++ via VS Code extension |
| **DevOps** | Plain-text project files (Git friendly), CLI, headless build |
| **Simulator** | Built-in PLC simulator (no hardware needed for testing) |
| **OEM white-label** | Custom branding, RBAC, customizable UI |
| **Offline AI** | LLM can run in an isolated production environment (no cloud connection) |

### 2.4 Runtime systems

- **RTS Max**: full-featured C++ soft PLC
- **RTS Micro**: small embedded runtime
- **RTS Nano**: ultra-lightweight runtime

### 2.5 Comparison with OpenDIADS

| Dimension | Neuron Smart Engineer | OpenDIADS Studio |
|------|:---:|:---:|
| **IDE framework** | VS Code extension architecture | Eclipse Theia 1.73.0 |
| **Graphical editors** | Proprietary FBD + LD | GLSP (LD/FBD migration in progress) |
| **Compiler** | C++, TÜV certified | Rust in-house, 6 compilers |
| **Safety certification** | ✅ SIL 3 T3 | Not certified |
| **AI assistance** | ✅ Transforma | None |
| **Web IDE** | ✅ Native | ✅ Native |
| **Open source** | ❌ Commercial | ✅ Apache 2.0 |
| **Price** | Commercial license | Free open source |

> **Document version**: v1.1
> **Generated**: 2026-07-30
> **Data sources**: Eclipse Theia official site, Neuron Automation official site (product datasheet PDF, released 2026-06-30), Computer&Automation, Digital Engineering Magazin