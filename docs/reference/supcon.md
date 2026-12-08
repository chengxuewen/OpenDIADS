# Supcon Technology SUPCON (ECS-700 / UCS)

## 1. Product profile

### 1.1 Basic company information

- **Full name**: Supcon Technology Co., Ltd.
- **Headquarters**: Binjiang District, Hangzhou, Zhejiang Province
- **Founded**: 1993 (predecessor: Zhejiang University Industrial Automation Company); formally registered in 1999
- **Founder / key figure**: Chu Jian (former vice president of Zhejiang University, an authority in the Chinese industrial automation field)
- **Listing**: IPO on the STAR Market in November 2020, ticker 688777
- **FY2024 revenue**: ¥9.139 billion (about $1.27 billion), up 6.02% year over year
- **FY2025 revenue**: ¥8.073 billion (preliminary figures), down 11.66% year over year (affected by the macroeconomic environment and weak downstream demand)
- **2024 net profit excluding non-recurring items**: ¥1.038 billion, first time above the ¥1 billion mark
- **2025 net profit attributable to parent**: ¥441 million (down 60.48% year over year, including goodwill impairment and other factors)
- **Employees**: about 7,000+ worldwide (including nearly 300 overseas)
- **Global footprint**: 50+ countries and regions, 21 overseas subsidiaries, 30,000+ customers served
- **Core business**: process industry automation (DCS/SIS/PLC), industrial software, automation instrumentation, smart manufacturing solutions, industrial AI

### 1.2 Product positioning and core value proposition

Supcon Technology is the outright leader of the Chinese DCS (Distributed Control System) market. Its core value proposition is:

- **Full-stack domestic, autonomous and controllable**: from the main control chip (Loongson) and the operating system (Kylin V10) to control algorithms and engineering configuration software, forming a closed domestic technology ecosystem
- **"1+2+N" smart factory architecture**: 1 plant operating system (supOS) + 2 automation platforms (DCS/SIS) + N industrial APPs
- **"4+1" product technology system**: 4 data platforms (PRIDE, PlantMate, SES, Q-Lab) + 1 industrial AI engine (TPT)
- **Leap from automation to intelligence**: proposed the "All in AI" strategy; released the world's first process-industry time-series large model TPT and the universal control system UCS
- **Open ecosystem strategy**: supports international standards such as OPC UA, Modbus, PROFIBUS/PROFINET, EtherNet/IP, FF, HART, and actively joined OPAF (Open Process Automation Forum)

### 1.3 Product line overview

| Product series | Positioning | Key characteristics |
|---------|------|---------|
| **ECS-700** | Large high-end DCS | Full redundancy, 16 control domains, 65,000 points per domain, 20ms fast cycle support |
| **UCS (Nyx)** | New-generation universal control system | Software-defined, fully digital, cloud-native architecture, minimalist "cloud-network-device" architecture |
| **TCS-900** | Safety Instrumented System (SIS) | TÜV Rheinland SIL3 certification, Triple Modular Redundancy (TMR) |
| **TCS-500** | Small and medium safety systems | Cost-effective SIL2/SIL3 solutions |
| **JX-300XP** | Small and medium DCS | Compact design, suited to small and medium-scale applications |
| **OMC** | Intelligent operation management and control | Integrates DCS + supOS + AIoT + model prediction; targets autonomous operation |
| **APC-Suite** | Advanced process control | Model predictive control, multivariable optimization |
| **PlantMate** | One-stop industrial service platform | Online mall + offline 5S stores, shared spares reserves, industrial SaaS |
| **supOS** | Plant operating system | Industrial OT/IT converged data platform, supports cross-system integration |
| **TPT** | Time-series pre-trained large model | Generative industrial AI, unified prediction/optimization/control |

### 1.4 Key development milestones

| Year | Milestone |
|------|--------|
| 1993 | Predecessor Zhejiang University Industrial Automation Company founded |
| 1999 | Supcon Technology formally registered |
| 2005 | WebField ECS-100 DCS released |
| 2010 | ECS-700 large DCS first released |
| 2012 | TCS-900 SIS system certified to TÜV SIL3 |
| 2017 | supOS plant operating system 1.0 released |
| 2020 | STAR Market listing (688777) |
| 2023 | Domestic DCS market share 37.8%, No. 1 for 13 consecutive years |
| 2024 | Released the world's first UCS (Nyx) and the time-series large model TPT |
| 2024 | Domestic DCS market share 40.4% (chemicals 63.2%, petrochemicals 56.2%) |
| 2025 | Domestic DCS market share 45.1%, No. 1 for 15 consecutive years; SIS market share 31.4%, No. 1 for 4 consecutive years |
| 2025 | TPT 2 released, with scaled deployment in 13 industries |

---

## 2. Technical characteristics

### 2.1 ECS-700 system architecture

ECS-700 uses a **four-layer network architecture + full redundancy design**:

```
┌──────────────────────────────────────────────────────────┐
│                Enterprise Management Network (MNET)      │
│           ERP / MES / Enterprise Info Systems            │
├──────────────────────────────────────────────────────────┤
│                Process Information Network (Pnet)        │
│          Data Server / History Server / Mgmt Terminal    │
├──────────────────────────────────────────────────────────┤
│                Process Control Network (SCnet)           │
│    ┌─────────┐  ┌─────────┐  ┌─────────┐                 │
│    │Eng.Stn  │  │Operator │  │ Config  │                 │
│    ├─────────┤  └─────────┘  └─────────┘                 │
│    │         │       ↑ SCnet A/B (redundant 100Mbps)     │
│    │Domain n │       │                                   │
│    │         │  ┌────┴────┐                              │
│    │ ┌──────┐│  │CtrlStn60│  ← 1-60 control stations per  │
│    │ │ Ctrl │◄──┤ FCU712-S│      control domain           │
│    │ │1:1Red│  └────┬────┘                              │
│    │ └──────┘│       │ E-BUS (extended I/O bus, 100Mbps) │
│    │         │       ▼                                   │
│    │ ┌──────┐│  ┌──────────┐                             │
│    │ │ I/O  ││  │I/O Conn  │ (COM711-S)                  │
│    │ │ Red. ││  └────┬─────┘                             │
│    │ │      ││       │ L-BUS (local I/O bus)              │
│    │ └──────┘│       ▼                                   │
│    │         │  ┌────────┬───────┬─────┐                 │
│    │         │  │I/O Rack1│I/O Rack2│... │I/O Rack4│     │
│    │         │  └────────┴───────┴─────┘                 │
│    └─────────┘                                           │
├──────────────────────────────────────────────────────────┤
│                Fieldbus layer                            │
│    PROFIBUS / PROFINET / FF / HART / Modbus / EtherNet/IP│
└──────────────────────────────────────────────────────────┘
```

#### Key architecture parameters

| Dimension | Specification |
|------|------|
| Maximum control domains | 60 (ECS-700X extends further) |
| Max control stations per domain | 60 |
| Max operator stations per domain | 60 |
| Tag capacity per domain | 65,000 points |
| Controller model | FCU712-S (4000 I/O) / FCU711-S (2000 I/O) |
| Controller CPU | 32-bit tri-core cooperative processing architecture |
| Scan cycle | 20ms (fast) / 50ms / 100ms (basic) / 200ms / 500ms / 1s |
| SOE (Sequence of Event) accuracy | 0.5ms |
| Redundancy mode | 1:1 hot standby (Hot-Standby) |
| Redundancy switchover time | < 1 scan cycle |
| Controller memory | 16MB (4MB user program + 2MB data) |
| AI capacity per control station | 1,000 (FCU711) / 2,000 (FCU712) |
| AO capacity per control station | 500 (FCU711) / 1,000 (FCU712) |
| DI capacity per control station | 2,000 (FCU711) / 4,000 (FCU712) |
| DO capacity per control station | 1,000 (FCU711) / 2,000 (FCU712) |
| Control loops per control station | 500 |
| I/O bus type | E-BUS (extended, 100Mbps industrial Ethernet) + L-BUS (local) |
| Process control network | SCnet A/B, redundant 100Mbps industrial Ethernet |

### 2.2 Control network topology

The control network design of ECS-700 reflects the typical layered redundant architecture of a large DCS:

- **SCnet (process control network)**: dual redundant industrial Ethernet (100Mbps) connecting engineering stations, operator stations, data servers and control stations. Carries real-time data transmission and configuration download.
- **E-BUS (extended I/O bus)**: redundant Ethernet (100Mbps) between the controller and remote I/O connection modules. Supports star, ring and bus topologies.
- **L-BUS (local I/O bus)**: communication bus between the I/O connection module and local I/O modules. Dual redundant design.
- **SOnet (safety network)**: dedicated safety communication network (SafeEthernet) for TCS-900 SIS. Physically isolated from SCnet.
- **Pnet (process information network)**: gigabit Ethernet connecting data servers and history servers to upper-level management systems (MES/ERP).
- **MNET (management network)**: enterprise-level network connecting ERP/Business Intelligence and similar systems.

#### OpenDIADS relevance analysis: internal control system communication model

The SCnet communication pattern between operator stations and control stations in ECS-700 essentially corresponds to the **StreamChannel** primitive of the OpenDIADS HAL:
- Operator stations continuously subscribe to real-time process variables (PV) from multiple control stations
- The data stream is time-serialized, buffered, multi-writer multi-reader
- SCnet network load is kept within 30% to ensure determinism

The controller-to-I/O communication inside a control station (L-BUS) corresponds to the HAL **Signal** primitive:
- The controller polls I/O modules for the latest sampled values
- Single-writer multi-reader, latest-value overwrite pattern
- No buffer queue needed; old values are overwritten directly

Downstream control commands from operator stations (setpoint changes, on/off control) correspond to the HAL **RPC** primitive:
- The operator performs a one-shot control action
- Requires confirm/response semantics
- Permission verification and operation auditing

### 2.3 Redundancy model

The redundancy design of ECS-700 is a classic reference for industrial DCS:

| Redundancy level | Implementation | Switchover time |
|---------|---------|---------|
| Power redundancy | Dual 24VDC, load balancing, 3000Vrms isolation voltage | 0ms (simultaneous supply) |
| Controller redundancy | 1:1 hot standby, dual-machine synchronization over a 10Mbps redundancy channel | < 1 scan cycle |
| Network redundancy | SCnet A/B dual networks in parallel, E-BUS dual bus | Network self-healing |
| I/O module redundancy | Paired redundant base, both modules working simultaneously | Bumpless switchover |
| Operator station redundancy | Multiple operator stations back each other up | Immediate switchover |
| History station redundancy | Dual history data servers | Automatic synchronization |

**Key characteristics**:
- All components support redundant configuration, with no Single Point of Failure
- I/O modules support Hot Swap
- Fault diagnosis reaches Channel-Level Fault Diagnosis
- Output modules enter a preset safe state (Fail-Safe) on network failure

### 2.4 Real-Time Guarantees

| Metric | Value | Condition / precondition |
|------|------|-----------|
| Minimum control period | 20ms | Fast logic control tasks |
| Basic control period | 100ms | Standard PID control loops |
| SOE event recording accuracy | 0.5ms | IRIG-B clock synchronization |
| Controller CPU load | < 40% (recommended) | Under fully populated I/O load |
| Data network load | < 20% | Under normal operating conditions |
| Memory headroom | about 30% | Controller running normally |
| Power supply headroom | > 40% | Design margin |
| End-to-end communication latency | < 1ms | Supcon proprietary deterministic real-time Ethernet protocol |

**Verification methods**:
- Controller load is checked via online monitoring on the engineering station
- SOE accuracy is verified with GPS/BeiDou time synchronization + IRIG-B code time comparison
- Network load is collected from switch port statistics via SNMP
- End-to-end latency is verified with the proprietary deterministic Ethernet protocol + Wireshark packet capture

### 2.5 Programming languages and engineering environment

ECS-700 fully conforms to the **IEC 61131-3** standard and supports the following programming languages:

| Language | English | Use |
|------|------|------|
| FBD | Function Block Diagram | Continuous process control (PID loops, analog processing) |
| LD | Ladder Diagram | Logic interlocking, discrete control |
| ST | Structured Text | Complex calculations, data processing |
| SFC | Sequential Function Chart | Sequential control, batch recipes |

**Engineering development environment characteristics**:
- **Multi-engineer collaborative configuration**: the distributed configuration platform lets multiple people manage one project simultaneously within their respective permission scopes
- **Online single-point download**: supports bumpless online modification and incremental download
- **Configuration integrity management**: version control, permission management, operation traceability
- **Virtual plant simulation**: offline simulation of the complete control logic and HMI pages (similar to the HOLLiAS Virtual-Plant)
- **Automatic hardware configuration generation**: reduces manual configuration error rates

### 2.6 Communication protocol support

| Protocol | Role | Interface form |
|------|------|---------|
| Modbus RTU/ASCII/TCP | Serial/Ethernet communication | COM741-S serial communication module (4× RS232/485) |
| PROFIBUS-DP/PA | Process fieldbus | COM721-S PROFIBUS master module |
| FF (Foundation Fieldbus) | Foundation Fieldbus | AM712-S FF interface module |
| HART | Smart instrument access | AI711-H / AO711-H HART modules |
| EtherNet/IP | Industrial Ethernet | Supported via communication modules |
| PROFINET | Industrial Ethernet | Supported via communication modules |
| OPC DA/UA | Data exchange | Software interface (OPC Server) |
| OPC UA | Industry 4.0 interoperability | Native support in OMC / UCS |
| DDE/ODBC | Desktop data exchange | Legacy Windows interface |

### 2.7 TCS-900 safety instrumented system architecture

TCS-900 is a safety system independent of the ECS-700 BPCS (Basic Process Control System):

- **Architecture**: Triple Modular Redundancy (TMR)
- **Voting mechanism**: supports 3-2-0 / 3-3-2-0 degraded modes
- **Certification**: TÜV Rheinland certified, IEC 61508 SC3 / SIL3
- **Isolation design**: physical isolation between safety loops and non-safety loops
- **Safety network**: SafeEthernet (dedicated safety network independent of SCnet)
- **Integration with DCS**: shares the HMI with ECS-700 over the safety Ethernet; operators can view DCS and SIS data simultaneously
- **Programming languages**: FBD / LD / ST (restricted safety subset), conforming to IEC 61131-3 + IEC 61511

---

## 3. Function overview

### 3.1 Process control functions

- **Standard PID control**: proportional/integral/derivative control, supporting feedforward, cascade, split-range, ratio and other control strategies
- **Advanced process control (APC-Suite)**: model predictive control (MPC), multivariable optimization, soft sensing
- **Logic interlocking**: process interlock protection logic implemented in LD/FBD
- **Sequential control**: batch/recipe control implemented in SFC
- **Matrix Control (domain-partitioned control)**: matrix-style partitioned control and real-time cross-domain data communication management, suited to large integrated complexes
- **Fast logic control**: 20ms high-speed scan cycle, suited to fast protection loops

### 3.2 HMI/SCADA functions

- **Flow diagram display**: multi-level zoom, multi-layer nesting, dynamic symbols, trend overlay
- **Trend recording**: real-time trends + historical trends, with configurable sampling interval and storage policy
- **Alarm management**: multi-level alarm priorities, alarm filtering, alarm suppression (Shelving), alarm auditing
- **One-click navigation**: jump from the process picture to tag details, trends, logic diagrams, faceplates and alarm help
- **Operation permission management**: role-based access control (RBAC), configurable down to picture level, control command level and device level
- **SOE (Sequence of Event) event sequence recording**: 0.5ms accuracy, for incident root-cause analysis
- **Host security guard**: whitelist mechanism preventing execution of unauthorized programs

### 3.3 Historical data and reports

- **History data server**: redundant configuration, up to 10,000 recorded points per server
- **Data compression**: Swinging Door algorithm, compression ratio up to 20:1
- **Reporting system**: daily/weekly/monthly/yearly reports, Excel integration
- **ODBC interface**: connects to third-party BI tools through the standard ODBC interface

### 3.4 Device management (AMS)

- **HART device management**: remote configuration and diagnostics of HART devices via the AI711-H / AO711-H modules
- **FF device management**: the AM712-S module monitors FF instrument status
- **Control cabinet environmental monitoring**: cabinet temperature and humidity, supply voltage, fan status
- **Online diagnostics**: I/O modules support channel-level fault diagnosis and online replacement
- **PlantMate 5S store system**: offline 5S stores + online mall, providing shared spares reserves, demand dispatching, industrial SaaS and other services

### 3.5 Advanced control and optimization

| Function module | Description |
|---------|------|
| APC-Suite | Model predictive control (MPC), multivariable constrained optimization |
| Soft sensing | Data-driven online prediction of quality indicators |
| Loop performance monitoring | Control loop performance assessment, oscillation detection, valve stiction diagnosis |
| Online optimization (RTO) | Real-time economic optimization, closed-loop with APC |
| Energy management | Energy monitoring and optimization for key equipment |

### 3.6 New-generation intelligent operation management and control system (OMC)

OMC (Intelligent Operation Management & Control) is Supcon's integrated innovation built on the traditional DCS:

- **Architecture concept**: "open, intelligent" — supOS plant operating system + industrial APP ecosystem
- **One network to the end**: advanced industrial network achieving "one network to the end" from operator station to sensor, supporting combined power + communication
- **Plant operating system + industrial APPs**: a unified data soft bus that containerizes control logic, operating experience and industry knowledge into reusable industrial APPs
- **Autonomous operation**:
  - **One-click startup/shutdown**: fuses SOP (Standard Operating Procedure) procedures with expert experience
  - **Automatic load changes**: fuses process mechanism knowledge to raise and lower load automatically and quickly
  - **"Unmanned operation"**: the goal is "fewer people" and ultimately "no people" for normal operation
- **Hardware/software decoupling**: full-process automated point tagging, with all stages proceeding in parallel

### 3.7 TPT industrial time-series large model

TPT (Time-series Pre-trained Transformer) is Supcon's flagship innovation in industrial AI:

- **Model architecture**: a time-series prediction model based on Generative AI
- **Training data**: massive production, operation, process, equipment and quality data
- **Three core capabilities**:
  - **Multi-Ability**: unified simulation, prediction and control tasks
  - **Generalized**: adaptive across units and operating conditions
  - **Reliable**: combined with First Principles, usable in closed loop
- **Application results** (taking PetroChina Yulin Chemical's ethylene plant as an example):
  - Anomaly early-warning accuracy 99.79%
  - Load-up time shortened by 4-5 hours
  - Per-furnace ethylene yield improved by 0.373%, net annual benefit ¥3.155 million per furnace
- **2025 progress**: TPT 2 released, covering 13 industries and entering scaled application
- **TPT 2 new features**: SCOPES capability matrix (Simulation, Control, Optimization, Prediction, Evaluation, Statistics), MoE (Mixture of Experts) architecture, support for agent-based deployment

- **TPT 2 upgrade points**:
  - Upgraded from "one model per scenario" to the unified paradigm of "TPT + 1 software"
  - Multi-expert collaborative inference based on the MoE architecture
  - Supports generating industrial agents through natural-language interaction
  - Deep integration with First Principles to ensure inference reliability
  - The six-dimensional SCOPES capability matrix covers simulation, control, optimization, prediction, evaluation and statistics
- **Business model innovation**:
  - TPT enables a paradigm shift from "N models + N applications" to "TPT + 1 software"
  - 622 customers signed subscription memberships in 2024; SaaS delivery lowers customers' initial investment
  - Breakthrough applications achieved at 40+ enterprises

### 3.8 System security and network security

- **Controller built-in firewall**: protocol whitelist + deep packet inspection
- **Access device authentication**: identity verification of control-layer network devices
- **Host security guard**: whitelist mechanism blocking execution of unauthorized programs
- **Information security compliance**: conforms to the IEC 62443 industrial network information security standard
- **Security auditing**: full operation audit records with traceability
- **MLPS Level 3**: meets China's Multi-Level Protection Scheme Level 3 requirements

---

## 4. Current status and ecosystem

### 4.1 Latest product versions (as of 2026 Q2)

| Product | Current version/status |
|------|-------------|
| ECS-700 | Latest ECS-700X iteration, supports Loongson processors + Kylin V10 |
| UCS (Nyx) | First released June 2024; in 2025 entered validation with customers in multiple countries, including Saudi Aramco |
| TPT | TPT 2 released globally in August 2025 |
| supOS | Continuously iterated; has accumulated 200+ industrial APPs |
| TCS-900 | Continues to lead the petrochemical/chemical SIS market |
| OMC | Released in 2023; deployed at multiple process plants |

### 4.2 Market position (2025 data)

| Metric | Data |
|------|------|
| Domestic DCS market share | **45.1%** (No. 1 for 15 consecutive years, MIR Databank) |
| Chemicals DCS market share | **68.5%** |
| Petrochemicals DCS market share | **59.4%** |
| Domestic SIS market share | **31.4%** (No. 1 for 4 consecutive years, gongkong.com) |
| Overseas revenue share | about 8% (2024: ¥749 million, up 118% year over year) |
| Cumulative customers served | 30,000+ |
| Countries covered | 50+ |

It ranks first in DCS market share across all five major industries of chemicals, petrochemicals, metallurgy, papermaking and building materials.

### 4.3 Main industry depth

| Industry | Standing | Typical applications |
|------|------|---------|
| Petrochemicals | Share 68.5% (chemicals) / 59.4% (petrochemicals) | 10-million-ton refining-chemical integration, ethylene cracking, PTA |
| Coal chemicals | Leader | Coal-to-liquids, coal-to-olefins, coal-to-ethylene glycol |
| Power | Major mid-market supplier | Thermal power DCS+DEH, nuclear conventional island |
| Pharmaceuticals | Important player | FDA-compliant batch management systems |
| Metallurgy | No. 1 DCS market share | Blast furnace, converter automation |
| Papermaking | No. 1 DCS market share | Full-process automation |
| Building materials | No. 1 DCS market share | Cement production line DCS |
| Baijiu brewing | Emerging stronghold | New orders in the baijiu industry exceeded ¥200 million in 2024 |

### 4.4 Internationalization progress

- **Overseas subsidiaries**: 21 (Singapore, Saudi Arabia, Kazakhstan, Japan, Canada, Thailand, etc.)
- **Overseas team**: nearly 300 people
- **Overseas 5S stores**: newly added in Thailand, Canada, etc.
- **Flagship projects**:
  - Control system for the world's largest seawater desalination project in Saudi Arabia
  - Wireless temperature-vibration monitoring system for Holcim in Switzerland
  - First overseas Nyx UCS order in Sweden
  - Pipeline project for Algeria's national oil and gas company
  - Successfully shortlisted as a qualified supplier for Abu Dhabi National Oil Company (ADNOC) and Petronas of Malaysia

### 4.5 Partner ecosystem

- **OPAF (Open Process Automation Forum)**: full member, driving O-PAS compliance for UCS
- **NAMUR (International User Association of Automation Technology in Process Industries)**: actively involved in standardization
- **Loongson Technology**: chip-level strategic cooperation (Loongson processors)
- **Kylin Software**: Kylin V10 operating system ecosystem adaptation
- **Huawei**: industrial network + cloud infrastructure cooperation
- **Dell**: compute and storage infrastructure for UCS data centers
- **Saudi Aramco**: multi-domain cooperation in control systems + industrial software + robotics
- **PetroChina, Sinopec**: scaled deployment of the TPT large model in ethylene and other core units

### 4.6 Academia and R&D

- **Zhejiang University**: academic origin of core talent and technology
- **Chinese Academy of Engineering**: the OMC product was appraised by 7 academicians of the Chinese Academy of Engineering and 2 experts as "first in China, leading in China, advanced internationally"
- **R&D investment**: sustained high-intensity R&D investment; R&D expenses in 2024 were stable year over year (the amount is roughly ¥700-800 million/year, to be confirmed)
- **Industrial AI**: under the "All in AI" strategy, R&D investment in industrial AI is being increased across the board
### 4.7 Policy drivers for domestic substitution

The development of Supcon Technology is deeply tied to China's policy of domestic substitution in industrial control systems:

- Xinchuang (IT application innovation) policy: critical infrastructure control systems must reach a certain domestic-content ratio by 2027
- Equipment renewal policy: the 2024 large-scale equipment renewal policy drives the retrofit and upgrade market for installed DCS
- Industrial control security policy: MLPS 2.0 (Multi-Level Protection Scheme for cybersecurity) requires critical information infrastructure to use secure and controllable technology
- Typical domestic substitution projects: PetroChina Jilin Petrochemical, Rongsheng Jintang New Materials, China Coal Yulin coal deep processing, China Resources Xinjiang Zhongneng Power

Supcon Technology, with its full-stack domestic capability, has become the biggest beneficiary of these policies; the domestic-content ratio of DCS in the chemicals/petrochemicals sector rose from about 40% in 2019 to more than 68.5% in 2025.

---

## 5. Market positioning

### 5.1 Target industry matrix

| Dimension | Supcon Technology |
|------|---------|
| **Core industries** | Chemicals, petrochemicals, coal chemicals — absolute market lead |
| **Primary industries** | Power, metallurgy, papermaking, building materials — No. 1 DCS market share |
| **Growth industries** | Baijiu brewing, pharmaceuticals, new energy — rapid new order growth |
| **Key overseas regions** | Middle East (Saudi Arabia, UAE), Southeast Asia (Indonesia, Malaysia), Central Asia (Kazakhstan) |

### 5.2 Price positioning comparison

Compared with first-tier international DCS brands, Supcon Technology is positioned as a **cost-effective domestic substitute**:

| Brand | Price index (relative) | Positioning |
|------|-------------------|------|
| Honeywell Experion PKS | 1.5-2.0x | International first tier, high lifecycle cost |
| Emerson DeltaV | 1.5-2.0x | International first tier, strong process control |
| Yokogawa CENTUM VP | 1.3-1.8x | International first tier, strong in Asian markets |
| Siemens PCS 7 | 1.2-1.6x | International first tier, strong in power/energy |
| **SUPCON ECS-700** | **1.0x (baseline)** | Lower domestic pricing, modular on-demand configuration |
| Local small DCS brands | 0.5-0.7x | Small and medium scale, poorer reliability |

> Note: the above are approximate relative price indices; actual prices vary widely with project scale, I/O point count and function modules. Supcon's competitive advantage lies in "equal reliability + lower price + better local service".

### 5.3 Deployment scale

| Scale | Applicable product | I/O points | Typical applications |
|------|---------|---------|---------|
| Small | JX-300XP | < 1,000 points | Small units, skid-mounted equipment |
| Medium | ECS-700 (basic configuration) | 1,000 — 10,000 points | Medium chemical plants, fine chemicals |
| Large | ECS-700 (single domain) | 10,000 — 65,000 points | Large refining-chemical units |
| Extra large | ECS-700 (multi-domain) | 65,000 — 200,000+ points | 10-million-ton refining-chemical integration projects |
| New generation | UCS (Nyx) | Elastic scaling | New projects and retrofit of installed systems |

### 5.4 Competitive advantage analysis

**Core advantages over international brands**:

1. **Domestic, autonomous and controllable**: full-stack domestic technology from chip (Loongson) to operating system (Kylin) to application software, meeting China's critical infrastructure autonomy and controllability policy requirements
2. **Local service network**: a nationwide 5S store service system, shared spares reserves, fast response
3. **Price competitiveness**: products of the same class cost 30-50% less than international brands
4. **AI first-mover advantage**: the TPT large model reaches actual production units faster than international peers
5. **Industry depth**: market share in chemicals/petrochemicals (68.5%/59.4%) creates a barrier effect
6. **Ecosystem flexibility**: subscription membership model (622 customers signed in 2024), SaaS-based software delivery

**Shortcomings relative to international brands**:

### 5.5 Business model evolution

Supcon Technology's business model is shifting from traditional one-off project delivery toward platformization and servitization:

| Traditional model | New model | Case |
|---------|--------|------|
| One-off hardware sales | Subscription | 622 members signed in 2024 |
| Project integration delivery | SaaS-based industrial software | PlantMart industrial APPs |
| Pricing by I/O point | Pricing by service value | Shared spares reserves billed on demand |
| On-premises deployment | Cloud-based deployment | UCS cloud-based control architecture |
| Periodic maintenance contracts | Full-lifecycle managed service | PlantMate 5S stores |

The lesson of this transition for OpenDIADS: the simulation platform could also consider a SaaS delivery model (Simulation as a Service) to lower the initial adoption barrier for users.
1. **Overseas brand awareness**: still in the early stage of brand building, with limited recognition outside the Middle East and Southeast Asia
2. **Extreme high-end market**: less accumulated experience than Honeywell/Emerson in super-large ethylene (2 million ton class) and deepwater oil platforms
3. **Depth of functional safety certification**: although TCS-900 already holds TÜV SIL3 certification, it lacks a complete certification system for nuclear instrumentation and control (IEC 61513)

---

## 6. Product highlights

### 6.1 Full-stack domestic, autonomous and controllable

This is Supcon Technology's most core differentiating characteristic. Unlike most domestic DCS vendors that follow a "domestic software + imported hardware" model, Supcon has achieved:

- **Chip-level autonomy**: main controllers use Loongson processors (LoongArch architecture); I/O modules use custom SoC (System on Chip) chips
- **Operating system autonomy**: Kylin V10 operating system, fully autonomous from Linux kernel to user space
- **Software autonomy**: control algorithms, engineering configuration software, HMI and history databases are all independently developed
- **Security autonomy**: built-in trusted boot mechanism (Trusted Boot), meeting MLPS Level 3 requirements
- **Closed ecosystem**: ECS-700X and early ECS-700 components are fully compatible and can be mixed, protecting customers' existing investment

### 6.2 The architectural revolution from DCS to UCS

UCS (Universal Control System, product name Nyx) is a disruptive innovation released in 2024:

- **Software-Defined Control**: breaks the traditional DCS architecture that depends on dedicated hardware controllers, moving control functions into software running on general-purpose servers
- **Minimalist architecture**: control data center + all-optical deterministic network + smart field devices, forming a three-layer "cloud-network-device" architecture
- **Economic benefits**: 90% less floor space, 80% less copper cabling, 50% shorter project duration
- **Cloud-based real-time control**: NyxOS (cloud-based real-time operating system) provides a highly reliable and highly secure control runtime environment
- **AI native**: GPU compute engine supports AI-powered PID Control and reinforcement-learning control
- **Elastic scaling**: compute resources scale automatically with demand
- **OPAF compliance**: actively driving UCS toward O-PAS (Open Process Automation Standard) compliance

**Significance for OpenDIADS**: the software-defined control concept of UCS is highly relevant to the design space of the OpenDIADS Runtime — moving control execution from dedicated hardware to a standard computing platform is exactly the hard problem a "simulation platform" must solve.

### 6.3 Industrial AI first-mover strategy

Supcon's "All in AI" strategy is not just a slogan; it has already been productized:

- **TPT (time-series large model)**: the world's first process-industry time-series pre-trained large model, upgraded from "one model per scenario" to the unified paradigm of "TPT + 1 software"
- **TPT 2 + Agent**: based on the MoE (Mixture of Experts) architecture, supporting agent-based industrial deployment — giving the large model proactive anomaly detection, intelligent risk assessment and autonomous decision execution
- **AI + robotics**: quadruped robot dogs (PLANTBOT) and rail-mounted inspection robots, entering the supply chains of Saudi Aramco and Mitsubishi of Japan
- **Subscription business model**: 622 members signed in 2024, piloting a SaaS-based AI service model

### 6.4 One-stop service ecosystem (PlantMate)

PlantMate is Supcon's original "product + service" fusion model:

- **Online PlantMart mall**: one-stop industrial goods procurement, covering own products + selected third-party products + industrial software + knowledge training
- **Offline 5S stores**: physical service outlets in major industrial cities, providing localized spares, repair and technical support
- **Shared spares reserves**: a big-data-based spare parts sharing model that helps customers achieve "zero inventory"
- **Industrial SaaS**: 200+ industrial APPs covering energy management, production management, safety management, device management and quality management

### 6.5 Modular scalability

- **Smooth expansion**: smooth transition on the same technology stack from JX-300XP (a few hundred points) to the ECS-700 multi-domain architecture (200,000+ points)
- **Generational compatibility**: ECS-700X and early ECS-700 modules can be mixed, protecting customer assets
- **Software compatibility**: the same configuration project runs on systems of different scale
- **Full hot-swap support**: all I/O modules, controllers and power modules support live replacement

### 6.6 MTBF and reliability

- **MTBF (Mean Time Between Failure)**: 500,000 hours (about 57 years, ECS-700X) (pending independent third-party verification)
- **EMC immunity**: meets industrial Class III (IEC 61000 series)
- **Environmental adaptability**: G3 severely polluted environment (ISA S71.04)
- **CE certification**: meets EU EMC and safety requirements
- **System Availability**: ≥ 99.9% (to be confirmed)
- **I/O module isolation strength**: channel-to-channel isolation voltage ≥ 500Vrms (AI711-S point-by-point isolation)
- **Common Mode Rejection Ratio (CMRR)**: ≥ 90dB (AI channels)
- **Differential Mode Rejection Ratio (DMRR)**: ≥ 60dB (AI channels)

### 6.7 Organizational culture characteristics

Some cultural traits of Supcon Technology have shaped its product strategy:

- Academic DNA: originating from Zhejiang University, founder Professor Chu Jian's academic background gives Supcon a long-term orientation toward technology R&D
- Domestic-substitution mission: positioned from the start to break international monopoly; this mission translates into sustained investment in autonomy of core components and foundational software
- Fast iteration style: from ECS-700 to ECS-700X (5 years), then to UCS (a leapfrog change), reflecting a strong drive for technological innovation
- Ecosystem openness: actively participating in international standards bodies such as OPAF and NAMUR, and driving UCS toward O-PAS compliance, reflecting an openness that differs from closed DCS vendors
- Aggressive AI strategy: the "All in AI" strategy in industrial AI far exceeds international competitors of comparable size (it launched the TPT large model as early as 2024)

### 6.8 Similarities and differences with the OpenDIADS design philosophy

| Dimension | Supcon philosophy | OpenDIADS philosophy | Comparison |
|------|---------|-------------|------|
| Target domain | Process industry DCS (runtime) | Simulation platform (development + runtime) | Complementary |
| Openness | Semi-open (standard protocols supported, core self-developed) | Fully open (open-source platform, standardized interfaces) | OpenDIADS is more open |
| Redundancy strategy | Full hardware redundancy | Software-layer reusable redundancy abstraction | OpenDIADS is more flexible |
| Real-time nature | Hard real-time (20ms lower bound) | Soft real-time (configurable, simulation can be accelerated) | Different positioning |
| AI integration | Native AI (TPT + UCS) | Phase 3 goal (AI interfaces reserved) | Supcon is more aggressive |
| Cross-industry coverage | Mainly process industry | General simulation (process + discrete + hybrid) | OpenDIADS is broader |

---

## 7. Reference value for OpenDIADS

### 7.1 HAL communication model vs. DCS internal communication

The three communication primitives defined by the OpenDIADS HAL (Signal / StreamChannel / RPC) map structurally, with precision, onto the internal communication model of ECS-700:

| HAL primitive | Corresponding ECS-700 communication | Writer | Reader | Pattern |
|---------|-----------------|--------|--------|------|
| **Signal** | L-BUS (controller ↔ I/O module polling signals) | Single I/O module | Single controller | Single-writer multi-reader, latest-value overwrite |
| **StreamChannel** | SCnet (operator stations subscribe to control station real-time data) | Multiple control stations | Multiple operator/history stations | Multi-writer multi-reader, buffered |
| **RPC** | Operator station → control station downstream commands (setpoint changes) | Operator station | Control station | Request/response, requires confirmation |

**Key architectural insights**:

1. **Signal and StreamChannel cannot be merged**: the ECS-700 design validates OpenDIADS decision D10 — the controller rapidly polls I/O modules over L-BUS for the latest values (Signal semantics), while operator stations subscribing to control station data need time-serialized buffered data over SCnet (StreamChannel semantics). The two have completely different quality-of-service requirements (QoS), latency budgets and communication semantics.

2. **Cross-domain extension of RPC**: the "Matrix Control" of ECS-700 requires cross-domain RPC calls to support real-time cross-domain data communication management. The lesson for OpenDIADS is that the RPC primitive needs **cross-domain routing** and **operation auditing** capabilities.

3. **Safety isolation**: the SafeEthernet of the TCS-900 SIS is physically isolated from SCnet; Safety-Critical Communication must not share the same physical medium with non-safety communication. The OpenDIADS amw (OpenDIADS Middleware) needs to support isolation along the **Security Domain** dimension, consistent with the Security Domain being statically marked on the configuration plane in decision D16.

### 7.2 What the redundancy model teaches the HAL

The full-redundancy philosophy of ECS-700 provides a reference for the **amw middleware abstraction layer** of the OpenDIADS HAL:

| ECS-700 design | OpenDIADS implication |
|-------------|-------------|
| Controller 1:1 hot standby (Hot-Standby) | The amw transport layer (HalTransport) must support active/standby switchover, but designed as a **pluggable implementation** (amw_inproc needs no redundancy) |
| Dual-machine synchronization channel (dedicated 10Mbps) | Redundancy is not implemented at the HAL layer (it is the responsibility of the amw implementation layer), but a **failure notification callback** must be provided to upper layers |
| I/O module redundancy (two modules working simultaneously + bumpless switchover) | The physical redundancy of the Signal writer is transparent to subscribers. The OpenDIADS Signal primitive should support **merging of multiple physical paths into the same logical Pin** |
| SCnet A/B dual networks in parallel | StreamChannel should have the abstraction capability for **multipath transmission** |
| Safe output values on network failure | **Timeout + degradation handling** mechanism for failed RPC calls |

**Important lesson**: redundancy should not be implemented in the HAL protocol layer but in the amw implementation layer. The HAL layer only needs to define:
- Connection state notification (Connected / Degraded / Failed)
- Timeout Config
- Transparent semantics of failover that needs no awareness at upper layers

This is consistent with OpenDIADS decision D11 (the three amw traits: HalTransport / HalDiscovery / HalQoS) — redundancy is an implementation detail of Transport, not part of the protocol.

### 7.3 Cross-domain reference for the scheduling model

The scheduling strategy of ECS-700 is valuable as a reference for OpenDIADS decision D13 (four-system hybrid thread scheduling):

| ECS-700 scheduling layer | Period | OpenDIADS counterpart |
|---------------|------|-------------|
| Fast logic control | 20ms | RT thread (LinuxCNC explicit function list) |
| Standard PID loops | 100ms | RT thread (LinuxCNC read→update→write pipeline) |
| Slow tasks/diagnostics | 500ms-1s | I/O communication thread |
| Historical data/reports | Asynchronous | dora-rs event-driven I/O thread |
| Configuration download | On demand | RPC thread (non-real-time) |

**Key finding**: the 20ms and 100ms periods of ECS-700 are **hard** (guaranteed by controller hardware), while 500ms-1s is **soft** (handled by ordinary OS task scheduling). This "hard + soft" hybrid scheduling strategy is consistent with the OpenDIADS D13 approach (RT thread / I/O thread / stream thread partition).

**Points OpenDIADS should note**:
- The 20ms fast cycle of ECS-700 depends on a **proprietary deterministic Ethernet protocol**; if OpenDIADS uses standard protocols (such as EtherCAT or TSN), it must shield protocol differences at the amw abstraction layer
- Diagnostic and monitoring tasks (500ms-1s) must not preempt the RT thread and require strict priority isolation

### 7.4 Type system comparison

The I/O signal types of ECS-700 map onto the 14 unified types of OpenDIADS (decision D12):

| ECS-700 I/O type | HAL type | Note |
|-----------------|---------|------|
| AI (4-20mA / 0-10V) | F32 | After analog normalization |
| AO (4-20mA) | F32 | Engineering value conversion before output |
| Thermocouple (TC) | F32 | After cold-junction compensation |
| Resistance temperature detector (RTD) | F32 | After linearization |
| DI (dry contact/24VDC) | Bool | |
| DO (transistor/relay) | Bool | |
| PI (pulse input, 10KHz) | U32 | Counter value |
| SOE timestamp | S64 | Millisecond/microsecond precision timestamp |
| HART digital value | F32 + String (secondary variable) | Requires extended support |

**Insight**: the 14 types of OpenDIADS are sufficient and necessary for the DCS domain. But note:
- HART devices output an analog value (4-20mA) and digital diagnostic information (String) at the same time, requiring the HAL to support "one physical channel mapping to multiple logical Pins"
- SOE events need **nanosecond-precision timestamps**; the current F64 can satisfy this but a dedicated time base convention is needed

### 7.5 Reference for the engineering configuration platform

The multi-engineer collaborative configuration platform of ECS-700 is a direct reference for the OpenDIADS Studio IDE design:

| ECS-700 configuration feature | OpenDIADS Studio implication |
|-----------------|-------------------|
| Distributed configuration (multi-person collaboration) | Studio must support **multi-user collaborative editing**, following the VS Code Live Share model |
| Online single-point download (bumpless) | Runtime deployment from Studio must support **incremental updates**, not full downloads |
| Configuration integrity check | Studio should perform **topology integrity validation** at compile time (Pin connections, type matching) |
| Virtual plant simulation | The OpenDIADS Simulator is a natural advantage — after configuration is complete it can be validated in the simulation environment before deployment to the actual Runtime |
| Permission management (operation/configuration separation) | Engineering management in Studio needs an **RBAC permission model** |
| Automatic hardware configuration generation | HAL topology configuration in OpenDIADS should consider dual modes: **automatic discovery** (Discovery) + **manual configuration** |

### 7.6 HAL-layer considerations for safety isolation

The isolation design of TCS-900 and ECS-700 is valuable as a reference for the HAL Security Domain (decision D16):

- **Physical isolation is not feasible**: OpenDIADS is a simulation platform; it cannot provide physically isolated NICs for safety and non-safety communication
- **Marked isolation is feasible**: at the HAL layer, the amw Security Domain marking distinguishes safety-critical communication (HalQoS.security_domain: "safety") from ordinary communication
- **Not checked on the RT thread**: the safety domain check belongs on the configuration plane (Config Barrier, decision D17), not on the RT data plane
- **Degraded mode**: when a safety communication path fails, the configured safe state (Fail-Safe Value) should be triggered rather than failing silently

### 7.7 Evolution lessons toward UCS (software-defined control)

The "Software-Defined Control" concept of UCS (Nyx) has a profound influence on the long-term architecture of OpenDIADS:

1. **Current phase**: the OpenDIADS Runtime module emulates the behavior of a traditional DCS control station (fixed cycle period, deterministic I/O mapping) — this is exactly the ECS-700 model
2. **Mid-term direction**: the OpenDIADS Simulator module is naturally suited to the "virtual DCS" concept — running control logic on general-purpose computing platforms, which is exactly the UCS model
3. **Long-term evolution**: if the OpenDIADS Runtime can achieve UCS-style "elastic scaling" (dynamically adjusting compute resource allocation according to load), that would be a leap from a "simulation platform" to a "cloud-based control platform"

**OpenDIADS should not pursue all UCS features in Phase 1**, but should reserve in the architecture:
- A decoupling interface between control logic and physical I/O (software-defined I/O mapping)
- An abstraction for elastic allocation of compute resources (the "control container" concept)
- An abstraction layer for deterministic networks (so that amw_transport can be replaced with an optical-fiber deterministic network)

### 7.8 Parts not recommended for direct copying

| ECS-700 design | Reason not recommended |
|-------------|-----------|
| Proprietary deterministic Ethernet protocol (non-standard) | OpenDIADS should build on open standards (EtherCAT/TSN/OPC UA) for ecosystem compatibility |
| Tightly coupled redundancy architecture (dual-machine synchronization channel) | OpenDIADS is a simulation platform; redundancy belongs in the amw implementation layer, and the HAL should stay simple |
| Fixed 1:1 hot-standby redundancy mode | Too rigid; does not support N:1 or dynamic failover (not needed in Phase 1, but the architecture should be extensible) |
| Proprietary configuration file format | OpenDIADS should use open formats (JSON/YAML + FlatBuffers) for interoperability |
| Hard-coded industry-specific function blocks | OpenDIADS should stay generic; industry specialization should come through a "Library" mechanism rather than core code |

### 7.9 Key insights for the OpenDIADS strategic roadmap

1. **Supcon's "DCS→UCS→AI" path** maps onto the "simulation → runtime → AI integration" path of OpenDIADS: Phase 1 provides traditional DCS simulation, and Phase 2-3 consider software-defined control and AI-assisted optimization
2. **Supcon's PlantMate 5S store model** suggests that OpenDIADS could in future consider a "Simulation as a Service" business model
3. **Supcon's "4+1" data platform strategy** suggests that the OpenDIADS Simulator needs built-in **data acquisition and playback** to provide a data foundation for AI training
4. **Supcon's role in OPAF** suggests that OpenDIADS should watch the O-PAS standard to ensure the HAL communication model is compatible with open automation standards

### 7.10 Real-Time Guarantees

The real-time claims of ECS-700 (20ms control cycle, < 1ms end-to-end latency) provide a reference baseline for the latency budget design of OpenDIADS. According to the latency claim specification in decision D13, every latency claim must carry preconditions and a verification method:

| ECS-700 latency claim | Precondition | OpenDIADS counterpart | Verification method |
|------------------|---------|-------------|---------|
| 20ms control cycle | Fast logic control task, not standard PID | RT thread period (configurable) | cyclictest / linux-perf |
| < 1ms end-to-end latency | Supcon proprietary deterministic Ethernet protocol | amw_inproc < 1us / amw_zenoh ~100us | rdtsc instrumentation + Wireshark packet capture |
| 0.5ms SOE accuracy | IRIG-B clock synchronization | Simulation scenarios do not need high-precision SOE | N/A |
| 100ms standard control cycle | The vast majority of PID loops | Standard RT thread | cyclictest |
| Controller CPU < 40% load | Fully populated I/O load | Simulated signal | top / htop / perf |

OpenDIADS simulation scenarios do not need latency guarantees exactly matching a physical DCS, but they do need a configurable latency model so that users can emulate different real-time conditions in the simulation environment.

### 7.11 Protocol stack abstraction

The multi-protocol support strategy of ECS-700 (Modbus, PROFIBUS, FF, HART, EtherNet/IP, PROFINET, etc.) has these implications for the OpenDIADS amw design:

| ECS-700 protocol | Implementation | OpenDIADS amw implication |
|-------------|---------|-----------------|
| PROFIBUS-DP | Dedicated COM721-S hardware module | amw_transport trait maps to different protocol stack implementations |
| Modbus RTU/ASCII | COM741-S serial communication module | amw_serial transport implementation |
| HART | Built into AI711-H/AO711-H modules | HART as one amw_transport implementation |
| FF | AM712-S FF interface module | The FF H1 link layer needs a separate amw implementation |
| EtherNet/IP / PROFINET | Supported by communication modules | Standard industrial Ethernet protocol stacks |
| OPC UA | Software interface (OMC/UCS) | The amw external interface can be based on the OPC UA Pub/Sub model |

The three amw traits of OpenDIADS (HalTransport/HalDiscovery/HalQoS) must be generic enough to support transport implementations for many protocols. But Phase 1 only needs to implement amw_inproc and amw_zenoh.

### 7.12 Config Barrier in the DCS context

The Online Single-Point Download feature of ECS-700 has a dual relationship with OpenDIADS decision D17 (Config Barrier + LockLevel):

| ECS-700 online modification | OpenDIADS counterpart |
|-------------------|-------------|
| Online configuration modification (bumpless) | Config Barrier: changes queued and applied in batch at cycle boundaries |
| Operation permission management (configuration/operation separation) | LockLevel: Run level rejects all RPC, Config level allows safe changes |
| Configuration integrity management | Integrity validation is performed before Config Barrier application |
| Online download requires engineer permission | LockLevel permission tiers (Admin/Engineer/Operator/Viewer) |

ECS-700 online modification actually performs configuration changes in an offline environment and then applies them to the running system via incremental download — this is fully consistent with the OpenDIADS Config Barrier model. Changes do not take effect directly at runtime; they are committed in batch at cycle boundaries.

### 7.13 Industry benchmarking for simulator design

The OpenDIADS Simulator module can refer to the virtual plant simulation feature in ECS-700:

| ECS-700 virtual simulation | OpenDIADS Simulator implication |
|-------------------|---------------------|
| Exactly equivalent to real control logic and HMI screens | The simulated Runtime runs the exact same control logic as the real Runtime |
| Full-process simulation on a single PC | Phase 1 supports single-machine simulation; Phase 2+ considers distributed simulation |
| Greatly reduces testing and commissioning cost | Core value: lets users develop and validate control strategies without hardware |
| Compatible with real configuration projects | Simulation project file format matches production projects |
| Offline simulation (no real-time requirements) | The Simulator offers both accelerated and real-time simulation modes |

The OpenDIADS Simulator is best suited to a TDD (test-driven development) workflow — after writing control logic, engineers first run test cases in the Simulator, and deploy to actual Runtime hardware only after validation passes.

### 7.14 Additional lessons for the Studio IDE

Additional experience drawn from the ECS-700 engineering environment:

1. Automatic hardware configuration generation: OpenDIADS Studio should support generating a hardware configuration view automatically from a HAL topology description file (such as YAML/JSON), reducing manual configuration errors
2. Integrated online simulation: Studio should have a built-in "edit-compile-simulate" integrated workflow, with no need to switch tools
3. Multi-language support: ECS-700 supports four IEC 61131-3 languages, FBD/LD/ST/SFC. OpenDIADS Studio should consider a similar multi-language program organization (mixed CFC + LD + ST editing)
4. Version control integration: configuration integrity management suggests that Studio needs deep integration with version control systems such as Git
5. Compile-time type checking: HalQoS configuration (deadline/liveliness/security_domain) should be statically validated at compile time rather than discovering errors at runtime

### 7.15 Summary: key reference weighting of Supcon for OpenDIADS

| Reference area | Importance | Applicable phase | Priority |
|---------|--------|---------|--------|
| Communication model mapping (Signal/StreamChannel/RPC) | Extremely high | Phase 1 | P0 |
| Redundancy model design (amw abstraction) | High | Phase 2 | P1 |
| Scheduling strategy (hard + soft hybrid) | High | Phase 1-2 | P1 |
| Engineering configuration platform (Studio IDE) | Medium | Phase 2 | P2 |
| Safety isolation (Security Domain) | Medium | Phase 2 | P2 |
| Industrial AI (TPT benchmark) | Low | Phase 3 | P3 |
| Business model (SaaS benchmark) | Low | Phase 3+ | P3 |
| Simulator design | High | Phase 1 | P0 |

---

> **Document version**: v1.0
> **Date written**: 2026-07-13
> **Data sources**: Supcon Technology 2024-2025 annual reports/earnings flashes, company website (supcon.com), product whitepapers, third-party research reports (MIR Databank, gongkong.com), academic papers, PR Newswire releases, Hannover Messe 2025 exhibition materials
> **(To be confirmed) notation**: some technical parameters are inferred from public sources or cited from third-party research papers; the specific values should be governed by Supcon Technology's latest official documentation

## Supplementary notes

### About this document

This document is a reference research report on Supcon Technology's SUPCON products, and is one of the OpenDIADS project's "industrial control system competitor/benchmark reference" series.

Dimensions focused on during writing:
- Product architecture description (for comparison with the OpenDIADS architecture)
- Communication model analysis (for comparison with the three OpenDIADS HAL primitives)
- Redundancy and real-time mechanisms (for designing the OpenDIADS amw middleware)
- Engineering practice (for designing the OpenDIADS Studio IDE)
- Strategic roadmap (for OpenDIADS long-term planning reference)

This document is not official Supcon Technology documentation; all information comes from public sources. If there are errors or updates are needed, please contact the project maintainer.

### Suggested follow-up research

The following topics deserve independent in-depth research but are beyond the scope of this document:
- In-depth analysis of the NyxOS kernel architecture of Supcon UCS (Nyx)
- The technical architecture and training methodology of the TPT time-series large model
- Detailed benchmark test data of Supcon versus Honeywell/Emerson in large ethylene projects
- Strategies for regional adaptation of Supcon's overseas business
- Supcon's progress in the nuclear power instrumentation and control field (currently not a core strength area)