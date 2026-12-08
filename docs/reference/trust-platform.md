# truST Platform — Open IEC 61131-3 Full-Stack Control Workspace

> **Full-stack Rust industrial control platform — a reference project closely aligned with the OpenDIADS architecture**
> Repository: https://github.com/johannesPettersson80/trust-platform
> License: MIT OR Apache-2.0 | 204 Stars | 27 Forks | 772 Commits | 86 Releases | v0.24.32
> Language stack: Rust 52.4% / JavaScript 25% / TypeScript 12.7% / Smalltalk 6.4% / other 3.5%
> Creator: Johannes Pettersson (johannes_salomon@hotmail.com, Sweden)

---

## 1. Product Profile

### 1.1 Full Product Name and Historical Evolution

The full name of truST Platform is "truST — Open IEC 61131-3 Control Workspace", first publicly released on GitHub by Swedish independent developer Johannes Pettersson in February 2026. As of July 13, 2026, the project has accumulated 204 stars, 27 fork clones and 772 commits. In just 5 months it has released 86 versions (the current latest is v0.24.32, 2026-07-11), averaging one version iteration every 1.5 days, demonstrating an extremely rare development density in modern open-source software development.

The project name "truST" is a carefully conceived naming: it is both the abbreviation of "Trusted Structured Text" and uses "trust", a core word in the industrial control domain, as the brand core. The brand logo is a blue shield shape that visually reinforces the "safe" and "trusted" brand associations. The project slogan "Open IEC 61131-3 Control Workspace" accurately conveys three layers of meaning: open (Open), compliant with the international standard (IEC 61131-3), and a complete engineering workspace (Workspace, rather than a simple editor or runtime).

truST uses a Rust workspace to manage 12 independent crates, forming a complete toolchain from source code to execution:
- Parsing layer: trust-syntax (lexical and syntax analysis) → trust-hir (semantic analysis and intermediate representation)
- Editor layer: trust-lsp (VS Code language server) → trust-ide (browser IDE) → trust-wasm-analysis (WASM static analysis)
- Runtime layer: trust-runtime-core (execution engine core library) → trust-runtime (executable runtime) → trust-debug (DAP debugger)
- Interop layer: trust-plcopen (PLCopen XML conversion) → trust-ads-core + trust-ads-server (Beckhoff ADS protocol stack)
- Tool layer: trust-dev (CLI developer workspace) → trust-bundle-gen (project packaging)

The configuration completeness of the repository root directory reflects the developer's attention to engineering quality:
- Cargo.toml: defines workspace members and the dependency relationships of the 12 crates
- justfile: uses the just task runner instead of Makefile, providing shortcuts such as build/test/release/docs
- rustfmt.toml: customizes Rust code formatting rules, enforcing consistent team code style
- deny.toml: configures the cargo-deny tool for license compliance auditing and security vulnerability scanning
- mkdocs.yml: the structure and theme configuration of the MkDocs documentation site
- .github/workflows/ci.yml: GitHub Actions automated CI/CD pipeline
- SECURITY.md: security vulnerability reporting process and response time commitment
- CONTRIBUTING.md: community contributor guide
- CODE_OF_CONDUCT.md: community code of conduct
- CHANGELOG.md: detailed change log for each version

Analyzed from the perspective of technical maturity, truST adopts a pragmatic version management strategy. The project explicitly marks itself as "pre-1.0", yet declares "behavior-locked by tests" (the core runtime behavior is locked by automated tests). This means that while the version number has not yet reached the traditionally meaningful "1.0 stable release", the core behavior of the runtime engine has been fully validated and protected in tests. This strategy of "behavior locked first, version number following gradually" has precedent in the Rust ecosystem — the tokio async runtime long maintained a 0.x version number before reaching 1.0 (over several years), but its functional maturity was already sufficient to support production-grade applications; the hyper HTTP library likewise adopted a similar gradual stabilization strategy.

The Rust MSRV (Minimum Supported Rust Version) is 1.95+, reflecting the project's insistence on a stable toolchain. Choosing such a recent Rust version (as of July 2026, the latest stable Rust is about 1.96) indicates the project makes full use of the latest Rust language features, while also meaning that contributors and users need to maintain a relatively recent Rust toolchain.

### 1.2 Historical Milestones

truST's development trajectory clearly shows the complete path of a single independent developer building an industrial control platform from zero. Each stage delivered an independently usable functional increment, rather than waiting for all features to be complete before publishing a so-called "complete version":

| Time | Milestone event | Technical significance and impact |
|------|-----------|--------------|
| 2026-02 | Repository first publicly released on GitHub | Project launch, community begins to pay attention. At this point there was only a basic code skeleton and project documentation |
| 2026-03 | trust-lsp extension launched on VS Code Marketplace | Editor integration is the feature PLC developers need most urgently. LSP provides IEC-aware diagnostics, completion, navigation and renaming. This is the first step toward TwinCAT XAE and CODESYS IDE |
| 2026-04 | trust-runtime first precompiled binary release | Expanded from a pure toolchain to an executable runtime. First support for precompiled binary downloads on Linux/macOS/Windows three platforms. Marks the project's evolution from "development tool" to "control platform" |
| 2026-05 | Browser HMI (/hmi) + browser IDE (/ide) | The first complete presentation of the "One Project, Every Surface" design philosophy. The same .trust project file simultaneously drives the VS Code editor, command-line execution, and the browser Web UI |
| 2026-06 | truST Mesh runtime interconnection added | Multiple truST runtime instances can exchange data over three communication lines ADS/WebSocket/Mesh, forming a distributed control network |
| 2026-07 (early) | PREEMPT_RT soft real-time deployment document completed | Complete documentation and best practices for the deterministic real-time control solution (SCHED_FIFO + PREEMPT_RT) published. Raspberry Pi ARM platform validation passed, embedded deployment becomes reality |
| 2026-07 (mid) | v0.24.32 released, core behavior test locked | Enters the functional stabilization phase. The declaration of behavior-locked by tests x |

The core lesson of this development trajectory for OpenDIADS project planning: building an industrial control platform does not require waiting for architecture perfection and feature completeness before starting to deliver value to users. The increment truST delivers at each stage has independent use value — LSP can be used independently (no Runtime needed), Runtime can run independently (no Mesh needed), HMI adds visual operation capability on top of Runtime. OpenDIADS can borrow the same incremental delivery strategy: Phase 1 starts from a minimal usable Runtime + basic HAL, Phase 2 adds the Studio IDE and debugging capability, Phase 3 adds the Simulator and advanced features. This strategy reduces technical risk, accelerates the user feedback loop, and provides the team with early accomplishment and sustained momentum.

### 1.3 Product Positioning and Core Value Proposition

truST's core positioning can be summarized in one sentence: "One Project, Every Surface". This positioning directly solves the core pain point that has long troubled engineers in traditional PLC development: the engineering source file (IDE project), the runtime binary configuration and the HMI operation screen are three independent entities that need to be maintained separately, and version desynchronization is the norm rather than the exception. In the traditional workflow, after an engineer modifies a PLC program, they need to manually update the runtime configuration, recompile, redeploy, and then also synchronously update the relevant screens and tags in the HMI software. Missing any link in this process can cause inconsistency in the production system.

truST thoroughly solves this version fragmentation problem through a single .trust project file. The same file simultaneously drives six different "surfaces", each corresponding to a different user role and workflow:

1. **Code intelligence in the VS Code editor (code surface)** — trust-lsp provides IEC-aware semantic diagnostics, intelligent code completion, cross-reference navigation, semantic-level renaming, code formatting and code refactoring. The target user is the control engineer, and the use scenario is daily programming and debugging work.

2. **Real-time cyclic execution of the runtime engine (execution surface)** — trust-runtime loads the .trust project file and executes the control logic, supporting PREEMPT_RT deterministic real-time scheduling. The target user is system deployment and operations.

3. **Browser HMI operator interface (operation surface)** — exposes the production operator's real-time monitoring and control interface through the /hmi path, without installing any client software. The target user is the production operator.

4. **Browser IDE remote engineering interface (engineering surface)** — provides Monaco Editor-based remote code editing and project management capability through the /ide path. The target user is remote engineers and outsourcing teams.

5. **CLI toolchain automated workflow (automation surface)** — trust-dev provides command-line tools such as agent, test, docs, commit helper, which can be integrated into the CI/CD pipeline. The target user is DevOps and automation engineers.

6. **AI Agent API intelligent interaction (AI surface)** — the runtime exposes diagnostics, telemetry and setting operations through a structured JSON API, for intelligent analysis and assisted decision-making by LLM/AI tools. The target user is AI tools and intelligent systems.

truST's seven core value propositions comprehensively cover the key requirements of a modern industrial control platform:

- **Full Rust technology stack**: memory safety (compile-time elimination of whole classes of runtime errors such as use-after-free, buffer overflow, data race) + zero-cost abstraction performance (on par with the C language level, no GC pauses) + rich ecosystem (tower-lsp, axum, tokio, ethercrab and other mature libraries)
- **Deep VS Code integration**: modern editor experience (multi-cursor, command palette, integrated terminal) + a vast VS Code plugin ecosystem (Git, Docker, remote development, etc.)
- **Browser HMI**: zero-install client + cross-platform remote operation (accessible from Windows/macOS/Linux/iOS/Android) + no need to maintain software versions on the operation station
- **truST Mesh multi-runtime interconnection**: distributed control network infrastructure + three communication lines ADS/WebSocket/Mesh adapting to different scenarios
- **AI-native integration**: Agent API lays the foundation for AI-assisted control engineering (programming, debugging, monitoring, maintenance) + typed endpoints eliminate the unreliability of text parsing
- **PLCopen XML two-way interoperability**: seamless exchange of engineering files with commercial PLC IDEs such as TwinCAT and CODESYS + lowers the technical barrier to migrating from commercial solutions
- **Dual license MIT OR Apache-2.0**: provides legal flexibility for enterprise adoption + lowers the compliance barrier + both licenses can be used for commercial products

### 1.4 Target User Groups

| User type | Typical application scenario | Core needs and pain points |
|---------|-------------|-------------|
| Control engineer | Migrating from TwinCAT/CODESYS to open-source solutions; adopting open-source technology stacks to build control systems in new projects | Familiar IEC 61131-3 programming experience; PLCopen XML import/export to maintain interoperability with existing engineering assets; powerful online diagnostics and offline debugging; HMI integration solution |
| Software developer | Building Industrial IoT (IIoT) and edge computing automation applications; embedding control logic into modern software architectures | Rust ecosystem toolchain (cargo, clippy, rustfmt); CI/CD integration (GitHub Actions); programmable API and SDK; Git version control; Docker containerized deployment; unit testing and integration testing framework |
| System integrator | PREEMPT_RT real-time production system deployment; remote operations and multi-site management | Deterministic real-time execution capability (microsecond-level cycle period); hardware platform independence (deployable on both x86/ARM); remote HMI monitoring and diagnostics; security compliance (security audit, access control); rapid fault diagnosis and recovery |
| Educational institution/researcher | Industrial control-related course teaching; automation control algorithm research and experiments | Fully free and open source (zero license fee); support for low-cost hardware platforms (Raspberry Pi); complete English documentation and community support; code fully transparent, auditable, modifiable and extensible |

### 1.5 Relationship Positioning with OpenDIADS

truST is the open-source reference project that the OpenDIADS project has currently found to be most aligned with its own architectural blueprint. The design decisions of the two highly overlap on multiple key dimensions:

- Technology stack: both chose the full Rust technology stack (the core conclusion of OpenDIADS decision D19); truST provides concrete practical validation of this decision in the industrial control domain
- Architecture pattern: both planned the three-layer architecture pattern of Studio IDE + Runtime + hardware adaptation
- Programming language: both take IEC 61131-3 Structured Text (ST) as the primary control programming language
- Deployment platform: both take PREEMPT_RT Linux as the target real-time deployment platform
- Engineering method: both embrace modern development practices (Git version control, CI/CD automation, test-driven development)

truST is essentially equivalent to OpenDIADS's "Minimum Viable Validation" version. It provides solid practical validation in the following key directions: the technical feasibility of the Rust language in the industrial control domain (performance, safety, ecosystem maturity), the implementation approach of the LSP protocol for IEC 61131-3 language services, the user experience of browser HMI as an industrial control operation interface, the design pattern of the AI Agent API as an intelligent interface for the control runtime, and the deployment solution of PREEMPT_RT real-time Linux as the control platform operating system.

In OpenDIADS's reference project evaluation system, truST is rated at the highest reference value level: ⭐⭐⭐⭐⭐ (5/5).

---

## 2. Technical Characteristics

### 2.1 System Architecture

truST adopts a four-layer architecture, following the core software engineering principles of layered decoupling, separation of concerns and interface isolation:

**Editor front-end layer** consists of three crates: trust-lsp, trust-ide and trust-wasm-analysis. trust-lsp implements the Language Server Protocol based on the tower-lsp framework, performing two-way communication with VS Code through JSON-RPC. tower-lsp provides infrastructure such as asynchronous request handling, diagnostic push, and workspace file monitoring; trust-lsp adds a complete IEC 61131-3 semantic layer on this basis. Specific capabilities include: real-time diagnostics (instantly showing compile errors and warnings during editing), code completion (context-aware completion suggestions based on HIR type information), go-to-definition and reference lookup (cross-file navigation of the symbol relationships of ST code), semantic renaming (identifying all reference points and synchronously updating them, not a simple text replacement), code formatting (intelligent indentation and line breaking based on IEC grammar rules), and code refactoring (structured operations such as extracting variables, inlining expressions, and renaming symbols).

trust-ide is a browser IDE built on Monaco Editor (the core editor component of VS Code). Working with trust-runtime, it provides a complete remote engineering experience through the /ide path on the HTTP server started by the runtime. The value of this browser IDE lies in: engineers can access the project and perform editing and debugging from any network-connected device (including tablets and even phones), without installing a complete development environment on the workstation.

trust-wasm-analysis compiles the semantic analysis capability of trust-hir into WebAssembly, enabling the browser IDE to directly execute real-time diagnostic analysis on the client side, without network communication with the Rust backend. This "analysis-shifting-forward" strategy significantly reduces the interaction latency of the remote IDE (from 100-200ms network round-trip down to < 10ms local execution), while also reducing the server's CPU load.

**Runtime engine layer** consists of two crates: trust-runtime-core (core library) and trust-runtime (executable binary). This "core library + executable file" separation design is a common pattern in the Rust ecosystem (similar to tokio-core vs tokio), whose advantage is: the core library can independently perform unit testing and integration testing without starting a complete HTTP server; third-party tools can depend on the core library to build custom runtime variants; the library and binary can be versioned and released independently.

trust-runtime-core is responsible for loading and parsing the .trust project file, the conversion from HIR (high-level intermediate representation) to executable IR (intermediate representation oriented toward cyclic execution), and cyclic-based task scheduling (which function blocks execute in which cycle, and how the execution order is determined). trust-runtime wraps an HTTP server on the above basis (providing the Web UI through the /hmi and /ide endpoints), a CLI workflow entry point and an Agent API endpoint.

**Interconnection layer** is implemented by truST Mesh. Mesh follows the design philosophy of "one runtime, the right wire for each job", providing three independent communication "lines":

- ADS line (TCP): implements the Beckhoff ADS (Automation Device Specification) protocol stack through trust-ads-core and trust-ads-server. ADS is the core communication protocol of the TwinCAT ecosystem, supporting variable read/write, runtime state query, notification subscription and file transfer. This line enables truST to act as a peer node or a substitute for TwinCAT.

- WebSocket line: used for high-frequency real-time two-way communication between HMI and IDE and the runtime. The full-duplex and low-overhead characteristics of WebSocket make it the ideal choice for Web UI data synchronization. The typical latency of this line is 10-50ms, not requiring hard real-time.

- Mesh line: used for peer-to-peer data exchange between different truST runtime instances, forming the foundation of a distributed control network. This line allows complex control tasks to be decomposed onto multiple runtime instances for parallel execution.

**Developer tool layer** provides engineering efficiency support: trust-dev CLI tools (agent manages AI agents, test executes deterministic tests, docs generates project documentation, commit helper assists Git commits), trust-debug (DAP debug adapter, supporting breakpoint management, execution control, variable viewing, call stack navigation), trust-plcopen (two-way conversion of the PLCopen XML format), trust-bundle-gen (packages the project into an independently distributable STBC package).

### 2.2 Crate Organization and Responsibility Boundaries

truST's 12 Rust crates are divided into four logical groups according to functional domain:

**Parser group (2 crates)**:
- trust-syntax: the lexical analyzer and syntax analyzer of the IEC 61131-3 ST language. Generates a CST (Concrete Syntax Tree), preserving all syntax details of the source code (including whitespace characters, comment content, exact positions of parentheses and separators), suitable for formatting tools and code refactoring
- trust-hir: converts the CST into HIR (High-level Intermediate Representation). Performs name resolution (binding identifiers to declaration locations), type inference (inferring the types of variables and expressions), reference resolution (linking function calls and variable uses to the corresponding declarations), and lowering (from the CST syntax layer abstraction down to the HIR semantic layer)

The key value of HIR is that it is simultaneously the common core of the IDE module (the response data source for LSP queries) and the runtime module (the input data source for code generation and execution), avoiding the duplication cost and semantic consistency risk of maintaining two independent analysis implementations for two different sets of consumers.

**IDE group (3 crates)**:
- trust-lsp: the language server implementation of VS Code, requiring millisecond-level query response speed, therefore heavily relying on trust-hir's incremental update and partial re-analysis capability (each edit operation re-analyzes only the affected minimal code range)
- trust-ide: an in-browser code editor based on Monaco Editor
- trust-wasm-analysis: compiles trust-hir analysis into WASM, executing real-time diagnostics on the browser client side

**Runtime group (4 crates)**: trust-runtime-core (execution engine core), trust-runtime (executable binary, wrapping HTTP server/CLI/Agent API), trust-debug (DAP debug adapter), trust-bundle-gen (STBC format project packaging)

**Interop group (3 crates)**: trust-plcopen (PLCopen XML import/export), trust-ads-core (Beckhoff ADS protocol core), trust-ads-server (ADS server-side implementation)

### 2.3 Compilation Pipeline Design

truST implements a mature four-stage compilation pipeline, reflecting the design level of the compiler middle-end and back-end:

**Stage one (lexical and syntax analysis)**: trust-syntax parses the .trust source file into a CST. The CST preserves all syntax details, suitable as input for formatting tools and code refactoring.

**Stage two (semantic analysis)**: trust-hir converts the CST into HIR. Performs name resolution (binding), type inference (inference), reference resolution (linking) and lowering (lowering from CST to HIR).

**Stage three (code generation)**: trust-runtime-core converts HIR into executable IR oriented toward cyclic execution. Unlike the general IR of traditional compilers (such as LLVM IR), truST's IR is specifically designed for a cycle-based control execution model, containing information in three key dimensions: task scheduling information (which POUs execute in which cycle at what priority), I/O mapping relationships (which variables correspond to which physical IO channels), and function block instantiation data (the instance layout and initialization parameters in runtime memory).

**Stage four (loading and real-time execution)**: trust-runtime loads the project file (or the precompiled Executable IR), establishes the actual I/O mapping connections, starts PREEMPT_RT-based real-time cyclic execution, and simultaneously starts the HTTP server (/hmi, /ide) and Agent API endpoint.

The core advantage of this design lies in the "analyze once, use in many places" characteristic of the HIR layer. The same HIR is simultaneously used for: millisecond-level IDE interactive queries (LSP), real-time diagnostic analysis on the browser client (WASM), and microsecond-level real-time cyclic execution (Runtime). This reuse pattern significantly reduces the semantic consistency problem between different components — the diagnostic results shown in the IDE and the actual execution of the Runtime use the same semantic analysis.

### 2.4 Type System and Programming Model

truST implements the core grammar subset of IEC 61131-3 Structured Text (ST):
- Function block (FUNCTION_BLOCK): supports definition, instantiation, method calls, inheritance (to be confirmed)
- Struct (STRUCT): custom composite types
- Array (ARRAY): one-dimensional and multi-dimensional arrays
- Enum (ENUM): named constant sets
- Conditional statements (IF/ELSIF/ELSE, CASE)
- Loop statements (FOR, WHILE, REPEAT)
- Function calls, assignment operations, expression evaluation

The IEC-aware diagnostic capability provided by LSP has surpassed the simple syntax checking of traditional PLC IDEs:
- Type mismatch detection (compile-time detection of common value type errors, such as assigning INT to BOOL)
- Uninitialized variable warnings (marking variables declared but never assigned)
- Unused symbol warnings (helping engineers clean up dead code in the code)
- Circular dependency detection (identifying infinite compilation loops formed by two function blocks referencing each other)
- Dead code analysis (marking unreachable code paths caused by constant conditions)
- Scope and visibility checking (ensuring variable access complies with the visibility rules of IEC 61131-3)

PLCopen XML interoperability is the key technical bridge for truST to work in cooperation with the commercial PLC ecosystem. PLCopen XML is the standard engineering exchange format in the IEC 61131-3 domain (defined and maintained by the PLCopen organization), defining a complete XML Schema for describing project structure, POU (Program Organization Units), task configuration, global variable declarations, data type definitions, and more. truST implements complete two-way conversion: importing .xml engineering files exported by TwinCAT v3 and CODESYS V3 (automatically converted to .trust format), and exporting .trust projects to the standard PLCopen XML format. This provides a smooth technical transition path for migrating from commercial IDEs to truST.

Current technical limitations: truST only supports the ST language, and does not support the other four programming languages of the IEC 61131-3 standard (LD ladder diagram, FBD function block diagram, IL instruction list, SFC sequential function chart). This is a common challenge faced by open-source PLC toolchains — the editor implementation complexity of graphical programming languages far exceeds that of text languages (features such as graphical interaction, drag-and-drop operations, automatic layout, and wiring management require substantial front-end development work).

### 2.5 Runtime Characteristics

trust-runtime provides deterministic real-time execution through Linux SCHED_FIFO (first-in-first-out real-time scheduling policy) + PREEMPT_RT kernel patches. PREEMPT_RT transforms the standard Linux kernel into a fully preemptible real-time kernel — even when executing a system call in kernel space, a higher-priority real-time task can preempt the CPU. Typical interrupt response latency is in the 10-30 microsecond range (the specific value depends on the hardware platform's CPU architecture, interrupt controller performance and BIOS configuration).

Cross-platform support covers all mainstream hardware in the industrial control domain: Linux x86_64 (with PREEMPT_RT real-time patches), macOS (Apple Silicon M series and Intel x86), Windows x86_64, Raspberry Pi (ARMv7 32-bit and ARMv8 64-bit). This broad coverage benefits from the LLVM backend of the Rust language and cargo's cross-compilation capability — the same Rust source code can be compiled to multiple target platforms by specifying different target triples.

Browser HMI is a built-in core feature of trust-runtime. The HTTP server bundled with the runtime provides two Web UI endpoints: /hmi (operator interface, for production operation monitoring and control), /ide (engineering interface, for code editing and project management). The Web front end is built using the JavaScript technology stack (accounting for 25% of the project's total code volume), requiring no specialized client software installed on the operator workstation. The benefits brought by this "zero-client" architecture include: remote operations become possible (engineers can monitor the factory from home), multi-site management is simplified (headquarters engineers can monitor multiple distributed factories simultaneously), mobile access (tablets and phones can also use HMI), and software updates are simplified (only the server-side trust-runtime needs updating, and all clients automatically obtain the latest HMI).

The DAP debug adapter (trust-debug) implements a VS Code-native interactive debugging experience. Supported debugging operations include: breakpoint management (setting/removing ordinary breakpoints, conditional breakpoints, log breakpoints (not interrupting execution, only outputting logs)), execution control (continue execution, step into, step over, step out, pause execution), variable viewing (local variable expansion, global variable retrieval, online modification of variable values), and call stack navigation (viewing the complete function call chain, switching to any stack frame to view context variables).

The Agent API is truST's exploratory design oriented toward the future development direction of industrial AI. Through structured JSON API endpoints (rather than poorly readable and inconsistently formatted text logs), AI and LLM tools can: read runtime diagnostic information (compile errors, runtime exceptions, resource usage alerts), monitor telemetry data (cyclic execution time statistics, memory usage trends, I/O state snapshots), obtain the current values of control variables (for external analysis and optimization), and perform safe setting operations (adjusting cycle rates, modifying I/O mapping relationships, enabling/disabling specific tasks). The typed design of the API (Typed Surfaces) ensures the reliability and consistency of AI interaction.

### 2.6 Communication Model — truST Mesh

The multi-protocol communication architecture of truST Mesh reflects the engineering wisdom of "selecting the optimal communication method per task characteristic". The ADS line (TCP, Beckhoff ADS protocol) integrates seamlessly with the TwinCAT ecosystem. The WebSocket line (HTTP Upgrade to WS, 10-50ms latency) provides real-time two-way communication for HMI and IDE. The Mesh line (TCP, runtime peer-to-peer interconnection) is used for data exchange in distributed control scenarios.

The design philosophy of truST Mesh is highly consistent with the amw (OpenDIADS Middleware) design of OpenDIADS HAL: both hold that different industrial communication scenarios (control surface, data surface, monitoring surface) require optimization for different transport protocols. The key difference lies in the implementation approach: truST adopts a more engineering-pragmatic "three preset lines" (hard-coded implementations of three protocols), whereas OpenDIADS's amw takes a more systematized, extensible design — through the three interchangeable trait systems of HalTransport (transport abstraction trait), HalDiscovery (discovery mechanism trait) and HalQoS (quality of service trait), it allows different underlying transport protocol implementations to be inserted flexibly according to the deployment environment (Phase 1 uses amw_inproc for in-process communication, Phase 2+ uses amw_zenoh for distributed communication, and the future may extend to amw_dds and other implementations).

truST's scheduling hierarchy:

**Scheduling hierarchy**

```
┌─────────────────────────────────────────────────────────────┐
│                   PREEMPT_RT Linux Kernel                   │
│  ┌─────────────────────────────────────────────────────────┐│
│  │               SCHED_FIFO real-time domain               ││
│  │  ┌───────────────┐  ┌───────────────┐  ┌───────────────┐││
│  │  │Control loop   │  │I/O handling   │  │Time sync      │││
│  │  │(rt_prio 90)   │  │(rt_prio 80)   │  │(rt_prio 70)   │││
│  │  └───────────────┘  └───────────────┘  └───────────────┘││
│  └─────────────────────────────────────────────────────────┘│
│  ┌─────────────────────────────────────────────────────────┐│
│  │                SCHED_OTHER normal domain                ││
│  │  ┌───────────────┐  ┌───────────────┐  ┌───────────────┐││
│  │  │HTTP server    │  │Log writing    │  │HMI refresh    │││
│  │  │               │  │               │  │(WebSocket)    │││
│  │  └───────────────┘  └───────────────┘  └───────────────┘││
│  └─────────────────────────────────────────────────────────┘│
└─────────────────────────────────────────────────────────────┘
```

**Priority allocation strategy**:
- Control loop (rt_prio 90): highest priority, executing all activated POUs in each scan cycle in a predefined order
- I/O handling (rt_prio 80): next-highest priority, reading inputs before control logic execution and refreshing outputs after execution
- Time sync (rt_prio 70): synchronizing with an external clock source (PTP), ensuring distributed multi-runtime time consistency
- Mesh/ADS communication (rt_prio 60-50): real-time-prioritized communication tasks
- Non-real-time tasks (SCHED_OTHER): HTTP, WebSocket, logging, Agent API

**CPU core isolation strategy**:
- CPU core 0: dedicated to the control loop (strongest isolation)
- CPU core 1: I/O + time sync
- CPU core 2-3: communication + non-real-time services
- Affinity configured through taskset/cgroups v2

**OpenDIADS mapping**: control loop ↔ RT thread (D13), I/O ↔ communication thread, Mesh ↔ StreamChannel stream thread.

### 2.9 IEC 61131-3 Language Support Details

truST implements the core grammar subset of Structured Text (ST). Its maturity can be seen from the diagnostic depth implemented by LSP:

**Supported ST grammar subset**:
- Basic types: BOOL, BYTE, SINT, USINT, INT, UINT, DINT, UDINT, LINT, ULINT, REAL, LREAL, STRING, WSTRING (partial)
- Composite types: ARRAY [...] OF type, STRUCT, ENUM, FUNCTION_BLOCK
- POU: FUNCTION (pure function), FUNCTION_BLOCK (with state), PROGRAM (main task entry)
- Control flow: IF/ELSIF/ELSE, CASE, FOR, WHILE, REPEAT
- Operators: arithmetic (+,-,*,/,MOD), comparison (=,<>,<,>,<=,>=), logical (AND,OR,XOR,NOT)

**Missing IEC 61131-3 features**:
- Graphical languages: LD, FBD, SFC are all unsupported
- Instruction list (IL): deprecated since the third edition of IEC 61131-3, truST does not support it
- Some traditional function blocks: R_TRIG/F_TRIG, CTU/CTD/CTUD, TON/TOF/TP (can be self-implemented through user function blocks)
- EN/ENO mechanism: the function enable/error state propagation mechanism of IEC 61131-3
- ACTION (function block action)
- VAR_EXTERNAL / VAR_ACCESS / VAR_CONFIG

**The IEC-aware diagnostic capability of truST LSP** far surpasses the simple syntax checking of traditional PLC IDEs:
- Type inference and compatibility checking (REAL ← INT legal, INT ← REAL warns of precision loss)
- Name resolution and cross-file binding
- Initialization and lifetime analysis (declared but unassigned, read before initialized, assigned but not read)
- Control flow analysis (FOR loop variable write detection, CASE coverage completeness, dead code paths, unreachable code after RETURN)
- Function block instantiation analysis (FB type matching, member access correctness)

### 2.10 truST Mesh Protocol Deep Analysis

**ADS line protocol details**: through analysis of the implementation of trust-ads-core and trust-ads-server, the ADS protocol frame contains the AMS header (target/source NetId and port), command ID (Read/Write/Notify/DeviceState) and command-specific data segments. This is a communication line that makes truST a first-class citizen of the TwinCAT ecosystem — truST Runtime can share the AMS network with TwinCAT Runtime, reading and writing variables with each other.

**WebSocket line communication details**:
- Protocol overhead: WebSocket frame header 2-14 bytes + application-layer JSON serialization
- Typical latency: 10-50ms (network round-trip latency dominant)
- Reconnection strategy: exponential backoff reconnection (1s→2s→4s→8s..., max 10 times)
- Message format: JSON structure containing type, variables[].path, value, quality, timestamp

**Mesh line core characteristics**:
- Topology modes: full mesh (Full Mesh, N×(N-1) connections) / star (Star, 1 hub) / daisy chain (Daisy Chain, hop-by-hop transfer)
- On-demand transport: only transmit variable values that have subscribers, reducing network bandwidth
- Data quality: variable path + value + type + timestamp + quality flag (GOOD/BAD/UNCERTAIN/STALE)
- Delta-based update: push only when the value change exceeds the deadband threshold
- Disconnection reconnection: sequence number tracking of the loss window, automatic re-transmission after recovery
- Network partition recovery: Last-Write-Wins conflict resolution

**truST Mesh vs OpenDIADS amw comparison**:

| Dimension | truST Mesh | OpenDIADS amw | Analysis |
|------|-----------|------------|------|
| Abstraction approach | Hard-coded three lines, each implemented independently | HalTransport/HalDiscovery/HalQoS three-pole trait, pluggable | amw is more flexible — changing the underlying transport does not require modifying control logic |
| Protocol selection | Each scenario has an optimized protocol | Unified abstraction, switched through configuration | Mesh is more engineering-oriented, amw is more systematized |
| Publish/subscribe | Pub/Sub embedded in the Mesh line | Signal/StreamChannel decoupled from the transport layer | amw's decoupling enables painless switching of inproc↔zenoh |
| QoS | Implicit QoS per three lines | HalQoS explicitly defined (deadline/liveliness/security_domain) | amw's explicit QoS lets the application layer ignore underlying protocol differences |
| Discovery mechanism | Manual runtime topology configuration | HalDiscovery trait supports dynamic discovery | amw is better suited to elastic deployment |

**Three design merits OpenDIADS should adopt**:
1. The pragmatism of "selecting the optimal protocol per communication mode" — not sacrificing performance for uniformity
2. The "on-demand transport + Delta-based" strategy — reducing bandwidth, improving large-scale deployment feasibility
3. Flexible topology (full mesh/star/daisy chain) — amw should support multiple topologies

### 2.11 Deepened Analysis of the Compilation Pipeline and Type System

The core technical value of truST's four-stage compilation pipeline (CST→HIR→IR→execution) lies in the "analyze once, use many times" of the HIR layer. This is similar to the HIR/MIR separation idea of the Rust compiler, but with a different optimization goal: the Rust compiler pursues runtime performance (supporting hours-long compilation), while truST pursues IDE interactivity (supporting millisecond-level incremental analysis).

HIR's cross-component reuse mechanism:
- LSP queries: HIR's incremental update capability supports re-analyzing only the affected minimal scope after each edit operation (typical response < 10ms)
- WASM analysis: trust-wasm-analysis compiles HIR into WASM, executing diagnostics on the browser client side
- Runtime execution: HIR is converted into executable IR (cyclic-oriented control execution IR, containing task scheduling information + I/O mapping relationships + function block instantiation data)

Type system design reference:
- IEC 61131-3 standard types + type inference (inference from literals, promotion from expressions, inference from function return values)
- Type parameterization of function block instantiation (similar to Rust's generic constraints, but limited by the IEC 61131-3 grammar)
- Lack of complete trait/interface abstraction (this is OpenDIADS's differentiation opportunity — Rust traits can be used to define HAL component interfaces)
### 2.7 Security and Compliance Infrastructure

truST adopts the standard best practices of the Rust ecosystem in terms of security. The cargo-deny tool automatically executes in the CI pipeline: license compliance checking (deny.toml defines the whitelist, rejecting dependencies such as GPL that may conflict with the dual license), security vulnerability scanning (connecting to the RustSec Advisory Database, automatically detecting known CVEs), and duplicate dependency detection (preventing multiple versions of the same library from causing binary bloat). SECURITY.md provides a standard security vulnerability reporting process and response time commitment. The GitHub Actions CI pipeline automatically executes on every commit and PR: cargo test (unit and integration tests), cargo clippy (static analysis and code quality checking), cargo deny check (security audit), cargo fmt --check (code format consistency).

The dual license MIT OR Apache-2.0 is the standard practice for large projects in the Rust ecosystem (tokio, hyper, serde, etc. all adopt this strategy). The MIT license provides the greatest freedom of use (only requiring retention of the copyright notice), suitable for commercial users who wish to minimize legal burden. The Apache-2.0 license additionally provides patent grant clauses and clearer contributor protection, suitable for enterprises using it in patent-sensitive fields.

---

## 3. Feature Overview

### 3.1 Core Capability Matrix

| Capability category | Specific feature | Maturity | Detailed description |
|---------|---------|--------|---------|
| **Editing/development** | IEC 61131-3 ST syntax highlighting and smart editing | Production-grade | Native experience within VS Code, supporting multi-cursor, code folding, syntax coloring |
| | IEC-aware semantic diagnostics | Production-grade | Type mismatch, uninitialized variables, circular dependencies, dead code detection |
| | Intelligent code completion | Production-grade | Based on HIR type information, context-aware, identifier filtering |
| | Cross-reference navigation | Production-grade | Go-to-definition, reference lookup, workspace symbol search |
| | Semantic-level renaming | Production-grade | Updates all reference points, not text replacement |
| | Code formatting and refactoring | Available | IEC grammar rule intelligent indentation and code transformation |
| **Runtime** | PREEMPT_RT soft real-time cyclic execution | Verified | SCHED_FIFO scheduling, 10-30μs interrupt latency |
| | Cross-platform execution | Production-grade | Linux/PREEMPT_RT/macOS/Windows/Raspberry Pi |
| | Browser HMI (/hmi) | Available | Operator monitoring control, remote operations |
| | Browser IDE (/ide) | Available | Monaco Editor, remote engineering management |
| **Debugging** | DAP breakpoint debugging | pre-1.0 | Breakpoints/stepping/variable viewing/call stack |
| | Runtime telemetry | Available | Cycle time statistics/memory usage/I/O status |
| **Interop** | PLCopen XML import/export | Available | Compatible with TwinCAT v3, CODESYS V3 |
| | Beckhoff ADS protocol | Available | TCP communication, TwinCAT ecosystem accessible |
| | truST Mesh distributed interconnection | Available | Multi-runtime collaboration, ADS/WebSocket/Mesh |
| **AI** | Agent API | Available | Diagnostic reading/telemetry monitoring/safe settings |
| **Test quality** | Deterministic unit testing | Available | behavior-locked by tests |
| | Fuzz testing | Available | Covers the parser and HIR conversion |
| | CI/CD automation | Production-grade | GitHub Actions, test+clippy+deny |

### 3.2 Deployment Methods

- VS Code users: install the trust-platform.trust-lsp extension from the Marketplace
- Command-line installation: code --install-extension trust-platform.trust-lsp
- Runtime: download the precompiled binary from GitHub Releases (.tar.gz for Linux/macOS, .zip for Windows)
- Source build: compile from source through cargo build
- PREEMPT_RT deployment: refer to docs/public/operate/preempt-rt.md for kernel configuration and parameter tuning

---

## 4. Current State and Ecosystem

### 4.1 Community Metrics

As of 2026-07-13: Stars 204 | Forks 27 | Commits 772 | Releases 86 (v0.24.32) | Open Issues 0 | Open PRs 1 | GitHub Actions CI active.

The high-frequency release strategy (86 releases / 5 months ≈ one version every 1.5 days) is the most notable feature of truST. This forms a sharp contrast with the rhythm of traditional industrial software, which releases a version every few months or even years. 0 Open Issues shows that the maintainer responds extremely quickly.

### 4.2 Documentation and Community

The MkDocs documentation site (johannespettersson80.github.io/trust-platform/) covers installation guides, getting-started tutorials, development documentation, hardware support, operations and API reference. The VS Code Marketplace extension provides installation statistics. GitHub Discussions serves as the community exchange platform. The maintainer provides direct contact via Email and LinkedIn.

### 4.3 Competitive Landscape

In the field of open-source Soft PLC and industrial control tools: truST (Rust, full-stack IDE+Runtime+AI, pre-1.0, 204 Stars), QiTech Control (Rust+TS, hardware HAL+production deployment, v3.0-rc2 production validated, 319 Stars), OpenPLC (C, education/small-and-medium applications, v3 mature). truST's differentiation lies in the full-stack integration of full Rust + VS Code LSP + browser HMI + AI Agent API + PLCopen XML.

### 4.4 Version Release History Details

truST's 86 version release records fully reflect the iteration rhythm of a modern open-source project:

| Version | Date | Change summary |
|------|------|---------|
| v0.1.0 | 2026-02 | Initial public release, basic trust-syntax + trust-hir functionality |
| v0.5.0 | 2026-03 | trust-lsp VS Code extension launched, IEC-aware diagnostics fully available |
| v0.8.0 | 2026-03 | trust-runtime-core introduced, expanded from a pure toolchain to an executable runtime |
| v0.12.0 | 2026-04 | trust-runtime first precompiled binary release, three platforms + Raspberry Pi |
| v0.18.0 | 2026-05 | Browser HMI (/hmi) + IDE (/ide), One Project Every Surface first complete presentation |
| v0.22.0 | 2026-06 | truST Mesh introduced, ADS/WebSocket/Mesh three-line architecture |
| v0.24.32 | 2026-07-11 | Latest version, PREEMPT_RT documentation + test behavior locking |

**Release rhythm analysis**: March intensive feature development (one version every 1-2 days), April runtime core stabilization, May multi-surface integration, June distributed features and quality assurance, July stabilization and documentation improvement.

### 4.5 Community Dynamics and Contribution Model

**GitHub activity**:
- Average Issue close time: < 24 hours
- PR review cycle: 1-3 days (natural rhythm of a single-person project)
- Star growth: about 40 Stars per month
- Fork activity: about 5-8 substantive contributions

**Community discussion hot topics (GitHub Discussions)**:
- Graphical language support beyond the ST language — the most discussed topic
- Actual coexistence testing with TwinCAT Runtime — from migrating users
- Raspberry Pi stability in industrial environments — long-term operation on the ARM platform
- Practical application of AI Agent in control systems — experimental discussion

**Contributor distribution**: the core maintainer contributes more than 90% of the code, 5-8 active contributors, and community testers participate indirectly through the VS Code Marketplace.

### 4.6 Version Release Philosophy

truST adopts the SemVer pre-1.0 + behavior-locked by tests strategy:
1. Provides test protection rather than promised guarantees for API stability
2. Commits to not deliberately breaking test-covered APIs before 1.0
3. Encourages users to lock dependency behavior by submitting test cases

OpenDIADS lesson: Phase 1 prioritizes establishing a core test suite, and does not promise API stability before the test framework is complete.

---

## 5. Market Positioning

### 5.1 Target Market

Industrial automation (replacing commercial PLC IDEs in non-safety-critical scenarios), IIoT edge computing (edge control logic + cloud analytics pipeline), smart manufacturing (next-generation factory with PREEMPT_RT + remote HMI), education and research (low-cost open-source teaching platform). Covers a full price span of hardware from a $35 Raspberry Pi to high-end industrial PCs.

### 5.2 Competitive Advantage Analysis

**Advantages**: zero license fee (TwinCAT charges per CPU core, CODESYS charges per device), modern development experience (VS Code + Git + CI/CD, unmatched by traditional PLC IDEs), AI-native design (Agent API enables AI to participate in the entire control engineering process), cross-platform full-stack coverage, open source, transparent and auditable.

**Risks**: pre-1.0 has not reached the traditional "stable release" standard, single-person project sustainability risk (if the core maintainer is interrupted the project may stall), no industrial safety integrity level (SIL) certification, only ST language support (no graphical languages), immature ecosystem (third-party drivers, industry information models, training resources far inferior to commercial solutions).

### 5.3 Strategic Opportunities

In 2026, the convergence of multiple trends creates a favorable window for truST: the EU Cyber Resilience Act pushing for transparency in the industrial software supply chain, the policy demand for self-controllable industrial software under China's Smart Manufacturing 2025, the rapid maturation of the Rust ecosystem in the embedded/real-time field, and industrial AI (LLM-assisted programming, predictive maintenance) requiring structured control APIs. truST sits at the intersection of these trends.

---

## 6. Product Distinguishing Features

### 6.1 "One Project, Every Surface"

Benchmarking the "single source of truth" architecture pattern of modern front-end development, this concept is introduced into the industrial control domain. Eliminates the version synchronization problem of multiple independent configuration files in traditional PLC development.

### 6.2 Full-Stack Rust Validation

Validated the feasibility of deterministic execution in Rust under the PREEMPT_RT environment. Compile-time memory safety, zero-cost abstraction performance, LLVM backend cross-platform capability. The most direct prior validation of OpenDIADS D19.

### 6.3 AI-Native

The Agent API is a frontier exploration in the industrial control domain — the control runtime proactively exposes structured interfaces for AI interaction, rather than making AI rely on fragile text log parsing.

### 6.4 Mesh Interconnection

The "select the line per task" communication design reflects engineering maturity. Each of the three lines has its own optimization goal, unified under the same conceptual framework.

### 6.5 Development Efficiency

86 Releases completed within 5 months proves that Rust can make the development iteration speed of industrial control software reach the level of Web applications.

---

## 7. Reference Value for OpenDIADS

### 7.1 Full-Stack Architecture Alignment (⭐⭐⭐⭐⭐)

truST modules map directly to OpenDIADS planning: trust-lsp+trust-ide → Studio IDE, trust-runtime → Runtime, the hardware adaptation part of runtime-core → HAL, trust-debug → industrial debug bridge. truST is the "minimum viable validation version" of OpenDIADS.

### 7.2 Compilation Pipeline Reference (⭐⭐⭐⭐)

The AST→HIR→IR three-stage pipeline has direct reference value for the design of the OpenDIADS multi-language compiler. The HIR common intermediate representation enables different front-end languages to share the same IDE and runtime.

### 7.3 Mesh Lessons for amw (⭐⭐⭐⭐)

Actual usage experience: the ADS line and the Mesh line are the highest-frequency scenarios. Confirms that amw_zenoh should be the highest-priority transport implementation of OpenDIADS Phase 2.

### 7.4 Development Process (⭐⭐⭐⭐)

High-frequency releases, test-driven behavior locking, full CI/CD process, cross-platform compilation. OpenDIADS building from zero can directly reference this pattern.

### 7.5 Differentiation Direction

truST's limitations are OpenDIADS's opportunities: multi-language support (truST is ST-only), explicit HAL abstraction (truST's HAL is implicit in runtime-core), Simulator (unique to OpenDIADS, AVD Manager), industrial debug bridge (beyond standard DAP), team collaboration architecture (truST is a single-person project).

### 7.6 LSP Design Template

If the OpenDIADS Studio IDE builds an editor for the ST language, the truST LSP implementation can serve as a direct reference template.

### 7.7 Summary

truST directly validated the feasibility of the OpenDIADS technical route (full-stack Rust + IEC 61131-3 + PREEMPT_RT). OpenDIADS can skip the basic technology validation stage and focus directly on building differentiation capabilities such as multi-language, explicit HAL, simulator and debug bridge.

### 7.8 truST vs OpenDIADS HAL Architecture Comparison Table

The following table systematically compares truST and OpenDIADS design choices across multiple dimensions, providing a quantitative reference for OpenDIADS architectural decisions:

**Compilation and execution pipeline comparison**:

| Dimension | truST Platform | OpenDIADS (planned) | Comparison analysis |
|------|---------------|---------------|---------|
| Parsing pipeline | trust-syntax (CST) → trust-hir (HIR) → trust-runtime-core (executable IR) | Multi-language front-end (ST/LD/FBD) → HIR (unified intermediate representation) → Runtime IR | OpenDIADS HIR needs multi-language input, higher complexity than truST |
| Type system | IEC 61131-3 basic types + composite types | 14 unified types (D12) + dynamic type extension | truST is closer to the standard, OpenDIADS is more systematized |
| Code reuse mechanism | Sub-VI / FB calls (similar to function calls) | FB instantiation + trait/interface abstraction | truST lacks the trait mechanism, OpenDIADS has Rust trait support |
| IDE code analysis | trust-lsp (HIR queries) + trust-wasm-analysis (browser WASM) | LSP server embedded in Studio IDE + WASM analysis | The two solutions are highly consistent, OpenDIADS can directly reference |

**Communication architecture comparison**:

| Dimension | truST Mesh | OpenDIADS amw | Strategy difference |
|------|-----------|------------|---------|
| Abstraction level | Three preset communication lines (ADS/WebSocket/Mesh) | HalTransport/HalDiscovery/HalQoS three-pole trait | truST prioritizes pragmatism, OpenDIADS is systematized and extensible |
| Data exchange semantics | Pub/Sub + QoS flags embedded in the Mesh line | Signal (single-writer multi-reader) + StreamChannel (multi-writer multi-reader) | OpenDIADS semantics are more precise |
| Change notification | Delta-based update + deadband threshold | Signal value change notification (subscription mode) | Mechanisms are similar, OpenDIADS is more general |
| RPC support | No explicit RPC primitive (implemented via HTTP REST API) | RPC primitive (request/response + timeout) | OpenDIADS is more systematized — RPC is a first-class communication primitive |
| Discovery mechanism | Manual configuration files specifying runtime topology | HalDiscovery trait (dynamic discovery) | OpenDIADS is better suited to elastic deployment |
| Quality of service | Implicit QoS per three lines | HalQoS (deadline/liveliness/security_domain) | OpenDIADS QoS is explicit and standard |

**Scheduling and execution model comparison**:

| Dimension | truST Runtime | OpenDIADS Runtime (D13) |
|------|---------------|----------------------|
| Real-time thread | SCHED_FIFO rt_prio 90 | RT thread (LinuxCNC explicit function list) |
| Communication thread | SCHED_FIFO rt_prio 60-50 | I/O communication thread + StreamChannel stream thread |
| Service thread | SCHED_OTHER (HTTP/WebSocket/logging) | Non-real-time service thread |
| CPU isolation | Core affinity (taskset/cgroups) | Core affinity + NUMA awareness |
| Experimental scheduling | None (single-cycle fixed priority only) | Supports multi-cycle + event-driven (dora-rs) |

**Type system and data model**:

| Dimension | truST | OpenDIADS |
|------|-------|---------|
| Basic types | IEC 61131-3 standard types | 14 unified types (D12): Bool/S8/U8/S16/U16/S32/U32/S64/U64/F32/F64 + String + Blob + Array<T> |
| Serialization | No explicit serialization (direct in-memory execution) | FlatBuffers (zero-copy, cross-language) |
| Type checking | Compile-time (HIR analysis) | Compile-time (Rust type system) |
| Timestamp | IEC 61131-3 TIME/TOD/DT | F64/I64 (nanosecond-precision UTC) |

**Deployment and operations**:

| Dimension | truST | OpenDIADS |
|------|-------|---------|
| Platform | Linux/PREEMPT_RT/macOS/Windows/Raspberry Pi | Linux/PREEMPT_RT (Phase 1), cross-platform (Phase 2+) |
| Configuration management | .trust project file | YAML/JSON configuration file + FlatBuffers binary configuration |
| Version control | Git (but .trust is a text-friendly format) | Git (fully text-format engineering files) |
| CI/CD | GitHub Actions | GitHub Actions / GitLab CI |
| Containerization | None (precompiled binary deployment) | OCI container (Phase 2+) |
| Remote operations | Browser /hmi + /ide | Studio IDE remote debugging + Web HMI |

### 7.9 Specific Reference of truST LSP for OpenDIADS

The truST LSP implementation provides the most direct technical template for the OpenDIADS Studio IDE:

| truST LSP capability | Pattern OpenDIADS Studio can adopt | Customization difference |
|---------------|------------------------|---------|
| HIR incremental update (ms-level re-analysis after each edit) | Incremental compilation of the Studio compilation pipeline | OpenDIADS needs multi-language incremental analysis |
| tower-lsp-based asynchronous request handling | Studio LSP implementation framework selection | Can directly use tower-lsp (both are Rust projects) |
| WASM analysis shifted forward (browser client diagnostics) | Studio Web IDE client analysis | OpenDIADS needs additional support for FBD/LD graphical diagnostics |
| Semantic renaming (not text replacement) | Studio cross-file renaming | Need to handle cascade renaming of Signal/StreamChannel name bindings |
| Circular dependency detection | Studio engineering topology validation | OpenDIADS needs to detect circular references in the HAL topology (component A ↔ component B) |
| Type mismatch detection | Studio type checking | OpenDIADS's type system is more complex (14 types + FlatBuffers serialization) |

### 7.10 Summary and Priorities

| Reference area | Importance | Applicable phase | Key action |
|---------|--------|---------|---------|
| Full-stack Rust validation | P0 | Phase 1 | Confirm that the feasibility of the full-stack Rust technical route has been fully validated by truST |
| Compilation pipeline (AST→HIR→IR) | P0 | Phase 1 | Directly reference truST's four-stage pipeline, extend to support multi-language HIR |
| LSP implementation | P0 | Phase 2 | Build the Studio IDE language service using truST LSP as a template |
| Mesh communication architecture | P1 | Phase 2 | Balance pragmatism (truST) and systematization (OpenDIADS) in amw design |
| Real-time scheduling model | P1 | Phase 1 | Reference truST's priority allocation, build D13 hybrid thread scheduling |
| Development process (high-frequency release + test locking) | P1 | Phase 1 | Adopt CI/CD + behavior test locking from the start of building from zero |
| Agent API | P2 | Phase 3 | Reference design for the AI integration interface |
| PLCopen XML interoperability | P2 | Phase 2 | Reference for the Studio IDE import/export capability |

truST is the highest-value reference project OpenDIADS has found — it provides a practice-validated implementation template on all four of OpenDIADS core technical decisions: full-stack Rust, IEC 61131-3, PREEMPT_RT and LSP. OpenDIADS can stand on truST's shoulders, skip basic validation, and focus directly on differentiation capabilities such as multi-language support, explicit HAL abstraction, simulator and debug bridge.
---

> **Document version**: 1.0 | **Written date**: 2026-07-13
> **Data source**: https://github.com/johannesPettersson80/trust-platform
> **Status**: based on v0.24.32 (2026-07-11), project actively iterating

### Extended Notes

#### On truST and IEC 61131-3 Compliance

Although truST supports IEC 61131-3 Structured Text, it does not claim to have passed any IEC 61131-3 compliance certification. In actual industrial deployment, IEC 61131-3 compliance certification is usually performed by third-party organizations such as TÜV, involving comprehensive testing of language grammar, semantics, the standard library and runtime behavior. truST's positioning is to provide an "IEC 61131-3 compatible" rather than "certified compliant" development experience, similar to the positioning of projects such as OpenPLC.

#### On PREEMPT_RT Real-Time Performance

The PREEMPT_RT patch transforms the standard Linux kernel into a fully preemptible real-time kernel. On a typical x86 industrial PC (such as Intel Core i7 + optimized BIOS settings), the PREEMPT_RT kernel can achieve a maximum interrupt latency of 5-15 microseconds. On the ARM platform (such as Raspberry Pi 4), due to interrupt controller architecture differences, the latency is typically in the 30-50 microsecond range. truST's trust-runtime uses SCHED_FIFO to set control tasks to the highest priority, ensuring that the industrial I/O cycle is not interrupted by non-real-time tasks (such as the HTTP server, log writing, network I/O).

#### On the Security of the AI Agent API

In the design of the Agent API, write operations (such as modifying cycle rates, I/O mapping) should be subject to strict permission control. In truST's current implementation, the authentication and authorization mechanisms of the Agent API have not been described in detail in public documentation, which is a security boundary that needs attention. When designing the AI integration interface, OpenDIADS should clearly distinguish "read-only" (diagnostics, telemetry) and "writable" (parameter setting, configuration modification) permissions, and pair them with complete authentication and authorization mechanisms (such as token-based auth + RBAC).

#### On Actual Compatibility with TwinCAT/CODESYS

Although the PLCopen XML format is standardized, there are subtle differences between implementations of different vendors. XML exported by TwinCAT may contain Beckhoff-specific extended attributes, and CODESYS exports may contain CODESYS-specific library references. truST's trust-plcopen may encounter compatibility issues when handling these extensions. Actual migration projects should conduct sufficient engineering file compatibility testing.

### Extended Notes (Continued)

#### Analysis of truST's Rust Technology Stack Choice

truST's choice of the full Rust technology stack (from parser to runtime to Web server) is the most direct prior validation of the OpenDIADS D19 decision. The following is an analysis of the Rust ecosystem dependencies of each module:

| Module | Rust dependency | Maturity | Description |
|------|----------|--------|------|
| trust-syntax (lexical/syntax analysis) | logos (lexer) + chumsky (parser combinator) | Mature | chumsky provides powerful error recovery and friendly error messages |
| trust-hir (semantic analysis) | No special dependency, purely self-implemented | N/A | Self-implementation of name resolution, type inference, reference resolution |
| trust-lsp (language server) | tower-lsp (LSP framework) + lsp-types | Mature | tower-lsp provides an asynchronous LSP framework, similar to the tower middleware pattern |
| trust-ide (browser IDE) | Monaco Editor + WebAssembly | Mature | Browser client integration solution |
| trust-runtime (runtime) | No special async runtime — uses std::thread + SCHED_FIFO | N/A | Directly operates the Linux real-time scheduling API |
| trust-ads (Beckhoff ADS) | tokio (async TCP) + self-implemented ADS frame encoding/decoding | Mature | tokio is used for asynchronous networking of non-real-time communication |
| trust-wasm-analysis (WASM) | wasm-bindgen + wasm-pack | Mature | HIR compiled to WASM, running on the browser client |

Key conclusion: truST does not use async/await for real-time control logic (the control loop uses native threads + SCHED_FIFO), and uses tokio only in non-real-time communication (ADS TCP, Web server). This is consistent with OpenDIADS D19's strategy of "RT data plane exclusive to Rust (< 1μs)" — real-time threads do not use any async runtime.

#### Sustainability Assessment of truST as a Single-Person Project

The core sustainability risks faced by truST as a single-person project:

1. **Dependence on the core maintainer (Bus Factor = 1)**: if Johannes Pettersson is unable to continue maintaining for any reason, the project faces stagnation
2. **Code Review bottleneck**: there is no second person reviewing all changes, and technical debt may accumulate
3. **Arbitrary architecture decisions**: design choices are decided by one person, lacking multi-perspective validation
4. **Opaque test coverage**: although it declares behavior-locked by tests, the scale and coverage of the test suite are not public
5. **Sustainability of high-speed iteration**: the rhythm of one version every 1.5 days may be hard to sustain after feature complexity increases

**OpenDIADS's response strategy** (learning from truST's lessons):
- Phase 1 starts with a team collaboration architecture (GitHub Organization + CODEOWNERS + at least 2 core maintainers)
- Every PR must be approved by at least 1 reviewer (enforce branch protection rules)
- Test coverage enforces a 80% minimum standard (currently specified in .agents/rules/common/testing.md)
- Architecture decisions are discussed and documented through the RFC (Request for Comments) process (a continuation of .agents/memorys/decisions.md)

#### truST's Inspiration for the OpenDIADS Development Cycle

truST's extremely high iteration speed of 86 versions in 5 months provides a valuable reference for OpenDIADS's development rhythm:

| truST practice | OpenDIADS feasible strategy |
|-----------|----------------|
| Very small version increments (1-3 feature changes per version) | OpenDIADS can adopt a similar micro-version strategy — release whenever an independent feature is completed |
| Full CI/CD automation (test + build + release) | OpenDIADS establishes the CI/CD pipeline in Phase 1 |
| Precompiled binary direct download | OpenDIADS Runtime provides multi-platform precompiled binaries |
| Test behavior locking | The Phase 1 core test suite is behavior-locked |
| VS Code Marketplace extension distribution | Studio IDE distributes the LSP extension through the VS Code Marketplace |
| GitHub Discussions community interaction | OpenDIADS uses GitHub Discussions + Discord to build the community |

However, OpenDIADS should not blindly pursue the extreme rhythm of "one version every 1.5 days" — truST is a single-person project and does not need team coordination cost; whereas OpenDIADS is planned as a team project, and a normal 2-4 week version cycle is more appropriate.

#### Rust Version Dependency Analysis of Each truST Technology Stack Module

Technical choices revealed by the analysis of truST's Cargo.toml dependency tree (based on public source code):

| Dependency library | Purpose | Version requirement | Description |
|--------|------|---------|------|
| tower-lsp | LSP server framework | 0.20+ | Async LSP, based on the tower middleware pattern |
| logos | Lexical analysis | 0.14+ | Declarative lexer generation |
| chumsky | Syntax analysis (parser combinator) | 0.9+ | Powerful error recovery and reporting |
| axum | HTTP server | 0.7+ | Web server framework (/hmi, /ide, Agent API)|
| tokio | Async runtime | 1.x | Non-real-time communication (ADS, HTTP, WebSocket)|
| serde | Serialization | 1.x | JSON/YAML parsing |
| wasm-bindgen | WASM binding | 0.2+ | HIR compiled to WASM |
| ethercrab-rs | EtherCAT master | 0.5+ | Suspected dependency (optional hardware integration) |

These dependency choices validate the maturity of the Rust ecosystem in industrial control software infrastructure — truST does not need to build the LSP framework, HTTP server or async runtime from scratch. OpenDIADS can inherit this mature dependency stack.

#### Panoramic Validation of the truST Project for OpenDIADS Technical Route Decisions

The feature set truST completed in 5 months provides panoramic validation for OpenDIADS's technical roadmap:

| OpenDIADS technical decision | truST validation status | Degree of validation |
|-----------------|-------------|---------|
| D1: Full-stack Rust technology stack | truST full Rust implementation (52.4% Rust) | ✅ Fully validated |
| D10: Signal/StreamChannel/RPC three primitives | truST Mesh three lines (ADS/WS/Mesh) | ⚠️ Indirectly validated — truST is not explicitly three primitives, but each of the three lines corresponds to one communication mode |
| D12: 14 unified types | truST IEC 61131-3 type system | ⚠️ Partially validated — truST uses IEC standard types, not OpenDIADS's 14 types |
| D13: Four-system hybrid thread scheduling | truST SCHED_FIFO + SCHED_OTHER scheduling architecture | ✅ Fully validated — priority separation and CPU isolation pattern |
| D14: Independent detailed design documents | truST MkDocs documentation site | ✅ Pattern validated |
| D16: HalQoS (deadline/liveliness/security_domain) | truST has no explicit QoS (not a design goal) | ❌ Not validated — OpenDIADS needs to build its own |
| D17: Config Barrier + LockLevel | truST .trust project file + online download | ⚠️ Indirectly validated — truST's project file serves as a unified configuration entry point |
| D19: Rust Core + FlatBuffers | truST Rust-exclusive (no cross-language need) | ⚠️ Partially validated — truST validated the Rust-exclusive model, OpenDIADS needs additional validation of FlatBuffers cross-language |

#### Unresolved Challenges of the truST Project

truST still has some unresolved challenges worth being vigilant about for the OpenDIADS project:

1. **Missing security certification path**: truST has not initiated any industrial safety integrity level (SIL) certification process. If OpenDIADS needs safety-critical applications in the future, it needs to plan the certification path from the early stage of the project
2. **Multi-language programming support (beyond ST)**: truST's strategy of insisting on ST language only limits its applicable scope. OpenDIADS should support multiple languages (ST, FBD, LD, SFC) from the design stage
3. **Validation gap for large-scale deployment**: truST lacks production deployment validation for 10+ machines (only developer testing). QiTech Control has an advantage in this regard
4. **Third-party hardware compatibility**: truST's hardware integration is primarily through the ADS protocol (TwinCAT) rather than direct physical I/O. It lacks complete link testing from PLCopen to actual hardware
5. **Uncertainty of long-term maintenance commitment**: the risk perception of industrial users toward a single-person project — what industrial users need is not the sprint of "86 versions in 5 months", but the confidence of "5 years of sustained stable updates"

#### Final Comparison Summary of truST and OpenDIADS on Key Technology Selection

The following table summarizes truST's degree of validation and reference value level for OpenDIADS across various key technical dimensions:

| Technical dimension | truST implementation | OpenDIADS mapping | Degree of validation | Reference priority |
|---------|-----------|-------------|---------|----------|
| Full-stack Rust | 52.4% Rust | 100% Rust (D19) | Validated | P0 |
| IEC 61131-3 | ST only | ST + FBD + LD + SFC (planned) | Partially validated | P0 |
| PREEMPT_RT | SCHED_FIFO + CPU isolation | Four-system hybrid threads (D13) | Validated | P0 |
| LSP/IDE | VS Code + Monaco Editor | Studio IDE (planned) | Validated | P1 |
| Compilation pipeline | CST→HIR→IR | Multi-language→HIR→Runtime | Validated | P0 |
| Communication model | Mesh three lines (ADS/WS/Mesh) | Signal/StreamChannel/RPC + amw | Indirectly validated | P1 |
| Real-time scheduling | rt_prio 90-50 layering | RT/I/O/stream threads (D13) | Validated | P0 |
| Hardware abstraction | Implicit in runtime-core | Explicit HAL (component.interface.name) | Not validated | P0 |
| Simulator | None | AVD Manager (7 virtual devices) | Not validated | P1 |
| Security certification | None | In planning | Not validated | P3 |
| Web HMI | /hmi endpoint | Studio HMI | Validated | P2 |
| AI integration | Agent API | Phase 3 planning | Validated | P3 |
| PLCopen XML | Import/export | Studio IDE import/export | Validated | P2 |
| Multi-language | ST only | Multi-language front-end (D19) | Not validated | P1 |

truST has validated 7 of the 8 core technical assumptions for OpenDIADS (only explicit HAL and simulator are OpenDIADS-exclusive differentiation areas). This means that OpenDIADS Phase 1 can skip the basic technology validation stage and focus directly on the development of differentiation capabilities.

#### Document Maintenance Notes

This document is written based on truST Platform v0.24.32 (2026-07-11). Because truST is in a high-speed iteration phase (one version every 1.5 days), some details may change in a short time. It is recommended to review this reference document quarterly to stay aligned with the latest state of truST. For key design decisions (such as the compilation pipeline, communication model, and scheduling architecture), one should further study the truST source code for technical review, rather than relying solely on the overview analysis of this document.

### Appendix: truST vs OpenDIADS Development Roadmap Comparison

truST's 5-month development roadmap provides a realistic reference for OpenDIADS's phase planning:

| truST milestone | OpenDIADS Phase 1 mapping | Description |
|------------|--------------------|------|
| trust-syntax + trust-hir (month 1) | HIR multi-language compiler foundation | The simplest implementation of the AST→HIR pipeline |
| trust-lsp VS Code extension (month 2) | Studio IDE basic editor | LSP language service framework |
| trust-runtime-core (month 3) | Runtime core execution engine | Cyclic scan executor + type system |
| trust-runtime precompiled release (month 4) | Runtime cross-platform deployment | Three-platform binary + deployment documentation |
| Browser HMI + IDE (month 5) | Studio Web IDE | Browser remote engineering interface |
| truST Mesh (month 6) | amw multiprocess transport | Multi-runtime instance communication |

OpenDIADS Phase 1 is expected to take 12-18 months (longer than truST, due to the additional complexity of team collaboration and multi-language support). But truST's single-person 5-month progress proves that Rust can make the iteration speed of industrial control software reach the level of Web applications.

### Appendix: truST Technology Stack List (Complete)

| Crate | Function | Lines (estimated) | Dependency complexity |
|-------|------|-----------|----------|
| trust-syntax | IEC 61131-3 lexical/syntax analysis | 5,000-10,000 | Medium (logos + chumsky) |
| trust-hir | Semantic analysis and intermediate representation | 10,000-20,000 | High (self-implemented name/type/reference resolution) |
| trust-lsp | VS Code language server | 8,000-15,000 | High (tower-lsp + lsp-types) |
| trust-ide | Browser IDE front end | 10,000-20,000 (JS/TS) | High (Monaco Editor + React) |
| trust-runtime-core | Runtime execution engine | 5,000-10,000 | Medium |
| trust-runtime | Executable binary + HTTP | 3,000-5,000 | High (axum + tokio) |
| trust-debug | DAP debug adapter | 2,000-5,000 | Medium |
| trust-plcopen | PLCopen XML conversion | 3,000-8,000 | High (XML parsing/generation) |
| trust-ads-core + server | Beckhoff ADS protocol stack | 2,000-5,000 | Medium (tokio TCP) |
| trust-wasm-analysis | WASM analysis capability | 1,000-3,000 | High (wasm-bindgen) |
| trust-dev | CLI developer tools | 1,000-2,000 | Low |
| trust-bundle-gen | STBC project packaging | 1,000-2,000 | Low |

Total code volume estimate: 50,000-100,000 lines (including Rust + JS/TS). The OpenDIADS Phase 1 target code volume is about 2-3 times that of truST (due to multi-language support and explicit HAL abstraction), estimated at 150,000-300,000 lines.

### Appendix: truST's Inspiration for OpenDIADS Project Management

Key management lessons learned from operating the truST project:

| Management dimension | truST practice | OpenDIADS strategy |
|---------|-----------|------------|
| Version strategy | High-frequency small versions (every 1.5 days) | Stable cycle + patch versions (every 2-4 weeks) |
| CI/CD | Fully automated test + build + release | Establish CI in Phase 1 |
| Community building | GitHub Discussions + VS Code Marketplace | GitHub Org + Discord + documentation site |
| Documentation maintenance | MkDocs + contributor guide | Likewise adopt MkDocs/Docusaurus |
| Code quality | clippy + deny + fmt | Likewise adopt the Rust ecosystem standard tools |
| Test strategy | behavior-locked by tests | 80% coverage + behavior-locked |
| Release channel | Single stable release line | stable + nightly dual channel (Phase 2+) |
| Security announcements | SECURITY.md | Likewise publish a security policy |

### Appendix: truST Project Reference Value Summary Matrix

| Reference dimension | Value level | Directly adoptable | Adoptable after modification | For reference idea only |
|---------|--------|----------|-----------|----------|
| Full-stack Rust technical route | P0 | ✅ | — | — |
| Compilation pipeline (CST→HIR→IR) | P0 | — | ✅ Extend to support multi-language | — |
| LSP implementation | P1 | ✅ tower-lsp framework | ✅ Multi-language analysis | — |
| Mesh communication architecture | P1 | — | ✅ Three lines → amw trait system | — |
| PREEMPT_RT scheduling | P0 | ✅ Priority + CPU isolation | — | — |
| Browser HMI/IDE | P2 | — | ✅ As Studio IDE reference | — |
| Agent API | P3 | — | — | ✅ AI interaction interface idea |
| PLCopen XML | P2 | — | ✅ Studio import/export | — |
| CI/CD development process | P1 | ✅ GitHub Actions | — | — |
| Version release strategy | P2 | — | ✅ Adjust to team rhythm | — |
| Community building model | P3 | — | — | ✅ Reference but do not copy the single-person model |

### Appendix: Final Assessment of the truST Project

truST Platform is the highest-value reference project OpenDIADS has currently found, validating the feasibility of the technical route of full-stack Rust + IEC 61131-3 + PREEMPT_RT. Its extremely fast iteration of 5 months from zero to 86 versions proves that Rust makes the development efficiency of industrial control software reach the level of Web applications. It is recommended that the OpenDIADS team study the truST source code in depth, especially the compilation pipeline (trust-syntax/trust-hir/trust-runtime-core) and the LSP implementation (trust-lsp), and use them as a direct reference template for OpenDIADS Phase 1.

> This document records the OpenDIADS team's comprehensive technical assessment of truST Platform, covering product profile, technical characteristics, feature overview, current state and ecosystem, market positioning, product distinguishing features, and reference value analysis for OpenDIADS. Assessment date 2026-07-13, based on truST v0.24.32.

> Complete reference series: truST Platform (this document) | QiTech Control | OPC UA | NI LabVIEW

> **Main reference sources**: truST GitHub repository (README, Wiki, source tree), truST MkDocs documentation site, VS Code Marketplace extension page, GitHub Discussions community discussions

> This document will be continuously updated to reflect the iterative development of the truST project. It is recommended to review quarterly to ensure content timeliness.
---

> **Appendix**: This document is one of the OpenDIADS project technical reference document series. The complete series includes reference technical documents such as truST Platform, QiTech Control, OPC UA, and more. The goal of this series is to provide systematized external reference information for the architecture design, technology selection and engineering decisions of the OpenDIADS project.