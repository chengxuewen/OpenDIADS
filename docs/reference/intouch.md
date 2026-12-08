# AVEVA InTouch HMI/SCADA (formerly Wonderware)

> OpenDIADS project reference document · Generation date: 2026-07-13
> Research sources: AVEVA official documentation, Wikipedia, industry blogs, technical whitepapers, InTouch scripting and logic guides, system sizing guides
> This document aims to provide cross-product reference for the design of the OpenDIADS HMI runtime, Studio IDE, configuration management, object modeling and visualization architecture

---

**📜 Historical reference** — the brand has been restructured through multiple acquisitions (Wonderware → Schneider → AVEVA), and the product line is fragmented. OMI modernization is still in progress. This analysis serves as reference for the HMI template system and device binding.
## 1. Product Portrait

### 1.1 Company Basic Information

| Dimension | Details |
|------|------|
| **Product full name** | AVEVA InTouch HMI (formerly Wonderware InTouch) |
| **Current developer** | AVEVA Group Limited (wholly-owned subsidiary of Schneider Electric) |
| **Original developer** | Wonderware Corporation |
| **Founded** | 1987 (Wonderware) |
| **Founders** | Dennis Morin and Phil Huber |
| **Original headquarters** | Irvine, California, USA |
| **First release** | 1989 (InTouch 1.0, the first Microsoft Windows-based HMI) |
| **Current version** | InTouch 2023 R2 / System Platform 2023 R2 (continuously updated in 2024) |
| **Official website** | https://www.aveva.com/en/products/intouch-hmi/ |
| **Employee size** | AVEVA worldwide approx. 6,500+ people (after privatization in 2023) |

### 1.2 Historical Evolution and Key Milestones

The developer changes of InTouch reflect the typical path of merger and consolidation in the industrial software industry over the past thirty-plus years:

| Time | Milestone |
|------|--------|
| **1987** | Wonderware founded in Irvine, California. Founders Dennis Morin and Phil Huber came from another local startup, carrying the vision of "letting factory operators also use Windows to monitor the production process" |
| **1989** | **InTouch 1.0 released** — the first Microsoft Windows-based HMI/SCADA software in industrial history. In the then DOS-dominated environment, Windows 3.0 had not yet been released; this decision was extremely far-sighted |
| **1990s** | InTouch quickly became the industry benchmark. Wonderware released the FactorySuite integrated suite (including InTouch, InControl, IndustrialSQL Server, InTrack, InBatch), establishing the "factory suite" paradigm |
| **1998** | Wonderware acquired by the UK's Siebe plc |
| **1999** | Siebe merged with BTR plc to become **Invensys plc**; Wonderware became an Invensys subsidiary |
| **January 2014** | **Schneider Electric** acquired Invensys for £3.4 billion; Wonderware was folded into the Schneider Electric Software business unit |
| **March 2018** | Schneider Electric merged its industrial software business with **AVEVA** (a UK Cambridge engineering software company), forming a globally leading industrial software enterprise. The Wonderware brand was officially retired |
| **2021** | AVEVA acquired OSIsoft (owner of PI System) for $5 billion — one of the largest acquisitions in industrial software history. Historian and PI System belong to the same company |
| **January 2023** | Schneider Electric completed the acquisition of AVEVA's remaining shares (approx. 41%); AVEVA was delisted from the London Stock Exchange and **fully privatized** |
| **June 2024** | AVEVA released the **InTouch Unlimited** new pricing strategy, removing the Tag count limit, introducing subscription licensing, and making development tools free |

**Founder status**: Phil Huber is still active in the entrepreneurial circle and technical conferences; Dennis Morin passed away at the end of 2012.

### 1.3 Historical Position and Technical Influence

InTouch's historical position in the industrial automation field cannot be overestimated:

1. **Pioneered the Windows HMI paradigm**: in the DOS era, it was the first to bet on the Windows platform, defining the standard for "graphical factory operator interface". The IDE/Runtime separation design of WindowMaker (development environment) + WindowViewer (runtime environment) influenced almost all subsequent HMI products.
2. **Industry standard for the Tag-based data model**: InTouch's Tagname Dictionary (tag name dictionary) defined the basic paradigm of HMI data management — each data point has a name, type, alarm attributes, and historical record configuration. This model was widely borrowed by iFIX, WinCC, Citect and others.
3. **ArchestrA object-oriented revolution**: the ArchestrA framework released in the early 2000s upgraded the traditional flat Tag model to an object-oriented hierarchical model (Object-based Automation), introducing the Galaxy Repository (unified configuration database) and Application Server (distributed runtime). This was the turning point of industrial SCADA from "filling in tables and drawing pictures" to "software engineering".
4. **FactorySuite integrated suite**: the industry's earliest "one-stop" industrial software suite, a pre-integrated pattern of HMI + soft PLC + database + traceability + batching, which had a profound influence on later FactoryTalk and SIMATIC product lines.
5. **Largest HMI installed base**: according to industry estimates, Wonderware/AVEVA holds about **1/3 of the installed base** in the global HMI/SCADA market, and is especially prominent in process industries (food and beverage, water treatment, oil and gas, chemicals, pharmaceuticals).

### 1.4 Product Line Panorama

AVEVA's current HMI/SCADA product portfolio has undergone brand unification and architecture reconstruction:

| Product | Positioning | Predecessor | Core characteristics |
|------|------|------|----------|
| **InTouch HMI** | Classic PC-side HMI | Wonderware InTouch | Tag-based visualization, WindowMaker + WindowViewer, QuickScript scripting |
| **InTouch Unlimited** | Full-function HMI/SCADA (new pricing model) | — | Unlimited Tag/client/extensibility, includes Historian + Reporting, subscription/perpetual license selectable |
| **InTouch Edge HMI** | Embedded/device-level HMI | Wonderware InTouch Machine Edition (formerly InduSoft) | Windows Embedded OS deployment, compact visualization, OEM scenarios |
| **System Platform** | Enterprise-level SCADA platform | Wonderware System Platform (formerly ArchestrA) | Galaxy centralized management, object templates, multi-engineer collaboration, distributed deployment |
| **Operations Management Interface (OMI)** | Modern Web/responsive visualization | — | HTML5 visualization framework, cross-device adaptive, situational-awareness UI |
| **AVEVA Operations Control** | Subscription-based full-stack operations control suite | — | Zero Tag/IO/server limits, includes full-function Historian + Reporting + analysis |
| **Historian** | Industrial time-series database | Wonderware Historian (formerly IndustrialSQL Server) | High-performance time-series data storage, Block technology, hundreds of times faster than standard SQL |
| **AVEVA Edge** | Low-cost HMI/embedded | InduSoft Web Studio | Independent product line, aimed at price-sensitive low-end scenarios |

### 1.5 InTouch vs System Platform Positioning Difference

This is the question most easily confused by people new to the AVEVA product line:

| Dimension | InTouch Classic | System Platform |
|------|----------------|-----------------|
| **Data model** | Flat Tag model (Tagname Dictionary) | Object-oriented model (ArchestrA Object) |
| **Configuration management** | Local files (independent per machine) | Galaxy centralized database |
| **Multi-engineer collaboration** | Limited (NAD manual synchronization) | Full (same Galaxy multi-user check-out/check-in) |
| **Symbols/templates** | Basic Wizards | ArchestrA Industrial Graphics (object template + graphic symbols) |
| **Deployment model** | Standalone single machine or NAD distribution | Galaxy deploy/undeploy work flow |
| **Installation footprint** | ~4.5 GB (even installing only InTouch requires the System Platform repository) | ~4.5 GB+ |
| **Learning curve** | Low (1-2 days to get started) | High (formal training recommended) |
| **Applicable scale** | Single machine to small/medium systems | Multi-node enterprise level |

> **Key must-know**: even installing only InTouch Classic requires installing the complete System Platform installation repository (~4.5 GB). This is a common confusion point for engineers — expecting a lightweight HMI installation, they actually need to download a huge platform package.

### 1.6 Commercial Licensing Model

The licensing history of AVEVA InTouch is itself a microcosm of the industry, having gone through the evolution of "per-point pricing → ladder upgrade → unlimited license → subscription":

| License model | Details |
|----------|------|
| **Historical model** (1989-2024) | Perpetual license, priced by Tag ladder: 100/256/512/1000/3000/8000/32K/64K. On upgrade the old license is voided and a new license must be repurchased ("discard & replace") |
| **Current model** (2024+) | **InTouch Unlimited**: unlimited Tag + unlimited clients + unlimited extensibility. Perpetual license (Standard/Professional) and subscription (Premier) selectable. Development tools free |
| **Pricing reference** | InTouch Unlimited Standard: ~$12,000; Professional: ~$20,000; Workstation 1K: ~$1,795 (all pending confirmation; actual prices via AVEVA partner quotation) |
| **Premier subscription** | Adds Unlimited Historian on top of Professional features |
| **Operations Control** | Subscription only, zero Tag/IO/server limits, includes AI/analytics capability |
| **Lifecycle** | Full support approx. 5 years + limited support 2 years → technical support (knowledge base and basic diagnostics only) |
| **Flex subscription** | AVEVA shifting to credit-point/subscription model, across cloud/hybrid/on-premise deployment |

---

## 2. Technical Characteristics

### 2.1 Core Architecture Overview

The architecture of the AVEVA System Platform can be summarized as a **five-layer model**:

```
┌──────────────────────────────────────────────────────────────┐
│                    Visualization Layer                        │
│  ┌─────────────┬──────────────────┬──────────────────────┐   │
│  │ InTouch HMI │   InTouch OMI    │  InTouch Access      │   │
│  │ (WindowViewer)│ (HTML5 Web client)│ Anywhere (RDP/Web) │   │
│  └─────────────┴──────────────────┴──────────────────────┘   │
├──────────────────────────────────────────────────────────────┤
│                Application Server Layer                       │
│  ┌──────────────────┬────────────────────────────────────┐   │
│  │  ArchestrA IDE    │   Application Engines (AppEngine)   │   │
│  │  (development env)│   - Alarm engine                    │   │
│  │  - Symbol Editor  │   - History engine                  │   │
│  │  - Object Editor  │   - Script engine (.NET)            │   │
│  │  - Galaxy Browser │   - I/O engine                      │   │
│  └──────────────────┴────────────────────────────────────┘   │
├──────────────────────────────────────────────────────────────┤
│              Configuration Management Layer (Galaxy Repository)│
│  ┌────────────────────────────────────────────────────────┐  │
│  │  Galaxy Repository (GR Node)                            │  │
│  │  - Microsoft SQL Server database                        │  │
│  │  - Unified namespace (Global Namespace)                 │  │
│  │  - Objects / templates / graphic symbols / security config│ │
│  └────────────────────────────────────────────────────────┘  │
├──────────────────────────────────────────────────────────────┤
│                  Communication Middleware Layer (Communications)│
│  ┌─────────┬───────────┬────────────┬──────────────────────┐ │
│  │SuiteLink│ DDE/FastDDE│OPC DA/UA  │ MQTT / REST / OPC     │ │
│  │(TCP/IP) │ (Legacy)   │(DA Server) │ (Gateway / Adapter)  │ │
│  └─────────┴───────────┴────────────┴──────────────────────┘ │
├──────────────────────────────────────────────────────────────┤
│                    Field Device Layer                          │
│  ┌────────────────────────────────────────────────────────┐  │
│  │  PLC (AB/Siemens/Omron/Mitsubishi/...), RTU, DCS,       │  │
│  │  smart meters, barcode scanners, RFID, vision systems, robots│ │
│  └────────────────────────────────────────────────────────┘  │
└──────────────────────────────────────────────────────────────┘
```

### 2.2 ArchestrA Object-Oriented Automation Framework

ArchestrA is the object-oriented automation framework launched by Wonderware around 2002, and later evolved into the technical core of System Platform. It solved three fundamental problems of the traditional Tag model:

**Problem 1: flat Tag explosion**
In a traditional InTouch application, a single pump requires 20+ Tags (running state, speed, current, temperature, alarm setpoint, maintenance timer, etc.). 10 pumps = 200+ independent Tags, and each Tag's alarm attributes, historical record configuration, and animation links must be created manually one by one in WindowMaker.

**Problem 2: engineering not reusable**
If all the logic is written for a pump in factory A, then when using "the same" pump in factory B, all the Tags must be created from scratch — the Tag model does not support templating and inheritance.

**Problem 3: deployment and operations fragmented**
Tag configuration exists in the local file of each View Node. Changing one alarm threshold requires updating all affected View Nodes, with no central configuration management or change synchronization mechanism.

**ArchestrA's solution**:

```
┌─────────────────────────────────────────────────────────┐
│                   ArchestrA Object Template                   │
│  ┌─────────────────────────────────────────────────────┐│
│  │  $Pump (Base Template)                                   ││
│  │  - Attributes:                                           ││
│  │    Running: Boolean     (I/O → PLC.DI_001)               ││
│  │    Speed: Real          (I/O → PLC.AI_001)               ││
│  │    Current: Real        (I/O → PLC.AI_002)               ││
│  │    Temperature: Real    (I/O → PLC.AI_003)               ││
│  │    AlarmHigh: Real      (Memory, Default=85.0)           ││
│  │    RuntimeHours: Integer(Memory)                         ││
│  │  - Scripts:                                              ││
│  │    OnTrue Alarm Condition → Generate Alarm               ││
│  │  - Graphics:                                             ││
│  │    PumpSymbol (Industrial Graphic)                        ││
│  │  - Inheritance:                                          ││
│  │    └─ $Pump_TypeA (Derived) → Speed.Max = 3000          ││
│  │       └─ Pump_Line1_001 (Instance) → I/O mapping deployed ││
│  │       └─ Pump_Line1_002 (Instance)                       ││
│  │       └─ Pump_Line2_001 (Instance)                       ││
│  └─────────────────────────────────────────────────────┘│
└─────────────────────────────────────────────────────────┘
```

**Key concepts**:

| Concept | Description | Analogy |
|------|------|------|
| **Template** | Blueprint defining the attributes, scripts, and graphics of a class of devices/processes | Class in OOP |
| **Derived Template** | Extension/customization based on the parent template | Subclass in OOP |
| **Instance** | The concrete runtime object of a template, mapped to actual I/O addresses | Object Instance in OOP |
| **Containment** | An object can contain child objects, forming a hierarchical structure (pump → tank area → workshop → factory) | Composition in OOP |
| **Area** | The organizational grouping of objects, used for alarm management and security permissions | — |
| **Deployment** | Assigning object instances to run on a specific AppEngine on a specific node | — |
| **Galaxy** | The unified logical namespace of all templates/instances/graphics/security configuration | — |

### 2.3 Galaxy Repository — Unified Configuration Database

Galaxy is the **centralized configuration database** of System Platform, based on Microsoft SQL Server. It is the physical carrier of the ArchestrA object model.

**Galaxy architecture characteristics**:

```
┌──────────────────────────────────────────────────────────────┐
│                      Galaxy Repository                        │
│  ┌──────────────────────────────────────────────────────────┐│
│  │                    GR Node (SQL Server)                   ││
│  │  ┌─────────────┬─────────────┬─────────────┬────────────┐││
│  │  │  Objects DB  │ Graphics DB │ Security DB │ History DB │││
│  │  │ - Templates  │ - Symbols   │ - Users     │ - Versions │││
│  │  │ - Instances  │ - Wizards   │ - Roles     │ - Audit    │││
│  │  │ - Attributes │ - Layouts   │ - Perms     │            │││
│  │  └─────────────┴─────────────┴─────────────┴────────────┘││
│  └──────────────────────────────────────────────────────────┘│
│                            ↕                                  │
│  ┌──────────────────────────────────────────────────────────┐│
│  │              IDE Node (ArchestrA IDE)                     ││
│  │  - Multi-engineer simultaneous check-out / check-in        ││
│  │  - Object version management                              ││
│  │  - Pre-deployment validation                              ││
│  └──────────────────────────────────────────────────────────┘│
└──────────────────────────────────────────────────────────────┘
```

**Key design principles of Galaxy**:

1. **Single Source of Truth**: all configuration data (objects, templates, graphics, security) comes from one SQL Server database, avoiding file synchronization problems.
2. **Multi-user development**: multiple engineers can develop the same Galaxy simultaneously, with conflicts managed through the check-out/check-in mechanism. Template changes are inherited by all consumers.
3. **Centralized deployment**: select "Deploy" from the IDE, and the object is pushed to the specified AppEngine node. Undeploy reverses the operation.
4. **Namespace isolation**: Galaxy provides a global namespace; all object references use Galaxy-level names — cross-node references do not need to know the physical location.

> **Complexity warning**: the management overhead introduced by Galaxy is significant. "Uninstall/reinstall" and "undeploy/redeploy" are common troubleshooting steps. For small projects needing only a single-machine HMI, Galaxy's management overhead may outweigh the benefits it brings.

### 2.4 WindowMaker and WindowViewer — IDE/Runtime Separation Design

This is one of InTouch's most influential design decisions, and is also the most direct counterpart for OpenDIADS Studio ↔ Runtime.

```
┌──────────────────────────────────────────────────────────────┐
│                    Design Time                                │
│  ┌──────────────────────────────────────────────────────────┐│
│  │  WindowMaker (IDE)                                        ││
│  │  - Graphic object editor (vector graphics, bitmaps, Symbol, Wizard)││
│  │  - Tagname Dictionary                                     ││
│  │  - QuickScript editor (7 script types)                     ││
│  │  - Alarm configuration (distributed alarm system)          ││
│  │  - Historical trend configuration                          ││
│  │  - Security configuration (based on OS users/groups)       ││
│  │  - I/O Access Name configuration (SuiteLink/DDE/OPC remote connections)││
│  └──────────────────────────────────────────────────────────┘│
│                            ↓ Save                             │
│  ┌──────────────────────────────────────────────────────────┐│
│  │  Application Directory                                    ││
│  │  - *.win (window definitions)                             ││
│  │  - tagname.x (tag database)                               ││
│  │  - *.dbg (debug/security info)                            ││
│  └──────────────────────────────────────────────────────────┘│
├──────────────────────────────────────────────────────────────┤
│                    Runtime                                    │
│  ┌──────────────────────────────────────────────────────────┐│
│  │  WindowViewer (Runtime)                                   ││
│  │  - Load application files into memory                      ││
│  │  - Read Tag values (local Memory Tag / remote I/O Tag)     ││
│  │  - Execute scripts (based on 7 trigger types)              ││
│  │  - Animation link evaluation (Animation Links)             ││
│  │  - Alarm detection and notification                        ││
│  │  - Historical data logging (Logging)                       ││
│  │  - Communicate with Application Server / Galaxy            ││
│  └──────────────────────────────────────────────────────────┘│
└──────────────────────────────────────────────────────────────┘
```

**InTouch application type evolution**:

| Application type | Creation method | Management method | ArchestrA Graphics support | Usage scenario |
|----------|---------|---------|------------------------|---------|
| **Standalone Application** | Application Manager | Application Manager | Limited (can embed Industrial Graphics) | Traditional single-machine HMI |
| **Managed Application** | ArchestrA IDE (InTouchViewApp object) | ArchestrA IDE | Full | Integrated into System Platform |
| **InTouchView Application** | Application Manager or IDE | Application Manager | — | Pure visualization node (logic in Application Server) |

**Managed Application workflow**:
1. Create a derived template of $InTouchViewApp in the ArchestrA IDE
2. Create an instance from the derived template
3. Create Industrial Graphics in the Symbol Editor
4. Open the WindowMaker edit window from the IDE and embed the Industrial Graphics
5. Deploy → WindowViewer loads the application

**Fast Switch**: WindowMaker and WindowViewer support fast switching, so developers can test in Runtime immediately after editing — similar to the Hot Reload concept of modern front-end frameworks.

### 2.5 Tag Data Model

InTouch's Tag model is the standard paradigm of the HMI industry, and is worth in-depth study by OpenDIADS — including the lessons learned along its evolution path.

#### 2.5.1 Tag Type System

```
┌──────────────────────────────────────────────────────────────┐
│                     InTouch Tag Types                          │
├──────────────────────────────────────────────────────────────┤
│  By data source:                                              │
│  ┌─────────────────┬─────────────────────────────────────┐   │
│  │  Memory Tag      │ Internal variable, resident in WindowViewer memory│   │
│  │  - Discrete      │  Boolean (0/1, On/Off, True/False)    │   │
│  │  - Integer       │  32-bit signed integer (-2,147,483,648~)    │   │
│  │  - Real          │  64-bit floating point                 │   │
│  │  - Message       │  String of up to 131 characters         │   │
│  ├─────────────────┼─────────────────────────────────────┤   │
│  │  I/O Tag         │ External data source (PLC/RTU/remote node)│   │
│  │  - I/O Discrete  │  Boolean read/written via SuiteLink/DDE/OPC │   │
│  │  - I/O Integer   │  Integer read/written via SuiteLink/DDE/OPC │   │
│  │  - I/O Real      │  Float read/written via SuiteLink/DDE/OPC │   │
│  │  - I/O Message   │  String read/written via SuiteLink/DDE/OPC │   │
│  └─────────────────┴─────────────────────────────────────┘   │
│  By special purpose:                                          │
│  ┌─────────────────┬─────────────────────────────────────┐   │
│  │  Indirect Tag    │ Tag pointer — redirected at runtime via the .Name property │   │
│  │  Hist Trend Tag  │ Historical trend chart reference          │   │
│  │  Tag ID Tag      │ Tag identifier, used for runtime trend pen assignment │   │
│  │  Group Var Tag   │ Deprecated (backward compatible v7.11- only) │   │
│  │  SuperTag        │ Tag template — data structure template associated with a tag group │   │
│  └─────────────────┴─────────────────────────────────────┘   │
│  System Tags:                                                 │
│  ┌─────────────────┬─────────────────────────────────────┐   │
│  │  $System Tag     │ System predefined, $ prefix, cannot be deleted│   │
│  │  $DateString    │  Current date string                        │   │
│  │  $TimeString    │  Current time string                        │   │
│  │  $AccessLevel   │  Current user security level                 │   │
│  │  $Operator      │  Current logged-in user name                 │   │
│  │  $NewAlarm      │  New alarm flag                              │   │
│  │  $LogicRunning  │  Script execution state (readable/writable)  │   │
│  │  ...            │  100+ system Tags in total                    │   │
│  └─────────────────┴─────────────────────────────────────┘   │
└──────────────────────────────────────────────────────────────┘
```

#### 2.5.2 Key Attributes of a Tag

The configurable attributes of each InTouch Tag include:

| Attribute category | Sub-attribute | Description |
|----------|--------|------|
| **Basic attributes** | Tagname, Comment, Type | Unique identifier name, comment, data type |
| **Alarm attributes** | Alarm Group, Alarm State, Priority | Alarm group, alarm value setpoints (HH/HI/LO/LOLO), priority 1-999 |
| **History attributes** | Log Data, Log Deadband, Retentive | Whether to log history, log deadband, whether to retain pre-power-off state |
| **I/O attributes** | Access Name, Item Name | Remote data source connection (specified communication server and item address) |
| **Event attributes** | Log Events, Event Priority | Whether to log events (Tag value change records), event priority |
| **Security attributes** | Minimum Access Level | Minimum security level required to read/write this Tag |
| **Extended attributes** | Dotfields (.field suffix attributes) | Runtime dynamic access to Tag sub-state: .Alarm, .Quality, .TimeStamp, .HiLimit, etc. |

#### 2.5.3 Tag-based → Object-based Evolution

This is the most important technical lesson in InTouch's history, and directly corresponds to OpenDIADS D7 (avoiding the Tag-centric design) decision:

| Stage | Model | Advantages | Limitations |
|------|------|------|------|
| **Tag-based** (InTouch 1.0-9.x) | Global flat Tag list | Simple and intuitive, clear concepts | Engineering not reusable, Tag explosion, no hierarchy |
| **SuperTag** (InTouch 7.0+) | Tag template (associated Tag group) | Partial reuse, structural templating | Data structure template only, no behavior encapsulation, no inheritance |
| **ArchestrA Object** (System Platform 1.0+) | Object-oriented (attributes + scripts + graphics) | Inheritance, polymorphism, deployment management | Steep learning curve, over-engineering risk |
| **InTouch Unlimited** (2024+) | Hybrid model (Unlimited Tags + Object Templates) | Simplified object creation, automatic template generation | Under construction, backward compatible |

### 2.6 QuickScript Script Engine

QuickScript is InTouch's proprietary scripting language; its syntax is close to Visual Basic, but the compilation and execution environment is fully embedded in WindowViewer.

#### 2.6.1 Seven Script Types (classified by trigger)

| Script type | Trigger | Typical use |
|----------|--------|----------|
| **Application Script** | On Startup / While Running / On Shutdown | Initialize variables, background loop logic, system state maintenance |
| **Window Script** | On Show / While Showing / On Hide | Window-level logic (load data, timed refresh, release resources) |
| **Key Script** | On Key Down / While Down / On Key Up | Keyboard shortcuts, custom hotkeys |
| **Condition Script** | On True / While True / On False / While False | Condition logic based on Tag values (such as IF PumpFail THEN alarm()) |
| **Data Change Script** | Tag value change (once only) | Alarm handling, calculation linkage, event response |
| **Action Script** | Operator clicks a graphic object (once/periodic) | Button actions, screen navigation, command dispatch |
| **ActiveX Event Script** | ActiveX control event (such as Click/DoubleClick) | Third-party control integration |

#### 2.6.2 QuickScript Language Characteristics

```
// Basic syntax example — condition script: OnTrue for Alarm_Pump_Fail
IF Alarm_Pump_Fail AND NOT Ack_Required THEN
    Ack_Required = 1;
    Ack_Operator = WhoAmI();         // get the current Windows user
    Ack_Time = StringFromTime(Time(), 3);
    
    // send email notification
    SendEmail("operator@company.com", 
               "Pump Alarm", 
               "Pump 1 has failed at " + StringFromTime(Time(), 3));
ENDIF;

// Indirect Tag usage example — runtime dynamic I/O binding switch
IF PumpNo == 1 THEN
    IndPumpRPM.Name = "PumpRPM1";
ELSE
    IndPumpRPM.Name = "PumpRPM2";
ENDIF;

// Accessing Tag's .field properties
// MyTag.Alarm      — alarm state
// MyTag.Quality    — data quality
// MyTag.TimeStamp  — time stamp
// MyTag.HiLimit    — high alarm limit
```

**Key language characteristics**:

| Feature | Description |
|------|------|
| **Built-in function library** | Math functions, trigonometry, string functions, file I/O, SQL access, DDE communication, alarm management |
| **QuickFunction** | Reusable user-defined functions stored in the QuickFunction library |
| **OLE object invocation** | Access native Windows features via OLE (registry read/write, dialog boxes, external program launch) |
| **ActiveX integration** | Can embed and use almost any Windows ActiveX control |
| **$LogicRunning control** | Runtime suspend/resume of all synchronous script execution |
| **Async vs sync** | Asynchronous scripts do not block the UI thread; data change scripts execute synchronously |

#### 2.6.3 Script Evolution: QuickScript → QuickScript.NET

InTouch 10.0 began introducing QuickScript.NET, which adds on top of traditional QuickScript:
- **.NET function support**: can directly call .NET Framework library functions
- **C# script capability**: use C# syntax in ArchestrA scripts
- **Enhanced debugging**: step-through debugging, breakpoints, variable inspection in the IDE

### 2.7 Communication Architecture — I/O Server Model

InTouch's communication architecture is its hub for interacting with PLC/devices, having evolved from DDE to SuiteLink and then to OPC UA.

#### 2.7.1 Communication Protocol Stack

```
┌──────────────────────────────────────────────────────────────┐
│                    InTouch Communication Layer                 │
│  ┌──────────────────────────────────────────────────────┐    │
│  │            InTouch Application (WindowViewer)         │    │
│  │              I/O Tags (Access Name + Item Name)       │    │
│  └────────────────────┬─────────────────────────────────┘    │
│                       │                                       │
│  ┌────────────────────▼─────────────────────────────────┐    │
│  │              Access Name Abstraction Layer              │    │
│  │  ┌──────────┬───────────┬───────────┬──────────┐      │    │
│  │  │ SuiteLink │ DDE/FastDDE│ OPC DA/UA │ MQTT     │      │    │
│  │  │ (TCP/IP)  │ (Legacy)  │ (DA Server)│          │      │    │
│  │  └──────────┴───────────┴───────────┴──────────┘      │    │
│  └────────────────────┬─────────────────────────────────┘    │
│                       │                                       │
│  ┌────────────────────▼─────────────────────────────────┐    │
│  │              I/O Server Layer                           │    │
│  │  ┌────────────────────────────────────────────────┐   │    │
│  │  │  DA Server / OI Server / FSGateway             │   │    │
│  │  │  - DASABCIP    (Allen-Bradley EtherNet/IP)     │   │    │
│  │  │  - DASSIDIR    (Siemens S7 via TCP)            │   │    │
│  │  │  - DASMBSerial (Modbus RTU/ASCII Serial)       │   │    │
│  │  │  - DASMBTCP    (Modbus TCP)                    │   │    │
│  │  │  - OI Gateway  (OPC to SuiteLink bridge)       │   │    │
│  │  │  - FSGateway   (universal data access gateway) │   │    │
│  │  └────────────────────────────────────────────────┘   │    │
│  └────────────────────┬─────────────────────────────────┘    │
│                       │                                       │
│  ┌────────────────────▼─────────────────────────────────┐    │
│  │              Physical Device Layer                      │    │
│  │  PLC | RTU | DCS | smart meters | barcode readers | other devices │    │
│  └──────────────────────────────────────────────────────┘    │
└──────────────────────────────────────────────────────────────┘
```

#### 2.7.2 Communication Protocol Comparison

| Protocol | Transport layer | Characteristics | Current status |
|------|--------|------|----------|
| **SuiteLink** | TCP/IP | VTQ (Value/Time/Quality), high performance, detailed diagnostics | Recommended (industrial-grade TCP communication) |
| **DDE (Dynamic Data Exchange)** | Windows messages | Traditional Windows inter-process communication | Outdated, backward-compatible only |
| **FastDDE** | Windows messages | Improved DDE (fewer messages) | Slow phase-out |
| **NetDDE** | NetBIOS | Network extension of DDE | Eliminated |
| **OPC DA (Data Access)** | COM/DCOM | Industrial standard data access | Mature and stable, widely used |
| **OPC UA (Unified Architecture)** | TCP/HTTPS | Platform-independent, secure, extensible | Current mainstream (InTouch can act as OPC UA Server) |
| **MQTT** | TCP | IoT protocol, lightweight publish/subscribe | Newly supported (2023+) |
| **Access Name** | Abstraction layer | Logical connection name, shields protocol differences | Core design |

**Access Name mechanism**:
Access Name is the key abstraction of the InTouch communication architecture — each Access Name defines a logical connection from InTouch to the I/O Server (protocol + node name + application name + topic name). When configuring I/O Tags in WindowMaker, you only specify the Access Name and Item Name, without needing to know underlying protocol details. At runtime, the `IOSetAccessName()` function can switch to an alternate I/O Server.

#### 2.7.3 InTouch as OPC UA Server

Starting from InTouch 2023, InTouch can act as an OPC UA Server to expose data externally:
- Publish InTouch Tags as OPC UA variable nodes
- Support the OPC UA Data Access specification
- Allow third-party OPC UA Clients (such as Ignition, supervisory MES) to directly read InTouch data
- Security: supports certificate authentication and encrypted communication

### 2.8 InTouch OMI (Operations Management Interface)

OMI is AVEVA's answer to modern Web visualization, solving the limitation that traditional WindowViewer can only run on the Windows desktop.

**OMI core features**:

| Feature | Description |
|------|------|
| **HTML5 native** | Based on the Web technology stack, runs in any modern browser, no ActiveX or plugins required |
| **Responsive design** | Built once, adaptively deployed to desktop, tablet, phone, large screen |
| **Situational awareness UI** | Automatically adjusts display content based on user role, device type, current location |
| **App architecture** | OMI Apps are embeddable card-style functional units (trends, alarms, maps, KPI), extensible via plugin mechanism |
| **Dynamic auto-generation** | Automatically generates screens based on template definitions, avoiding repeated drawing for each class of device |
| **Multi-user collaboration** | Multiple engineers develop the same application simultaneously in the cloud or on-premise |
| **Modern UX** | Pop-up side panels, multi-level window structure, gesture control (zoom/pan), historical playback |
| **Situational Awareness** | Situational-awareness color schemes and navigation patterns based on the ISA-101 standard |

**Relationship between OMI and WindowViewer**:
OMI is not a replacement for WindowViewer, but a newly added visualization option. Traditional InTouch applications can continue to run in WindowViewer, and OMI ViewApp can be mixed within the same System Platform project.

### 2.9 InTouch Edge HMI

InTouch Edge HMI (formerly InTouch Machine Edition / InduSoft) is positioned in the embedded and small-form-factor HMI market:

| Dimension | InTouch Edge HMI | InTouch Classic |
|------|-----------------|-----------------|
| **Target platform** | Windows Embedded OS, embedded panels | Windows Desktop/Server |
| **Installation footprint** | Compact (< 500 MB) | ~4.5 GB |
| **License model** | Per-device license, low cost | Per-Tag/node license |
| **Object templates** | Limited | Full (ArchestrA) |
| **Applicable scenarios** | OEM device embedded panels, small on-premise HMI | Control room operator stations, enterprise-level SCADA |
| **Communication protocols** | OPC UA, Modbus, MQTT, 60+ protocols | SuiteLink + DA/OPC Servers |

### 2.10 Distributed Architecture

System Platform supports flexible scaling from single machine to large-scale distributed systems:

```
┌──────────────────────────────────────────────────────────────┐
│            Enterprise-level System Platform Distributed Deployment │
├──────────────────────────────────────────────────────────────┤
│  ┌─────────────────────────────────────────────────────────┐ │
│  │                    Enterprise Network Layer              │ │
│  │  ┌─────────────────────────────────────────────────────┐│ │
│  │  │ AVEVA Connect / PI System / ERP / MES / Cloud       ││ │
│  │  └─────────────────────────────────────────────────────┘│ │
│  └────────────────────┬────────────────────────────────────┘ │
│                       │                                       │
│  ┌────────────────────▼────────────────────────────────────┐ │
│  │                    GR Node                               │ │
│  │  Galaxy Repository (SQL Server) + Historian Server      │ │
│  │  ← centralized configuration + historical data + redundant config │ │
│  └────────────────────┬────────────────────────────────────┘ │
│                       │                                       │
│     ┌─────────────────┼─────────────────┐                    │
│     ▼                 ▼                  ▼                    │
│  ┌─────────┐    ┌──────────┐    ┌──────────────┐             │
│  │AppEngine1│    │AppEngine2│    │ RDS / Web    │             │
│  │ (Primary)│    │ (Primary)│    │ (Terminal     │             │
│  │ - Area A │    │ - Area C │    │  Services)    │             │
│  │ - Area B │    │ - Area D │    │ (15-30 sessions) │             │
│  └────┬────┘    └────┬─────┘    └──────┬───────┘             │
│       │              │                 │                      │
│  ┌────▼────┐    ┌────▼─────┐    ┌─────▼────────┐             │
│  │AppEngine1│    │AppEngine2│    │ InTouch OMI  │             │
│  │ (Backup) │    │ (Backup) │    │ ViewApps     │             │
│  └─────────┘    └──────────┘    │ (HTML5 client)│             │
│                                 └──────────────┘             │
│                       │                                       │
│  ┌────────────────────▼────────────────────────────────────┐ │
│  │                   Field Devices and I/O                  │ │
│  │  PLC / RTU / smart meters (via DA Server / OPC UA)      │ │
│  └─────────────────────────────────────────────────────────┘ │
└──────────────────────────────────────────────────────────────┘
```

**Key distributed concepts**:

| Concept | Description |
|------|------|
| **WinPlatform** | The representation object of each physical/virtual computer in Galaxy |
| **AppEngine** | Application engine — the background service that runs Automation Objects. Recommended no more than 2 AppEngines per logical processor |
| **ViewEngine** | Visualization engine — the background service that manages InTouch/OMI ViewApp |
| **Area** | The organizational grouping of objects, determining which AppEngine an object runs on |
| **Redundancy** | AppEngine supports Primary/Backup pairs, with automatic failover (~15 seconds) |
| **NAD** | Network Application Development — the network distribution mechanism of traditional InTouch applications |
| **RDS (Remote Desktop Services)** | Terminal services deployment — remote desktop access for 15-30 concurrent sessions |
| **InTouch Access Anywhere** | HTML5-based remote desktop access (no RDP client required) |

**Deployment model recommendations**:

| Application scale | I/O points | Recommended architecture | Redundancy |
|----------|---------|---------|------|
| Small | < 25,000 | Single-node All-in-One | Not required |
| Medium | 50,000-200,000 Historized Tags | Client-Server + redundant AppEngine | Primary/Backup |
| Large | > 200,000 Historized Tags | Multiple AppEngines + distributed GR + RDS | Full redundancy |
| SCADA (wide area network) | Hierarchical architecture | Tier-2 Historian rollup | Multi-level redundancy |

### 2.11 Security Model

InTouch's security is based on the following layered architecture:

| Security layer | Implementation | Description |
|--------|---------|------|
| **OS authentication** | Windows Active Directory / LDAP / Local Users | Recommended to use AD — centralized management, avoiding per-machine user maintenance |
| **ArchestrA security** | Galaxy-level role-based access control (RBAC) | Relational security — defines operator permissions on Galaxy objects/features |
| **Application-level security** | WindowViewer security scripts + $AccessLevel system Tag | Runtime show/hide of features based on user level |
| **Tag-level security** | Minimum Access Level of Tagname Dictionary | Controls who can read/write specific Tags |
| **Network security** | TLS node-to-node encryption | Encrypted communication between InTouch nodes, GR, and AppEngines |
| **AVEVA Identity Manager** | Centralized identity management (integrated with AVEVA Connect) | Single sign-on (SSO), cloud authentication |
| **Audit trail** | Galaxy Audit Trail + InTouch Log | Records all operation logs and configuration changes |
| **21 CFR Part 11** | Electronic signature + audit trail + non-repudiation | Pharmaceutical and life sciences compliance |
| **Patch Management** | Centralized patch management — push updates from the central node to all networked machines | Reduces maintenance windows |

---

## 3. Functional Overview

### 3.1 Visualization

InTouch provides the most mature visualization capability in industrial HMI:

| Feature | Technical implementation | Description |
|------|---------|------|
| **Vector graphics** | WindowMaker built-in drawing elements (lines, rectangles, ellipses, polygons, text) | Supports gradient fill, transparency, rotation, scaling |
| **Bitmaps/images** | BMP, JPG, PNG, SVG (2023+) | Device photos, flowcharts, plant layouts |
| **Symbol Library** | Preset ISA standard symbols (pumps, valves, motors, tanks, conveyors) | Ready out of the box, reducing engineering effort by 80% (AVEVA claim) |
| **Industrial Graphics** | Created by ArchestrA Symbol Editor, object-oriented encapsulation | Embedded animation, data binding, templating |
| **Wizard** | Pre-configured composite objects (such as alarm browsers, trend controls, gauge panels) | Drag-and-drop ready to use |
| **Animation Links** | Value display, color change, position movement, size scaling, visibility, orientation, blinking, disabling, tooltips | Binds Tag values/expressions, no scripting required |
| **Symbol Wizard** | Configurable-parameter Wizard templates | Designer defines the configuration UI, consumers use it |

**Industrial Graphics example**:
```
// Industrial Graphic definition of one pump
PumpSymbol:
  - Visual Elements:
    - PumpBody (Ellipse, fill color = if Running then Green else Gray)
    - DirectionArrow (Polygon, visible = Running, rotation direction = Forward)
    - SpeedLabel (Text, text = Speed value + " RPM")
  - Custom Properties:
    - Running: Boolean   (exposed for binding)
    - Speed: Real        (exposed for binding)
    - LabelText: String  (configurable by consumer)
```

### 3.2 Alarm Management (Distributed Alarm System)

InTouch's Distributed Alarm System is one of the most subtle parts of its architecture.

#### 3.2.1 Alarm Architecture

```
┌──────────────────────────────────────────────────────────────┐
│                  InTouch Distributed Alarm System              │
├──────────────────────────────────────────────────────────────┤
│  ┌──────────────────────────────────────────────────────────┐│
│  │  Alarm Provider                                            ││
│  │  - InTouch local Tag alarms                               ││
│  │  - Application Server object alarms                       ││
│  │  - External Alarm Providers (SPC Pro, QI Analyst, third party)││
│  │  - Customized via Wonderware Alarm API Toolkit             ││
│  └────────────────────┬─────────────────────────────────────┘│
│                       │ SuiteLink (VTQ)                       │
│                       ▼                                       │
│  ┌──────────────────────────────────────────────────────────┐│
│  │  Alarm Manager                                             ││
│  │  ┌─────────────────┬────────────────────────────────┐    ││
│  │  │ Summary Alarms   │ Historical Alarms & Events     │    ││
│  │  │ (current active alarms) │ (in-memory buffer, configurable size) │    ││
│  │  └─────────────────┴────────────────────────────────┘    ││
│  └────────────────────┬─────────────────────────────────────┘│
│                       │                                       │
│     ┌─────────────────┼─────────────────┐                    │
│     ▼                 ▼                  ▼                    │
│  ┌──────────┐  ┌──────────────┐  ┌──────────────┐           │
│  │ Alarm DB │  │ Alarm Printer│  │ Alarm Consumer│          │
│  │ Logger   │  │ (prints alarms)│ │ ActiveX control│          │
│  │ (SQL DB) │  │              │  │ - Alarm Viewer │          │
│  │          │  │              │  │ - Alarm Pareto │          │
│  │          │  │              │  │ - Alarm Tree   │          │
│  └──────────┘  └──────────────┘  └──────────────┘           │
└──────────────────────────────────────────────────────────────┘
```

#### 3.2.2 Alarm Types

| Alarm type | Description | Applicable scenarios |
|----------|------|----------|
| **Value Alarm** | Threshold judgment based on Tag value | Most common. Four levels: HIHI, HI, LO, LOLO |
| **Deviation Alarm** | Deviation of actual value from target value | Setpoint-controlled deviation monitoring |
| **Rate-of-Change Alarm** | Tag value change rate over limit | Rapid rise/fall trend warning (such as reactor temperature rise) |
| **Event** | Tag value change record | Complete record of operator actions/scripts/I/O sources |

#### 3.2.3 Distributed Alarm Core Features

| Feature | Description |
|------|------|
| **Provider-Consumer model** | Decoupling of alarm producer nodes (Provider) and consumer nodes (Consumer) |
| **Distributed alarm records** | Alarms on multiple nodes form one logical alarm set |
| **Millisecond timestamp** | Alarm timestamp generated on the Provider side, accurate to milliseconds, using UTC time |
| **Seamless failover** | Backup alarm Provider automatically takes over when the primary node disconnects, and re-synchronizes confirmed alarms after the primary node recovers |
| **Alarm query** | Query active/historical alarms from internal alarm memory or SQL Server alarm database |
| **Filtering and suppression** | Filter by alarm class, Tag, group; alarm suppression can silence alarm display per node |
| **Remote acknowledgment** | Operators can acknowledge alarms from any network node, with acknowledgment info including the operator node name |
| **Auto-acknowledgment** | Auto-acknowledge when the configured alarm returns to normal (Auto-Acknowledge) |

### 3.3 Historical Data and Trends (Historian & Trending)

| Feature | Implementation | Description |
|------|------|------|
| **InTouch local history** | LGH files (Log History) | WindowViewer built-in historical logging, with configurable deadband and fixed-interval logging |
| **AVEVA Historian** | Professional time-series database (Block technology on top of SQL Server) | Storage speed hundreds of times faster than standard relational databases, storage space only a fraction |
| **Historian Client** | Trend control (ActiveX/.NET) | Interactive trend chart: zoom, pan, cursor readout, multi-pen comparison |
| **History Playback** | Historical playback | Playback of historical HMI screens in a video-like form, analyzing historical operations without script configuration |
| **Distributed historian** | Remote history Provider | Retrieve historical data from any InTouch node or Historian Server on the network |
| **Statistical calculation** | Real-time statistics | Automatic calculation of min/max/average/standard deviation, no coding required |

**Historian Block technology**:
Block is the core innovation of AVEVA Historian — compressing Tag data over continuous time intervals into blocks, including start value, end value, time range, and quality information. Compared to recording each sampled value one by one, Block storage greatly reduces I/O and disk usage.

### 3.4 Security and Auditing

See §2.11 for the detailed description of the security model. InTouch supports:
- **OS-integrated authentication**: Active Directory / LDAP centralized management
- **ArchestrA RBAC**: Galaxy-level role-based access control
- **Tag-level security**: each Tag can be configured with a minimum access level
- **Area security**: access permissions partitioned by factory area/production line
- **Electronic signature** (FDA 21 CFR Part 11 compliance): operation confirmation + audit trail
- **TLS encryption**: node-to-node encrypted communication
- **Centralized patch management**: central node pushes updates
- **$AccessLevel system Tag**: runtime dynamic control of UI visibility based on user level

### 3.5 Recipe Management

InTouch has a built-in Recipe Manager tool:

| Feature | Description |
|------|------|
| **Recipe Template** | Spreadsheet-style interface to define recipe templates (template file .csv) |
| **Unit mapping** | Recipe parameters mapped to the actual Tags of a specific production unit (such as PLC setpoints) |
| **Recipe operations** | Load (load recipe values into PLC), Save (read current values from PLC and save as a recipe), Delete |
| **Security control** | Recipe loading requires $AccessLevel >= Recipe SecurityLevel |
| **Error Handling** | Automatic handling of recipe load failures (blocks loading when PLC is disconnected) |

In addition, AVEVA Recipe Management is offered as an independent product with more advanced recipe management:
- ISA-88 standard recipe procedure execution
- Recipe version management and electronic signature
- Browser interface (embeddable in InTouch)
- OPC UA interface (integrates with any control system)

### 3.6 SPC (Statistical Process Control)

InTouch SPC Pro provides:
- Control charts (X-bar, R, S, P, NP, C, U, EWMA)
- Process capability analysis (Cp, Cpk, Pp, Ppk)
- Alarm rules (Western Electric rules, Nelson rules)
- Real-time data collection and statistical calculation
- Integration into the distributed alarm system

### 3.7 Redundancy and High Availability

| Redundancy level | Implementation | Failover time |
|------|------|------------|
| **AppEngine redundancy** | Primary/Backup pairs, AppEngine state synchronization | ~15 seconds |
| **Galaxy Repository redundancy** | SQL Server Always On / Mirroring | Depends on SQL configuration |
| **Historian redundancy** | Tier-2 rollup + local buffering | < 30 seconds |
| **I/O Server redundancy** | Multiple DA Servers + Access Name switching | ~5-10 seconds |
| **Network redundancy** | Dual NIC bonding | Real-time |

### 3.8 Multi-language Support

InTouch supports runtime language switching (German, Japanese, French, Simplified Chinese, etc.), including:
- Static text translation
- Tag alarm message translation
- Error message translation
- IDE-level language switching for managed applications

---

## 4. Current Status and Ecosystem

### 4.1 Latest Version and Updates

| Product | Version | Release date |
|------|------|---------|
| InTouch HMI | 2023 R2 | End of 2023 |
| System Platform | 2023 R2 | End of 2023 |
| InTouch Unlimited | — | New pricing launched June 2024 |
| OMI | 2023 R2 | Included in System Platform |
| Historian | 2023 R2 | Included in System Platform |

**Key updates in 2024**:
- InTouch Unlimited new pricing model (removes Tag limits)
- Development tools free
- Modernized installation program
- Rapid content creation from OPC UA and MQTT sources
- Open-source script enhancements
- Unified visualization (InTouch/Edge convergence roadmap)
- CONNECT accelerates development and AI/ML development assistance

### 4.2 Installed Base

InTouch and its predecessor Wonderware are recognized as the **HMI/SCADA product with the largest installed base** globally:
- Historical third-party survey (2003 ARC Advisory Group): Wonderware accounted for ~15% of the global HMI market (competitors Siemens 12%, Rockwell 10%, GE/Intellution 10%)
- The industry widely considers AVEVA InTouch/System Platform to hold **more than 1/3** of the installed base in process industries
- More than 90% of leading industrial enterprises use AVEVA software

### 4.3 Industry Coverage

| Industry | Typical application | InTouch advantages |
|------|---------|-------------|
| **Food and beverage** | Batch production monitoring, recipe management, CIP cleaning | Recipe Manager + batching templates |
| **Water treatment/wastewater** | SCADA monitoring, pump station control, water quality monitoring | Wide-area SCADA architecture + remote telemetry |
| **Oil and gas** | Pipeline SCADA, wellhead monitoring, refinery | Large-scale distributed architecture + redundancy |
| **Chemicals** | Reactor monitoring, batch control | Alarm management + recipe management |
| **Pharmaceutical** | FDA compliance, electronic signature, audit trail | 21 CFR Part 11 certification + electronic batch records |
| **Power/utilities** | Substation monitoring, power plant SCADA | Redundancy + fast alarm |
| **Mining/metals** | Mineral processing plant monitoring, material handling | Large-scale I/O + trend analysis |
| **Infrastructure** | Building automation, tunnel monitoring, airports | Multi-protocol connectivity |

### 4.4 Partner Ecosystem

AVEVA's partner ecosystem is one of its main competitive advantages:

| Ecosystem component | Description |
|----------|------|
| **System integrators (SI)** | Global certified integrator network, providing project delivery, custom development, local support |
| **OEM partners** | Device manufacturers embedding InTouch/Edge HMI |
| **Technology partners** | Third-party providers of communication drivers, databases, reports, MES extensions |
| **Heroes HQ** | AVEVA official technology forum — knowledge base, community Q&A, best-practice sharing |
| **Training resources** | Video tutorials, certification courses, documentation center (docs.aveva.com) |
| **AVEVA Connect** | Cloud-based industrial intelligence platform — unified data view across factories/supply chains |

### 4.5 Community and Support

| Channel | Description |
|------|------|
| **Official documentation** | docs.aveva.com — complete online product documentation |
| **Heroes HQ** | Official technology community |
| **Training** | AVEVA certified training courses (classroom/online) |
| **Technical support** | Via AVEVA Global Customer Support portal |
| **Industry community** | PLC-HMI-SCADAs.com, Reddit r/SCADA, LinkedIn groups |

### 4.6 Support Lifecycle

| Phase | Duration | Service content |
|------|---------|---------|
| **Mainstream Support** | ~5 years | Full support: patches, hotfixes, product updates, phone support |
| **Extended Support** | ~2 years | Limited support: security patches and P1 issues only |
| **Self-Support** | Perpetual | Knowledge base and basic diagnostics only — no patches, no new updates |

---

## 5. Market Positioning

### 5.1 Competitive Landscape Overview

| Competitor | Developer | Core advantage | InTouch's comparative advantage/disadvantage |
|----------|--------|---------|------------------------|
| **Ignition** | Inductive Automation | Unlimited licensing model, Web-native architecture, cross-platform | InTouch has larger installed base, more mature ArchestrA object model, but higher license cost |
| **WinCC** | Siemens | Tight coupling with SIMATIC PLC, TIA Portal integration | InTouch has better multi-vendor support, but Siemens has stronger ecosystem lock-in |
| **FactoryTalk View** | Rockwell Automation | Tight coupling with Allen-Bradley PLC, PlantPAx system | InTouch is more cross-vendor compatible, but FTView is optimal within the AB ecosystem |
| **iFIX** | Emerson (GE Digital) | Distributed architecture, water/power/oil & gas industry experience | InTouch has a more complete alarm system and object model |
| **GENESIS64** | Iconics | Native 64-bit, OData REST API, 3D visualization | InTouch has the installed-base advantage, but Iconics is more aggressive in technology updates |
| **Citect SCADA** | AVEVA (same company) | High-performance drivers, mining/metals industry | Same parent company, targeting different markets — Citect has advantages in Australia and China |

### 5.2 Direct Comparison with Ignition (the most important competitive relationship)

| Dimension | InTouch / System Platform | Ignition |
|------|--------------------------|----------|
| **License model** | Historical: per-Tag ladder. 2024+: Unlimitied subscription/perpetual | Per-server license, unlimited Tags/clients/projects |
| **Price reference** | Unlimited Professional ~$20,000 | Platform Base ~$10,000-20,000 |
| **Web client** | InTouch OMI (HTML5) + RDS | Perspective (native HTML5 React) |
| **Engineering IDE** | WindowMaker + ArchestrA IDE (desktop) | Ignition Designer (Web browser) |
| **Scripting language** | QuickScript + .NET (C#) | Python (Jython 2.7) |
| **Data model** | Object-oriented (ArchestrA) → but backward-compatible with Tag | Unified Tag Provider model |
| **Installation dependencies** | Windows Only + SQL Server | Java + database (multi-platform) |
| **Redundancy model** | AppEngine Primary/Backup + Galaxy redundancy | Gateway Network Redundancy |
| **MQTT support** | Newly added (2023+) | Native Sparkplug B (Cirrus Link deep integration) |
| **Community** | Traditional SI network + Heroes HQ | Very active forum + Inductive University |

> **Core issue**: Ignition's unlimited licensing + Web-native architecture is taking new market share away from InTouch, especially in new projects and small/mid-size enterprises. InTouch's response is InTouch Unlimited (2024) + free development tools.

### 5.3 Market Positioning Analysis

| Scenario | Recommended solution | Reason |
|------|---------|------|
| Existing InTouch/Wonderware legacy systems | **Keep InTouch** | Migration cost is extremely high (several months of engineering), upgrade path is mature |
| New large-scale enterprise process SCADA | InTouch + System Platform | ArchestrA object model is extremely effective for multi-site standardization |
| New vendor-neutral small/mid-size systems | **Ignition** (usually better) | Lower license cost, more modern Web architecture |
| Siemens PLC-centric factories | **WinCC Unified** | Native S7 integration, no OPC protocol conversion delay |
| Allen-Bradley PLC-centric factories | **FactoryTalk View** | Native EtherNet/IP, PlantPAx process object library |
| Only need embedded HMI (OEM) | InTouch Edge HMI | Compact installation, low cost, multi-protocol support |
| Pharmaceutical/life sciences (21 CFR Part 11) | InTouch + AVEVA Recipe Mgt | Electronic signature, audit trail, batch reports — full-stack compliance |
| Greenfield IIoT / Web-first | AVEVA Operations Control or Ignition | Browser-native, containerized, model-driven deployment |

### 5.4 Pricing Competitiveness Analysis

InTouch's pricing structure is one of its biggest competitive disadvantages, but the InTouch Unlimited reform in 2024 is changing this landscape:

| Historical pain point | 2024 reform |
|----------|-----------|
| Per-Tag ladder pricing, over-limit requires "discard old license and repurchase" | Unlimited model: unlimited Tags/clients/extensibility |
| Development environment requires an additional license purchase | **Development tools free** |
| License upgrades are "discard-and-replace" (discard & replace) | Subscription optional, perpetual license + Upgrade Protection |
| Low license transparency (quotes only via partners) | Improving — Standard/Professional reference prices public |
| Full product stack licensing is expensive (Historían + Reporting + MES separately licensed) | InTouch Unlimited already includes Historian + Reporting |

**TCO (total cost of ownership) comparison** (estimates):

| Scenario | InTouch (traditional) | InTouch Unlimited | Ignition | WinCC |
|------|---------------|-------------------|----------|-------|
| 500 Tag single machine | ~$5,000-8,000 | ~$12,000 (Standard) | ~$10,000 | ~$5,000-8,000 |
| 5000 Tag + 10 clients | ~$50,000-100,000 | ~$20,000 (Professional) | ~$20,000-30,000 | ~$25,000-40,000 |
| Enterprise multi-site | Custom quote | ~$20,000/2 nodes | ~$50,000+ (multi-Gateway) | Custom quote |

---

## 6. Product Features

### 6.1 ArchestrA Object-Oriented Paradigm — Industry First

ArchestrA is InTouch's most core technology differentiation advantage. When it was launched around 2002, the entire HMI/SCADA industry was still stuck at the level of the flat Tag model. ArchestrA's object-oriented automation concept was revolutionary at the time:

- **Templating engineering**: devices/processes are modeled as reusable object templates. A "pump" template is defined as PumpTemplate, containing all attributes (speed, current, temperature, alarm limits), script logic (start-stop interlock, fault detection), and graphical representation (pump symbol). Any type of pump simply derives an instance from this template.
- **Inheritance**: derived templates can inherit all attributes of the parent template and override specific attributes (e.g., TypeA_Pump overrides MaxRPM = 3000).
- **Containment**: objects can contain child objects, forming a natural process hierarchy (e.g., Tank → contains Pump + LevelSensor + Valve).
- **Version management**: when a template changes, all instances can manually or automatically inherit the change.

**Impact on the industry**: Rockwell introduced Add-On Instructions (AOI) and PlantPAx process objects in its Integrated Architecture; Siemens introduced Library and Typicals in TIA Portal — all of these can be traced back to ArchestrA's conceptual influence.

### 6.2 Galaxy Unified Configuration Repository

Galaxy solves the "configuration fragmentation" problem of traditional SCADA engineering:

- **Single source of truth**: all engineering design data is stored in a single SQL Server database, rather than scattered across the file systems of each View Node
- **Multi-engineer collaboration**: the check-out/check-in mechanism allows many engineers to work on the same Galaxy simultaneously
- **Logical namespace**: all object references use logical names (e.g., Pump_001) rather than physical addresses (e.g., `\\NodeA\AppEngine1\Pump_001`)
- **Deployment model**: configuration changes are pushed through a deployment workflow — objects are assigned to run on specific AppEngine nodes

### 6.3 The Longest Industrial HMI Heritage

InTouch's engineering experience accumulated since 1989 is an asset that competitors find hard to replicate:
- More than 35 years of field verification — boundary conditions, protocol compatibility issues, and license model iterations discovered in millions of engineering practices
- A vast deployed application base — many factories still run applications created 10-20 years ago with WindowMaker, and these applications continue to run stably in production environments
- Ecosystem inertia — tens of thousands of engineers worldwide are familiar with WindowMaker and QuickScript

### 6.4 AVEVA Ecosystem Integration

AVEVA's product portfolio provides InTouch with a complete software stack from the control layer to the enterprise layer:

| Level | Product | Relationship with InTouch |
|------|------|------------------|
| Field control | InTouch / Edge HMI | HMI visualization |
| Process control | System Platform | Object model + centralized management |
| Data management | Historian / PI System | Time-series data storage and analysis |
| MES/MOM | AVEVA MES / Batch / Workflow | Production execution and scheduling |
| Visualization | OMI + PI Vision | Web operation interface + enterprise dashboards |
| Optimization | AVEVA Insight / APC | Big data analytics and advanced process control |
| Cloud | AVEVA Connect | Unified cloud platform — data views across factories/supply chains |
| Unified operations | AVEVA Unified Operations Center | Enterprise-level operations center |

This one-stop integrated capability is one of the few offerings that can provide full ISA-95 level coverage, besides Siemens (TIA Portal + MindSphere) and Rockwell (FactoryTalk + Plex).

### 6.5 Communication Driver Breadth

InTouch has the industry's broadest device communication driver library (DA Servers/OI Servers), covering almost all mainstream PLC brands (Allen-Bradley, Siemens, Omron, Mitsubishi, Schneider, GE, ABB, etc.) and industrial protocols (Modbus, PROFIBUS, EtherNet/IP, PROFINET, DF1, Host Link, etc.).

### 6.6 Migration Story from Legacy to Modern

InTouch is undergoing a historic modernization transformation:
- WindowViewer (1990s Win32) → OMI (2020s HTML5)
- Windows Desktop only → multi-device (desktop + Web + mobile)
- Flat Tag → object template (ArchestrA)
- Fixed license ladder → unlimited/subscription license (Unlimited)
- Traditional QuickScript → QuickScript.NET + C# scripting
- Closed export → OPC UA Server + MQTT

---

## 7. Reference Value to OpenDIADS

### 7.1 ArchestrA Object Model — HAL Device Modeling Reference

ArchestrA's object-oriented paradigm has direct reference value for OpenDIADS HAL design:

| ArchestrA concept | OpenDIADS counterpart | Reference value |
|---------------|-------------|---------|
| **Object Template** | HAL Device Model | Defines the Signal/StreamChannel/RPC interface package of a class of devices |
| **Instance** | Device Instance | Runtime instantiation, bound to physical I/O or simulated I/O |
| **Containment** | Device Tree | Modules contain sub-modules (e.g., robot → joint → motor HAL Pin) |
| **Derived Template** | Device model inheritance | Base class device (GenericMotor) → derived device (SERVO_Motor) |
| **Deployment** | Task/Thread Assignment | Device instance assigned to a specific RT thread or I/O thread |
| **Attribute** | Signal / StreamChannel | ArchestrA's Attribute = OpenDIADS's Signal (with timestamp and quality) |

**Design patterns OpenDIADS can borrow**:
```
// ArchestrA-style HAL device model definition (conceptual example)
DeviceTemplate MotorBase:
  Signals:
    Running:     Bool    (output, write-only)
    Speed:       Float64 (output, write-only)
    Current:     Float64 (input, read-only)
    Temperature: Float64 (input, read-only)
    FaultCode:   Uint16  (input, read-only)
  StreamChannels:
    VelocityProfile: StreamChannel (output, history=1000)
  RPC:
    Enable():    void
    Disable():   void
    ResetFault(): void
    HomeAxis():  void

DeviceTemplate ServoMotor extends MotorBase:
  Signals:
    + Position:  Float64 (input, read-only)
    + Torque:    Float64 (input, read-only)
    + FollowingError: Float64 (input, read-only)
  RPC:
    + MoveTo(position: Float64, speed: Float64): void
    + Stop(): void
```

### 7.2 Galaxy Centralized Configuration — Studio IDE Configuration Management

Galaxy's centralized configuration database provides a reference model for OpenDIADS Studio's configuration management architecture:

| Galaxy feature | OpenDIADS reference | Recommendation |
|------------|-------------|------|
| **Single source of truth** | Studio Project file (YAML/JSON or SQLite) | All configuration in one project file, avoiding multi-file synchronization |
| **Multi-engineer collaboration** | Git-based version control + check-out/check-in metaphor | Studio integrates Git, supports branching/merging |
| **Logical namespace** | Device Tree + Signal naming (`component.interface.name`) | Use logical names instead of physical paths |
| **Deployment workflow** | Config Barrier (D17 decision) | Configuration changes queued to period boundaries, batch-applied to Runtime |
| **Template-instance** | Device Template Library | Studio provides device template library, drag-drop instantiation |
| **Object version management** | Git tags + semantic versioning | Device template version management |

**Key lesson — the complexity cost of Galaxy**:
Galaxy's drawback is that over-centralization brings operations and maintenance burden. OpenDIADS can adopt **lightweight Git-based configuration management** — configuration as code (Configuration as Code), replacing the complex centralized database with a Git repository. Git's merge/branch/version rollback capabilities naturally support multi-engineer collaboration.

### 7.3 WindowMaker ↔ WindowViewer — Studio ↔ Runtime Counterpart

InTouch's IDE/Runtime separation design is the most direct counterpart for OpenDIADS Studio ↔ Runtime separation:

| InTouch | OpenDIADS | Analysis |
|---------|---------|------|
| **WindowMaker** | Studio IDE | Graphical engineering environment |
| **WindowViewer** | Runtime Engine | Real-time execution environment |
| **Fast Switch** | Hot Reload | Test in Runtime immediately after editing |
| **NAD (Network Application Distribution)** | Runtime remote deployment | Deploy applications from Studio to Runtime nodes |
| **Managed Application** | Studio-Managed Project | IDE full lifecycle management (create → develop → deploy → operate) |
| **Tagname Dictionary** | Signal/StreamChannel Registry | Data point definition and management |

**Design differences to note**:

| Dimension | InTouch | OpenDIADS recommendation |
|------|---------|-------------|
| Data types | 4 types (Discrete/Integer/Real/Message) | 14 types (D12 decision: full IEC 61131-3 coverage) |
| Data model | Flat Tag → object (ArchestrA) | Native object-signal model (Signal/StreamChannel/RPC trichotomy) |
| Script triggering | 7 trigger types (Application/Window/Key/Condition/DataChange/Action/ActiveXEvent) | HAL layer needs no scripts — control logic lives in Runtime's PLC programs |
| Communication protocols | SuiteLink/DDE/OPC DA/UA hybrid | amw three-tier trait (HalTransport/HalDiscovery/HalQoS) unified abstraction |

### 7.4 Tag-based → Object-based Evolution — Historical Lessons

InTouch's evolution from the Tag model to the ArchestrA object model has fundamental reference value for OpenDIADS:

**Lesson 1: Do not start from flat Tags**
InTouch's Tag model was very appropriate in the 1990s (simple concepts, matching the PLC memory-mirror model of the time). But as system complexity grew, the fatal flaws of flat Tags were fully exposed:
- 100 pumps = 2000+ independent Tags. Each Tag's alarm configuration must be copied manually.
- The concept of "pump type" does not exist in the data model — only in the engineers' heads.
- Cross-project reuse is zero.

OpenDIADS should adopt the hierarchical naming model of **Signal (component.interface.name)** from day one, avoiding the flat Tag design.

**Lesson 2: The cost of backward compatibility is enormous**
After ArchestrA was introduced, InTouch had to support both Standalone (Tag-based) and Managed (Object-based) application modes simultaneously. The two modes have different script syntax (QuickScript vs .NET Script), different Tag access methods (direct Tag name vs Galaxy property path) — and these continue to add maintenance burden today.

OpenDIADS's HAL has only one data model: Signal/StreamChannel/RPC. Do not introduce a backward-compatible Tag mode.

**Lesson 3: Object model + graphic symbol binding**
One of ArchestrA's best design choices is binding object templates with Industrial Graphics — objects not only contain data and logic, but also their visual representation. OpenDIADS Studio should borrow this: users drag a device template into the screen, and the standard controls bound to all the device's Signals (value display, status light, trend chart, alarm indicator) are generated automatically.

### 7.5 InTouch OMI Modernization — Studio Web Front-end Reference

InTouch's modernization transformation from Win32 WindowViewer to HTML5 OMI provides key reference for OpenDIADS Studio:

| OMI feature | OpenDIADS Studio reference |
|----------|-------------------|
| **HTML5 native visualization** | Studio HMI Designer should be Web-based (React/Vue), free of desktop dependencies |
| **Responsive design** | Design once, adaptively deploy to multiple screen sizes (control room large screen, engineering laptop, tablet) |
| **Situational awareness UI** | Automatically adjust display content based on user role (operators see trends vs maintenance staff see diagnostics) |
| **App plugin architecture** | OMI Apps' plugin mechanism = Studio's extension/module system |
| **Dynamic screen generation** | Automatically generate standard monitoring screens based on device templates — reduces repetitive engineering |
| **Historical playback** | Playback of historical data during simulation/testing — extremely useful for the Simulator module |
| **Situational Awareness design** | ISA-101 standard color schemes and layout specifications — the golden standard of industrial UI |

**Specific recommendations for OpenDIADS Studio**:
- **Fully Web-based HMI design**: use React/Vue + Canvas/SVG to implement the industrial graphics editor
- **Core programming (PLC logic) desktop-first**: LSP + syntax highlighting + debugging for the IEC 61131-3 programming environment, with Web support still a technical challenge
- **Template-driven screen generation**: drag in Device Template → automatically generate standard UI controls bound to its Signal/StreamChannel/RPC
- **WebSocket real-time communication**: Studio front-end communicates with Runtime via WebSocket (counterpart to InTouch's SuiteLink)

### 7.6 Communication Architecture — amw Middleware Counterpart

InTouch's I/O Server model has reference value for OpenDIADS's amw (OpenDIADS Middleware) design:

| InTouch communication concept | OpenDIADS amw counterpart | Reference value |
|-----------------|-----------------|---------|
| **Access Name** | amw connection abstraction (Connection) | Shields underlying protocol differences — applications only specify logical connection names |
| **DA Server** | amw_transport implementation | Each protocol corresponds to one transport implementation |
| **SuiteLink (VTQ)** | Signals naturally carry Timestamp + Quality | OpenDIADS Signal already includes VTQ (D10/D11 decisions) |
| **OPC UA Server role** | amw external interface (OPC UA Pub/Sub) | Runtime can expose OPC UA Server interface externally |
| **FSGateway** | amw Gateway/Bridge | Cross-protocol data bridging |
| **IOSetAccessName() dynamic switching** | amw failover | Runtime switching of backup transport |
| **DASABCIP / DASSIDirect etc. dedicated drivers** | amw_transport protocol implementation | Each PLC protocol requires a dedicated transport plugin |

### 7.7 Alarm System — Distributed Alarm Architecture Reference

InTouch's distributed alarm system is an important reference for OpenDIADS's alarm management design:

| InTouch alarm feature | OpenDIADS reference |
|-----------------|-------------|
| **Provider-Consumer decoupling** | Alarm producers (Runtime nodes) and consumers (HMI clients) deploy independently |
| **Distributed alarm memory** | Alarms on multiple Runtime nodes form a logically unified view |
| **Provider-side timestamp** | Timestamp the moment the alarm occurs (independent of Consumer clock) |
| **Millisecond precision + UTC** | Cross-timezone SOE (Sequence of Events) reproduction |
| **Failover synchronization** | After backup node takes over, alarm acknowledgment state is re-synchronized |
| **Alarm query** | Query API for active alarms + historical alarms |
| **Filtering and suppression** | Flexible filtering by Area/Group/Severity |

### 7.8 Engineering Efficiency — Templating and Automation

InTouch's Industrial Graphics and automation libraries claim to reduce engineering effort by 80% — OpenDIADS Studio should build similar engineering efficiency mechanisms:

| InTouch efficiency mechanism | OpenDIADS implementation recommendation |
|-----------------|-----------------|
| Industrial Graphics Library | Studio device symbol library (drag-drop to use) |
| Symbol Wizard (configurable templates) | Studio component property panel (configurable parameters auto-generate bindings) |
| Managed Application (templated creation) | Studio project templates (with pre-configured device models and HMI layouts) |
| Multi-user collaboration (Galaxy Check-Out/In) | Git branches + Studio in-IDE conflict resolution UI |
| Automatic screen generation | Automatic screen generation engine based on Device Template |
| Fast Switch | Studio built-in simulation preview (preview in embedded Simulator immediately after editing) |

### 7.9 Redundancy Design Counterpart

| InTouch redundancy | OpenDIADS redundancy reference | Priority |
|-------------|----------------|--------|
| AppEngine Primary/Backup (~15s failover) | Runtime hot standby (ACTIVE/STANDBY mode) | Phase 2 |
| GR Node SQL Server Mirroring | Studio project storage high availability (Git + remote backup) | Phase 2 |
| Historian Tier-2 rollup | Simulation/test data tiered storage | Phase 3 |
| Access Name multi I/O Server switching | amw multi-transport failover | Phase 2 |

### 7.10 Pitfalls to Beware

From InTouch's development history, OpenDIADS should avoid:

1. **Technical debt of the Tag model**: OpenDIADS D10 decision has established the Signal/StreamChannel/RPC trichotomy — this is correct. Do not introduce flat Tags as a compatibility layer.
2. **Maintenance burden of dual product lines**: InTouch OMI vs WindowViewer, Classic InTouch vs System Platform running in parallel created long-term maintenance and technical support burden. OpenDIADS Studio should select a single technology stack (Web front-end + Rust back-end) to avoid vision fragmentation.
3. **License pricing transparency**: InTouch's "non-public pricing" model causes market distrust. If OpenDIADS commercializes in the future, it should consider public pricing or at least provide a clear quotation mechanism.
4. **Over-engineering**: the management complexity introduced by Galax + ArchestrA is a burden for small projects. OpenDIADS should maintain "progressive complexity" — small projects can use simplified configuration, and large projects unlock the full object model.
5. **Cost of backward compatibility**: InTouch still supports DDE, NetDDE, Group Var Tag (v7.11 legacy), traditional QuickScript syntax — these backward-compatibility commitments have seriously slowed the pace of modernization.
6. **Windows binding**: InTouch's deep dependence on Windows (COM/DCOM, ActiveX, SuiteLink's Windows performance counters) limits platform choice. OpenDIADS Runtime's Rust/C implementation can avoid this problem.
7. **Installation size bloat**: "even just installing InTouch requires downloading the 4.5GB System Platform repository" — this packaging approach increases deployment friction.

### 7.11 Summary: Key Reference Weight of InTouch for OpenDIADS

| Reference area | Importance | Applicable phase | Priority |
|---------|--------|--------|--------|
| ArchestrA object model → HAL Device Model design | Extremely high | Phase 1-2 | P0 |
| WindowMaker/WindowViewer → Studio/Runtime separation | Extremely high | Phase 1 | P0 |
| Tag-based → Object-based evolution lessons | Extremely high | Phase 1 (prevent design deviation) | P0 |
| Galaxy configuration management → Studio project management | High | Phase 2 | P1 |
| OMI Web modernization → Studio Web front-end | High | Phase 2 | P1 |
| Distributed alarm → OpenDIADS alarm management | Medium | Phase 2-3 | P2 |
| Redundancy design → Runtime high availability | Medium | Phase 2 | P2 |
| Engineering efficiency mechanisms → Studio UX design | Medium | Phase 2-3 | P2 |
| Commercial license model → OpenDIADS future business model | Low | Phase 3+ | P3 |

---

> **Document version**: v2.0
> **Date of writing**: 2026-07-13
> **Data sources**: AVEVA official documentation (docs.aveva.com), AVEVA System Platform Datasheet, InTouch HMI Concepts and Capabilities Guide, InTouch HMI Scripting and Logic Guide, InTouch HMI Data Management Guide, InTouch HMI Alarms and Events Guide, System Platform Sample Architecture, System Sizing Guidelines, AVEVA 2024 press release (BusinessWire), third-party SCADA comparative analysis (Industrial Monitor Direct, Anexee, Fortune Business Insights), Wikipedia
> **Annotation pending**: pricing information is based on third-party comparative analysis and inferences from the AVEVA 2024 press release; actual prices are subject to the latest quotation from AVEVA partners. Installed-base data is based on industry estimates; AVEVA has not publicly released official installation numbers.

## Appendix

### A. InTouch Product Family Comparison Table

| Current name | Historical name | Type | Status |
|----------|---------|------|------|
| AVEVA InTouch HMI | Wonderware InTouch | Classic PC HMI | Active development |
| InTouch Unlimited | — | Full-function HMI/SCADA (new license model) | Active development (2024+) |
| InTouch Edge HMI | Wonderware InTouch Machine Edition / InduSoft | Embedded HMI | Active development |
| AVEVA System Platform | Wonderware System Platform / ArchestrA System Platform | Enterprise SCADA platform | Active development |
| AVEVA OMI | Wonderware OMI | Web visualization framework | Active development |
| AVEVA Historian | Wonderware Historian / IndustrialSQL Server | Time-series database | Active development |
| AVEVA Operations Control | — | Subscription-based full-stack suite | Active development |
| AVEVA Edge | InduSoft Web Studio | Low-cost HMI | Active development (independent product line) |
| AVEVA Recipe Management | Wonderware Recipe Manager | Recipe management | Active development |
| AVEVA MES | Wonderware MES | Manufacturing execution system | Active development |

### B. Terminology Table

| Term | English/abbreviation | Description |
|------|----------|------|
| Tagname Dictionary | Tagname Dictionary | InTouch tag definition and management tool |
| WindowMaker | WindowMaker | InTouch development environment (IDE) |
| WindowViewer | WindowViewer | InTouch runtime environment |
| Galaxy | Galaxy | System Platform's centralized configuration database |
| QuickScript | QuickScript | InTouch's proprietary scripting language |
| AppEngine | AppEngine | Background service running Automation Objects |
| Platform | WinPlatform | Representation object of a physical computer in Galaxy |
| Access Name | Access Name | Definition of a logical connection to the I/O Server |
| SuiteLink | SuiteLink | Wonderware's TCP/IP industrial communication protocol |
| Distributed Alarm System | Distributed Alarm System | Provider-Consumer model alarm architecture |
| Network Application Development | NAD (Network Application Development) | InTouch application network distribution mechanism |
| Industrial Graphic | Industrial Graphic | ArchestrA's reusable graphic symbol |
| Managed Application | Managed Application | InTouch application managed by ArchestrA IDE |
| Operations Management Interface | OMI (Operations Management Interface) | HTML5 responsive visualization framework |
| Fast Switch | Fast Switch | WindowMaker ↔ WindowViewer fast switching |
| Block Technology | Block Technology | Historian's compressed storage technology |
| Value-Time-Quality | VTQ (Value-Time-Quality) | SuiteLink's data transmission triple |
| Situational Awareness | Situational Awareness | ISA-101 standard HMI design concept |
| Wildcard Symbol | Wildcard Symbol | InTouch symbol type that allows dynamically changing input sources at runtime |
| Check-Out / Check-In | Check-Out / Check-In | Galaxy multi-user development version control mechanism |
| Deploy / Undeploy | Deploy / Undeploy | Object distribution/recall from Galaxy to AppEngine |

### C. Reference Links

- AVEVA InTouch HMI official site: https://www.aveva.com/en/products/intouch-hmi/
- AVEVA System Platform official site: https://www.aveva.com/en/products/system-platform/
- AVEVA official documentation: https://docs.aveva.com/
- InTouch Concepts Guide (PDF): https://download.astor.com.pl/dokumentacja/Wonderware/.../ITConcepts.pdf
- InTouch Scripting and Logic Guide (PDF): https://cdn.logic-control.com/media/ITScriptsAndLogic.pdf
- InTouch Data Management Guide (PDF): https://cdn.logic-control.com/media/ITDataManagement.pdf
- System Platform Architecture Flier: https://www.aveva.com/.../Flier_SampleArchitectureSystemPlatform.pdf
- 2024 InTouch Unlimited release: https://www.aveva.com/en/about/news/press-releases/2024/aveva-unveils-new-intouch-unlimited...
---

## 3. Functional Overview

### 3.1 Main Function Modules

| Module | Function description |
|------|---------|
| **InTouch HMI** | Flagship HMI visualization — operator graphics, alarms, scripting |
| **InTouch Studio** | Integrated development environment (formerly Wonderware Development Studio) |
| **WindowMaker** | HMI designer — creates graphical interfaces |
| **WindowViewer** | Runtime HMI client |
| **Alarm & Event Subsystem (AES)** | Alarm and event management — configuration, display, acknowledgment, suppression, historical logging |
| **Tagname Dictionary** | Centralized Tag management (Memory Tag + I/O Tag) |
| **QuickScript** | Scripting language — 7 script types |
| **OPC UA/DA Support** | Built-in OPC server and client |
| **Historian integration** | Deep integration with AVEVA Historian (high-speed time-series data storage and retrieval) |
| **System Platform integration** | Integration with AVEVA System Platform (formerly ArchestrA) — Galaxy object repository, redundancy, distributed deployment |
| **AVEVA MES** | Manufacturing execution system — OEE, quality tracking |
| **Workflow Management** | Workflow management (formerly Wonderware Skelta) — standardized automation processes |
| **Security** | Login dialog (PostLogonDialog), user permission management |
| **Distributed Name Manager** | Distributed name management — creates alarm group lists |

### 3.2 Key Workflows / Usage Scenarios

1. **Monitoring and alarming**: operators view real-time process parameters, respond to alarms immediately
2. **Operator control**: send commands to the PLC via buttons/switches
3. **Historical trends**: view Tag historical data, analyze process trends
4. **Security authentication**: multi-level user login (operator/administrator)
5. **Cross-screen navigation**: main window → child window (e.g., device details)
6. **HMI-PLC handshake**: HMI sends trigger signal → PLC executes timed action → HMI displays status feedback

### 3.3 InTouch HMI vs AVEVA Edge Comparison

| Feature | InTouch HMI | AVEVA Edge |
|------|------------|------------|
| Target scale | Large complex factories | Small/mid-scale, remote sites |
| Extensibility | Enterprise-level, multi-site | Modularized, lightweight |
| Development tool | InTouch Studio | Edge Studio |
| Integration capability | Deep integration with System Platform | Basic integration |
| Deployment method | Centralized enterprise environment | Remote/decentralized installation |
| Cost | Higher | Lower |
---

## 4. Current Status and Ecosystem

### 4.1 Current Version (2025/2026)

- **InTouch HMI 2023 R2**: current main stable version
  - New features: brand-new UI for the development environment, **No Tag Limit** (no limit on Tag count)
- **InTouch HMI 2025**: released as a direct response to competitors such as Ignition
  - Similar to the All-Inclusive System Platform license model
- **InTouch HMI 2026 (BETA)**: has entered the Beta stage
  - Supports Windows Server 2025 LTSC Standard and Datacenter
  - System Platform does not support Server Core versions
- **2026 release key roadmap**:
  - **Ramp up migration support for InTouch for System Platform → OMI** (accelerate migration from InTouch for System Platform to Operations Management Interface)
  - **AVEVA Edge**: lightweight alternative
  - **AVEVA Connect**: industrial cloud platform
  - **PI System** integration (after the 2021 acquisition of OSIsoft)

### 4.2 User Base

- "InTouch is the world's most popular HMI software" (official statement)
- "Thousands of factories" use it (industry blog description)
- A large number of legacy systems are still running (projects from 20 years ago still run today, with excellent backward compatibility)
- A globally extensive integrator ecosystem and distributor network

### 4.3 Ecosystem

**Integration with the AVEVA product matrix**:

| Product | Relationship |
|------|------|
| **AVEVA System Platform** | Enterprise-level object repository (Galaxy), distributed deployment, redundancy, Web clients |
| **AVEVA Historian** | High-speed time-series database; InTouch's alarm/event/Tag history written directly into it |
| **AVEVA PI System** | Integrated after the 2021 acquisition of OSIsoft; enterprise-level data history and analytics |
| **AVEVA MES** | Manufacturing execution system, obtaining production data from InTouch |
| **AVEVA EDA (Electric)** | Power system design and asset management |
| **AVEVA InControl** | Process control system (PLC level) |
| **AVEVA Operations Management Interface (OMI)** | 2026 roadmap — next-generation operations management interface, replacing InTouch for System Platform |
| **AVEVA Edge** | Lightweight HMI/SCADA, for small/mid-size sites |
| **AVEVA Connect** | Industrial cloud platform, connecting local and cloud |

**Integration with third-party systems**:
- KepServer EX, MatrikonOPC, TOP Server — OPC Server bridging
- Siemens S7, Rockwell/Allen-Bradley, Schneider Modicon — PLC drivers
- SQL Server, Oracle — database connections
- Ignition — competing product, but some users coexist

### 4.4 Latest Development Trends

1. **AVEVA privatization (January 2023)**
   - Schneider Electric completed the full acquisition of AVEVA
   - AVEVA transitioned from a listed company to private ownership
   - Strategic integration: industrial automation + engineering design + data management

2. **Cloud strategy**
   - **AVEVA Connect** industrial cloud platform
   - **AVEVA Flex** subscription license model
   - InTouch local deployment + cloud monitoring hybrid model
   - **Operations Management Interface (OMI)** as the next-generation operations management interface

3. **Migration from InTouch for System Platform to OMI**
   - InTouch for System Platform (ArchestrA integrated version) is gradually being replaced by OMI
   - The 2026 release explicitly accelerates migration support
   - Traditional InTouch HMI continues to support local Windows deployment

4. **Pressure from competitors such as Ignition**
   - InTouch 2025 released as a direct response
   - Maintains the All-Inclusive System Platform license model
   - Emphasizes deep integration with the full AVEVA product line as differentiation

5. **No Tag Limit (2023 release)**
   - Historically InTouch charged by Tag count, limiting adoption by large sites
   - The 2023 release removed the Tag count limit, lowering the deployment threshold for large projects
   - Combined with AVEVA Flex subscription, the pricing model shifts toward usage-based
---

## 5. Market Positioning

### 5.1 Main Application Industries

- **Oil and gas**: refineries, pipeline monitoring, offshore platform HMI
- **Chemicals**: process monitoring, recipe management, batch control for the process industry
- **Water treatment**: wastewater treatment plants, waterworks SCADA/HMI systems
- **Power**: power plants, substation monitoring, grid dispatch assistance
- **Manufacturing**: automotive assembly lines, electronics manufacturing, discrete manufacturing
- **Pharmaceutical**: GMP-compliant process monitoring, electronic batch records
- **Food and beverage**: production line monitoring, recipe management

### 5.2 Competitive Comparison with WinCC, iFIX, FactoryTalk

| Product | Developer | Advantages | Disadvantages |
|------|--------|------|------|
| **InTouch (AVEVA)** | AVEVA/Schneider | Flexible graphic design, powerful alarm system, Historian integration, System Platform enterprise-level | Non-transparent pricing, subscription transition underway, Windows-dependent |
| **WinCC** | Siemens | TIA Portal integration, deep Siemens PLC binding, complete industrial ecosystem | Closed ecosystem, weak cross-vendor compatibility |
| **iFIX** | GE/Tridium | Lower price, good OPC support, flexible deployment | Older designer, enterprise-level features weaker than InTouch |
| **FactoryTalk** | Rockwell/Allen-Bradley | Deep AB PLC integration, strong manufacturing, native CIP/Safety | Closed ecosystem, mainly in the North American market |
| **Ignition** | Inductive Automation | Cross-platform, open-source architecture, modern Web interface, transparent pricing | Enterprise-level depth inferior to InTouch, higher integration cost for legacy systems |

**InTouch's differentiation advantages**:
1. 40 years of history accumulated in graphical HMI design experience
2. The industry's strongest alarm management system (Alarm & Event Subsystem)
3. Tagname Dictionary centralized data model (in contrast to Signal-based models)
4. Deep integration with the full AVEVA product line (System Platform, Historian, MES, PI)
5. A huge legacy system installed base and a mature migration path

### 5.3 Main Criticisms and Limitations

1. **Windows dependency** — the runtime must run on Windows; no Linux/macOS version
2. **Non-real-time operating system** — does not guarantee determinism, not suitable for hard real-time control
3. **Non-transparent pricing** — prices are not public; quotations must go through distributors
4. **Subscription transition** — shifting from perpetual licenses to the AVEVA Flex subscription model, increasing long-term ownership cost
5. **Aging technology stack** — ActiveX dependencies, .NET indirect integration, less flexible than the modern Web technology stack
6. **Modern competitors such as Ignition** — competitive pressure from cross-platform, Web-native, transparently priced competitors
---

## 6. Product Features

### 6.1 Signature Features and Design Philosophy

**1. Display Designer (window designer) — the benchmark for graphical HMI design**
- Drag-and-drop interface design, Symbol Library (Symbol Factory) provides rich industrial controls
- Animation Links mechanism: two-way binding between graphic objects and Tags (color, size, visibility, position)
- Multi-window management: supports pop-up windows, conditional display, inter-window navigation
- WYSIWYG: preview runtime effects immediately at design time

**2. Tagname Dictionary — centralized data management**
- All variables (Tags) centrally managed, supporting both Memory Tag and I/O Tag types
- I/O Tags define communication paths via Access Name, decoupling variable definition from communication configuration
- Dot Fields mechanism: Tags can carry extended attributes (HiLimit, HiStatus, LoLimit, etc.), supporting runtime dynamic modification
- $System system Tags: built-in system variables, no external configuration required
- The 2023 release removed the Tag count limit, supporting large-scale deployment

**3. Alarm Management — the industry's strongest alarm system**
- 1-999 priority classification, 4 Ranges with independently configurable colors and acknowledgment strategies
- Multiple alarm types: Hi/Low/HiHi/LoLo/Digital/Time-out
- Suppression/acknowledgment mechanisms: Acknowledge, Suppress, Unsuppress
- Alarm display controls: advanced viewer, group lists, distributed display
- Alarm history logging integrated with Historian
- Alarm Annunciation: pop-up windows, blinking, sound alerts

**4. QuickScript — embedded scripting language**
- 7 script types covering application-level, window-level, key-level, condition-level, data-change-level, function-level, and ActiveX event-level
- BASIC/JavaScript hybrid syntax, easy to learn
- Event-driven execution model, prioritizing UI responsiveness

**5. Runtime/Design-time separation mode**
- Clear separation of WindowMaker (designer) + WindowViewer (runtime)
- At runtime, deployable on any Windows machine (including Web/Mobile/RDS clients)
- Design-time modifications do not interrupt runtime

### 6.2 Successful Application Cases

1. **Petrochemical refinery** — full-process monitoring, alarm management covering tens of thousands of Tags
2. **Water treatment plant** — SCADA-level distributed monitoring, centralized display of multiple remote sites
3. **Power plant** — real-time power parameter monitoring, historical trend analysis
4. **Pharmaceutical plant** — GMP-compliant process monitoring, electronic batch records integrated with Historian
5. **Automotive manufacturing** — production line HMI, deep integration with PLC and MES systems
---

## 7. Reference Value to OpenDIADS

### 7.1 HMI Runtime Architecture Reference

**InTouch's Design-time / Runtime separation mode** and its implications for the OpenDIADS Studio IDE + Runtime architecture:

| InTouch concept | OpenDIADS can borrow |
|-------------|-------------------|
| **WindowMaker** (designer) | OpenDIADS Studio IDE's graphical HMI designer |
| **WindowViewer** (runtime) | OpenDIADS Runtime's HMI rendering engine |
| **Display** (window) | OpenDIADS's HMI screen/view |
| **Animation Links** | OpenDIADS's two-way binding of Signal → UI controls |
| **Symbol Factory** | OpenDIADS's HMI control library/component library |
| **Runtime client** | OpenDIADS's multi-client architecture (local/Web/Mobile) |

**Key design patterns**:
- **Runtime and Designer separation**: OpenDIADS Studio (design) and Runtime (execution) should be clearly separated
- **Event-driven scripting engine**: InTouch's script priority mechanism (UI responsiveness first) is worth referencing
- **Unlimited Read-Write clients**: OpenDIADS should support multiple HMI clients accessing simultaneously
- **No dependency on a real-time OS**: InTouch's experience running on Windows shows that HMI does not require hard real-time, but OpenDIADS's Supervisor layer requires determinism

### 7.2 Alarm Management System Design Patterns

InTouch's alarm system is **one of the industry's strongest alarm management solutions**, with important reference value for OpenDIADS's alarm module:

**Design pattern list**:

1. **Priority classification** (Priority 1-999, 4 Ranges)
   - OpenDIADS can reference: define 3-5 alarm priority levels (CRITICAL/HIGH/MEDIUM/LOW/INFO)
   - Each level can configure color, acknowledgment strategy, notification channel

2. **Acknowledgment mechanism** (Acknowledge)
   - OpenDIADS needs: alarm acknowledgment flow (select-acknowledge/acknowledge-all/acknowledge-by-priority)
   - Acknowledgment state persistence (restore after power failure)

3. **Suppression mechanism** (Suppress)
   - OpenDIADS needs: temporary alarm masking (maintenance mode, startup phase)
   - Inhibit Tag mode: control alarm suppression via another Tag

4. **Alarm history** (Historical Logging)
   - OpenDIADS needs: alarm event log (timestamp, type, value, acknowledgment state)
   - Integration with historical database (similar to Historian)

5. **Alarm display controls**
   - Advanced viewer (sorting, filtering, querying, freezing)
   - Group lists, distributed display
   - Annunciation (pop-up, blinking, sound)

6. **Alarm configuration attributes**
   - Hi/Low/HiHi/LoLo limit values
   - Delayed acknowledgment, delayed activation
   - Acknowledge/unacknowledge strategies

### 7.3 Tag-based Data Model vs Signal-based Model Comparison

This is the core architecture decision that OpenDIADS designers need to **think deeply** about:

| Dimension | InTouch Tag model | OpenDIADS Signal model | Difference analysis |
|------|-----------------|-------------------|---------|
| **Core concept** | Tag (mark) — named variable | Signal (signal) — named data channel | Tag leans toward HMI variables, Signal leans toward communication channels |
| **Data flow direction** | Bidirectional (Read-Write) | Single-write multi-read (Signal) / multi-write multi-read (StreamChannel) | Signal expresses directionality more explicitly |
| **Storage location** | Central Tag Dictionary | Distributed across nodes | Tag is centralized, Signal is distributed |
| **Communication mechanism** | Access Name (communication path abstraction) | amw_transport (transport layer abstraction) | Both are communication abstraction layers |
| **Attribute system** | Dot Fields (Tag.HiLimit etc.) | Signal attributes + QoS | Dot Fields are simple and flexible, QoS is more structured |
| **Real-time performance** | Non-real-time (Windows scheduling) | RT threads (deterministic) | OpenDIADS is stricter |
| **Event-driven** | Condition/Data Change Script | Signal event perception + StreamChannel | Both support event-driven |
| **Alarm integration** | Alarm attributes configured in Tag | Alarm as a consumer of Signal | OpenDIADS is more flexible |

**Key insights**:
- InTouch's **Tag Dictionary centralized management model** is very practical in enterprise-level deployments, but has a single point of bottleneck
- OpenDIADS's **Signal-based model** is more distributed, more suitable for multi-process/multi-node deployments
- The **Dot Fields mechanism** is worth borrowing: add configurable metadata attributes to OpenDIADS Signal (similar to HiLimit/LoLimit)
- The **Access Name mechanism** is worth borrowing: decouple communication paths from variable definitions, supporting hot-switching of communication backends

### 7.4 OPC as a Communication Bridge — Architectural Implications

InTouch uses OPC as a **standardized communication bridge**, achieving interoperability with any PLC/SCADA.

**Implications for OpenDIADS**:
- OpenDIADS HAL should provide a **standardized interface layer** similar to OPC, allowing third-party systems to access via standard protocols
- The **amw_transport** layer should support multiple transport backends (inproc/zenoh/UDS/OPC UA), similar to InTouch's multi-driver strategy
- The **communication path abstraction** (Access Name) pattern is worth borrowing: separate communication configuration from variable definition

### 7.5 Runtime/Design-time Separation Mode

InTouch's **WindowMaker (designer) + WindowViewer (runtime)** separation mode is a classic in the HMI/SCADA field.

**Implications for OpenDIADS**:
- OpenDIADS Studio IDE should provide a complete HMI designer (similar to WindowMaker)
- OpenDIADS Runtime should provide an independent HMI rendering engine (similar to WindowViewer)
- Design-time modifications should not interrupt runtime (hot deployment capability)
- The runtime supports multiple clients (local/Web/Mobile)

### 7.6 Summary: The Core Reference Value of InTouch for OpenDIADS

1. **Alarm management system** is InTouch's most mature functional module; OpenDIADS should draw from its experience in priority classification, acknowledgment mechanisms, suppression mechanisms, and historical logging design
2. **Tag Dictionary centralized management** is suitable for enterprise-level deployment, but OpenDIADS's distributed Signal model is more flexible; a balance should be found between the two
3. **Design-time / Runtime separation** is the best practice in the HMI/SCADA field; OpenDIADS should follow it
4. **OPC communication bridge pattern** has important reference value for OpenDIADS's standardized interface design
5. **QuickScript's 7 script types** provide a mature reference pattern for OpenDIADS's script/event system