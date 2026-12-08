# Neuron Automation Smart Engineer — IEC 61131-3 engineering environment

> Active reference — released 2026-06-30. Data sources: Neuron Automation official site, product data sheet PDF, Computer&Automation, Digital Engineering Magazin

## 1. Product profile

| Dimension | Smart Engineer | Power Engineer (predecessor) |
|------|:------------:|:---------------------:|
| **Full name** | Neuron Application Smart Engineer | Neuron Application Power Engineer |
| **Positioning** | Next-generation Web IEC 61131-3 engineering environment | Current-generation desktop engineering tool |
| **First release date** | 2026-06-30 | 2019+ |
| **Frontend architecture** | VS Code extension architecture (web-native) | Desktop (C++) |
| **Safety certification** | T3 certification, SIL 3 / PL e / ASIL C | TÜV certification, SIL 3 |
| **Vendor** | Neuron Automation GmbH | Same |
| **Programming languages** | ST, FBD, LD, SFC, C/C++, Python | Same |
| **Deployment** | Desktop / Server / Cloud | Desktop only |
| **License** | Commercial license | Commercial license |
| **Website** | https://www.neuron-automation.eu |

### Company background

Neuron Automation GmbH was founded in 2019 (formed by the merger of Austria's logi.cals GmbH and ISH Ingenieursozietät GmbH), with 30+ years of experience in PLC programming and functional safety. Headquartered in St. Pölten, Austria, with 61 employees and offices across Germany, Hungary, Thailand, and Florida, USA.

## 2. Technical characteristics

### 2.1 Architecture

Smart Engineer adopts a **VS Code extension architecture** (not Eclipse Theia):

```
┌────────────────────────────────────┐
│       Web Frontend (Browser)       │
│  VS Code Extension Architecture    │
│  ├─ FBD Editor (proprietary)       │
│  ├─ LD Editor (proprietary)        │
│  ├─ ST Editor (Monaco-based)       │
│  └─ SFC Editor                     │
├────────────────────────────────────┤
│       Backend (C++ compiler chain) │
│  ├─ IEC 61131-3 compiler (certified)│
│  ├─ Transforma AI engine           │
│  └─ RTS runtime (Max/Micro/Nano)   │
└────────────────────────────────────┘
```

### 2.2 Technology stack comparison with OpenDIADS Studio

| Component | Neuron Smart Engineer | OpenDIADS Studio |
|------|----------------------|----------------|
| **IDE framework** | VS Code extension architecture | Eclipse Theia 1.73.0 |
| **Text editor** | Monaco (presumed) | Monaco Editor |
| **Graphical editor** | Proprietary FBD + LD | GLSP (LD/FBD migration in progress) |
| **Compiler backend** | C++ (TÜV certified) | Rust (6 self-developed compilers) |
| **Runtime** | RTS Max/Micro/Nano (C++) | Runtime Engine (Rust) |
| **DI container** | VS Code API (no DI) | InversifyJS |
| **AI assistance** | Transforma ✅ | None |
| **Safety certification** | SIL 3 T3 ✅ | None |
| **Extension ecosystem** | 3000+ VS Code extensions | Open VSX + Theia extensions |
| **Web-native** | ✅ | ✅ |
| **Desktop** | ✅ | ✅ (Electron) |

## 3. Feature overview

### 3.1 Programming language support

- **ST** (Structured Text): ✅ IEC 61131-3 standard
- **FBD** (function block diagram): ✅ Smart-FBD (simplified safety programming) + standard FBD
- **LD** (ladder diagram): ✅ IEC 61131-3 standard
- **SFC** (sequential function chart): ✅ IEC 61131-3 standard
- **C/C++**: ✅ For POU implementation and legacy code integration
- **Python**: ✅ Via VS Code extension

### 3.2 AI Transforma

The core differentiating feature of Smart Engineer:

| Feature | Description |
|------|------|
| **Requirements → ST code** | Automatically generates ST code from structured safety requirements |
| **ST↔FBD conversion** | Bidirectional conversion between ST code and FBD graphics |
| **Test case generation** | Automatically generates test cases |
| **Error analysis** | AI-assisted error diagnosis and analysis |
| **Offline operation** | Supports isolated production environments without cloud connection (local LLM) |

### 3.3 Engineering tools

- **Integrated PLC simulator**: Test without hardware
- **Fieldbus configurator**: Integrated configuration tool
- **Safety parameter editor**: Dedicated to functional safety parameters
- **DevOps-ready**: Plain-text project files (Git-friendly), CLI interface, headless builds
- **Unit testing framework**: Integration test support

### 3.4 OEM customization

- Custom branding (white-label)
- Role-based access control (RBAC)
- Customizable user interface
- Multi-user support

## 4. Current status and ecosystem

### 4.1 Market position

Neuron Automation holds a leading position in the field of **functional safety PLC programming tools**:
- T3 certification is the highest level for safety tools
- 30+ years of industry accumulation
- Generational upgrade from Power Engineer (desktop) to Smart Engineer (web)

### 4.2 Product line

| Product | Positioning | Status |
|------|------|:----:|
| **Smart Engineer** | Next-generation web IDE | Released 2026-06-30 |
| **Power Engineer** | Current desktop IDE | Maintained |
| **RTS Max** | Full-featured runtime | Stable |
| **RTS Micro** | Small embedded | Stable |
| **RTS Nano** | Ultra-lightweight runtime | Stable |

## 5. Market positioning

### 5.1 Target market

- Machine builders (OEM)
- System integrators
- Automation component manufacturers
- Safety-critical applications: motion control, automotive, building automation, mobile machinery, robotics, sensors

### 5.2 Competitive landscape

| Competitor | IDE framework | Safety certification | AI assistance | Open source |
|------|---------|:---:|:---:|:---:|
| **Neuron Smart Engineer** | VS Code extension | SIL 3 ✅ | ✅ Transforma | ❌ |
| **CODESYS** | Self-developed | SIL 2 | ❌ | ❌ |
| **Beckhoff TwinCAT** | VS Shell | SIL 3 | ❌ | ❌ |
| **OpenDIADS Studio** | Theia | ❌ | ❌ | ✅ |
| **Beremiz** | Self-developed | ❌ | ❌ | ✅ |
| **OpenPLC** | Web | ❌ | ❌ | ✅ |

### 5.3 Neuron's advantages

1. **Functional safety certification**: SIL 3 T3 is the highest-level certification, with a very high market barrier
2. **AI-assisted programming**: Transforma is the first product to deeply integrate AI in an IEC 61131-3 IDE
3. **Web-native**: Smart Engineer supports cloud deployment, in line with the Industry 4.0 trend
4. **VS Code ecosystem**: 3000+ extensions can be used directly, reducing learning cost

## 6. Product features

### 6.1 Deep functional safety integration

Neuron's core differentiation:
- **T3 certification**: Highest safety level, covering the compiler, runtime, and toolchain throughout the entire process
- **Safe + Non-Safe mixed development**: Develop safety and non-safety code in the same tool simultaneously
- **Safety parameter editor**: Dedicated safety parameter configuration tool
- **Certified compiler chain**: TÜV-certified compiler inherited from Power Engineer

### 6.2 AI-assisted engineering

The unique value of Transforma AI:
- **Requirements-driven development**: Automatically generates ST code from structured safety requirements
- **Multimodal conversion**: ST↔FBD graphical bidirectional conversion
- **Test automation**: AI generates test cases
- **Offline capability**: No cloud connection required, meeting industrial safety requirements

### 6.3 Web-native + text engineering

- **Web frontend**: Direct browser access, zero installation
- **Plain-text project files**: JSON/YAML format, Git-friendly
- **CLI interface**: Supports CI/CD automated builds
- **Headless mode**: Server-side builds without GUI

## 7. Reference value for OpenDIADS

### 7.1 Architecture route insights

| OpenDIADS decision | Neuron validation | Recommendation |
|-------------|-----------|------|
| **D71: Theia migration** | Neuron chose VS Code extensions rather than Theia | Confirms that the Theia route has its unique value (deep customization), but the VS Code route is more mature |
| **GLSP graphical editor** | Neuron uses a proprietary FBD editor rather than GLSP | GLSP provides a standardized framework but has high customization cost |
| **Rust compiler** | Neuron uses a C++ TÜV-certified compiler | The Rust compiler has no certification advantage, but has safety advantages |
| **Open-source strategy** | Neuron is a fully commercial product | Open source can serve as differentiation (especially in scenarios requiring customization) |

### 7.2 Feature benchmarking recommendations

| Neuron feature | OpenDIADS benchmark | Priority |
|------------|-------------|:----:|
| **Transforma AI** | Can plan AI-assisted programming (ST code generation) | Long-term |
| **SIL 3 certification** | Not a current goal (validate in non-safety market first) | Long-term |
| **Integrated simulator** | SimulationHarness ✅ Already implemented | — |
| **Plain-text project files** | YAML project format ✅ Already planned | P1 |
| **CLI interface** | Can plan headless builds | P2 |
| **Fieldbus configurator** | Modbus/HART adapter ✅ Already implemented | — |
| **OEM white-label** | Apache 2.0 open source allows commercial use | ✅ |

### 7.3 Key lessons

1. **AI is the future of industrial programming**: Neuron's Transforma proves that IEC 61131-3 programming can be AI-assisted; OpenDIADS should plan for AI capabilities
2. **Safety certification is a market barrier**: Functional safety certification requires years of accumulation; OpenDIADS should start the certification process at an appropriate time
3. **The VS Code extension ecosystem cannot be ignored**: Even when using the Theia framework, VS Code extension compatibility should be retained
4. **Plain-text project files > binary**: Neuron's plain-text project file strategy validates the correctness of D69 (YAML version management)
5. **The 2026-06-30 release proves**: Smart Engineer was released less than 2 months ago (this document was generated on 2026-07-30), and is the newest IEC 61131-3 web IDE on the market

### 7.4 Competitor advantages and OpenDIADS positioning

| Dimension | Neuron advantage | OpenDIADS differentiation |
|------|-----------|--------------|
| **Safety** | ✅ SIL 3 T3 | → Validate in non-safety market first |
| **AI** | ✅ Transforma | → Open-source AI-assisted framework |
| **Ecosystem** | VS Code 3000+ extensions | → Open VSX + Theia hybrid ecosystem |
| **License** | ❌ Commercial paid | ✅ Apache 2.0 free open source |
| **Runtime** | C++ RTS | → Rust Runtime (safety + performance) |
| **Customizability** | 🟡 VS Code limitations | ✅ Theia deep customization |

> **Document version**: v1.0
> **Generation date**: 2026-07-30
> **Data sources**: Neuron Automation official site (neuron-automation.eu), Smart Engineer product data sheet PDF (2026-06-30), Computer&Automation, Digital Engineering Magazin, OpenDIADS architecture docs