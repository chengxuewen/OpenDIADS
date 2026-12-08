# KingView (WellinTech)

## 1. Product Profile

### 1.1 Basic Information

- **Product full name**: KingView / KingView Cloud Edition 8.0
- **Developer**: WellinTech, Inc. (Beijing WellinTech Development Co., Ltd.)
- **Headquarters**: Beijing, China
- **Founded**: 1995
- **Company nature**: Private enterprise
- **Founder/key figure**: Lin Wei (founder/chairman, to be confirmed)
- **Staff size**: approx. 500-1000 (to be confirmed)
- **KingView first release**: 1995 (China's first independently branded configuration software)
- **Current versions**: KingView 7.5 SP6 (traditional edition), KingView 8.0 (Cloud Edition KingView, based on WellinOS)
- **Official website**: https://www.kingview.com / https://www.wellintech.com
- **Slogan**: "Configuration makes industrial software simpler" / "Customer first, craftsmanship as king"

### 1.2 Product Positioning and Core Value Proposition

KingView is the **pioneer and leader** of China's industrial automation configuration software industry. Its core value propositions include:

- **China's first independently branded industrial configuration software**: since its release in 1995, it broke the monopoly of foreign SCADA software in the Chinese market
- **Widest device driver support**: claims 6000+ device and protocol drivers, covering devices from nearly a thousand manufacturers — this is KingView's most core competitiveness
- **Chinese-style pricing strategy**: prices far below international competitors (Wonderware, WinCC, iFIX), greatly lowering the SCADA procurement threshold for Chinese small and medium-sized enterprises
- **Full-stack product family**: from HMI/SCADA (KingView) to high-end SCADA platform (KingSCADA), industrial database (KingHistorian), Web visualization (KingPortal), industrial Internet platform (KingFusion) — forming a complete product matrix
- **IT Application Innovation (domesticization) adaptation**: KingView 8.0 Cloud Edition fully supports domestic CPUs (Phytium, Kunpeng, etc.) and domestic operating systems (Kylin, UnionTech UOS), responding to China's strategy for independent and controllable industrial software
- **Cloud era transformation**: transitioning from traditional Windows configuration software to the WellinOS cloud OS ecosystem, introducing concepts such as Functional Unit (FU), cloud store, and online updates

### 1.3 Target User Groups

| User group | Typical needs | KingView advantages |
|> This document, together with ignition.md and fuxa.md, forms the SCADA/configuration software reference system of the OpenDIADS project, providing an industry comparison for the Studio IDE's HMI designer, device driver architecture, and ecosystem building.

---------|---------|-----------|
| Small and medium-sized factories | Low-cost HMI/SCADA systems | Prices far below imported products, low entry threshold |
| Water treatment/water utility industry | Multi-site remote monitoring, reports | Deep industry focus, many successful cases |
| Power/energy monitoring | IEC protocol communication, real-time data acquisition | Rich power protocol driver library (CDT, DNP3, IEC101/103/104) |
| Municipal engineering | Domesticization requirements, IT Application Innovation environment adaptation | KingView 8.0 natively supports domestic operating systems and CPUs |
| System integrators | Multi-brand PLC communication, fast delivery | 6000+ drivers covering almost all PLC brands at home and abroad |
| Building automation | HVAC monitoring, energy management | Rich graphics library and controls |
| Chemical/process industry | Process monitoring, alarm management | KingSCADA + KingHistorian combination |
| OEM equipment manufacturers | Embedded HMI | KingView embedded edition (to be confirmed) |

### 1.4 Commercial Licensing Model

KingView adopts a **per-version + per-point + per-function-module** licensing model (compared with Ignition's unlimited licensing model, it is closer to the traditional SCADA model):

#### Development Environment

| Version | Applicable scenarios | Price range (estimated) |
|------|---------|----------------|
| KingView Development Edition (single machine) | Single-machine SCADA project development | ¥5,000 - ¥15,000 |
| KingView Development Edition (network) | C/S architecture project development | ¥10,000 - ¥30,000 |
| KingSCADA Development Edition | Large distributed SCADA | ¥20,000 - ¥50,000 |

#### Runtime Licensing

| Component | Licensing method | Price range (estimated) |
|------|---------|----------------|
| KingView Runtime Edition (single machine) | Per I/O point count | ¥3,000 - ¥10,000 |
| KingView Runtime Edition (C/S client) | Per client count | ¥2,000 - ¥5,000/client |
| KingSCADA Runtime | Per tag count + server count | ¥10,000 - ¥80,000 |
| KingHistorian | Per tag count | ¥10,000 - ¥100,000+ |
| Web publishing license | Per client connection count | ¥5,000 - ¥20,000 |
| Redundancy license | Additional fee | 50%-80% of development edition price |

> **Note**: The above price information is estimated; actual prices require a quote from WellinTech. KingView's prices are typically only 20%-40% of imported SCADA with equivalent functions (such as Wonderware/WinCC).

#### Key Licensing Characteristics

- **Version upgrade**: usually requires re-purchase or a license upgrade fee
- **Free drivers**: 6000+ drivers freely downloadable from the official website
- **Hardware dongle**: most licenses require a USB hardware dongle
- **Software license**: the new KingView 8.0 Cloud Edition KingView supports a cloud licensing model

---

## 2. Technical Characteristics

### 2.1 Core Architecture

#### 2.1.1 Traditional KingView Architecture (KingView 7.5 SP6 and earlier)

```
┌──────────────────────────────────────────────────────────────┐
│         KingView Development System (TouchExplorer)          │
│  ┌────────────────────────────────────────────────────────┐  │
│  │ Project Browser / Screen Development / Script Editor   │  │
│  │ - Graphics library (sprites, controls)                 │  │
│  │ - Variable definition (I/O, memory variables)          │  │
│  │ - Screen design (drag-and-drop editor)                 │  │
│  │ - Script authoring (C-like script language)            │  │
│  │ - Driver configuration (device wizard)                 │  │
│  └────────────────────────────────────────────────────────┘  │
├──────────────────────────────────────────────────────────────┤
│             KingView Runtime System (TouchView)              │
│  ┌────────────────────────────────────────────────────────┐  │
│  │ Real-time database engine                              │  │
│  │  ┌─────────┬─────────┬─────────┬─────────┬──────────┐  │  │
│  │  │Variable │Alarm    │History  │Event    │Script    │  │  │
│  │  ├─────────┴─────────┴─────────┴─────────┴──────────┤  │  │
│  │  │ Screen rendering engine (GDI+)                   │  │  │
│  │  │ Communication management layer                   │  │  │
│  │  └──────────────────────────────────────────────────┘  │  │
│  └────────────────────────────────────────────────────────┘  │
├──────────────────────────────────────────────────────────────┤
│                  Device driver layer (DLL)                   │
│  ┌────────────────────────────────────────────────────────┐  │
│  │  ┌───────┬─────────┬───────────┬──────┬─────────────┐  │  │
│  │  │Modbus │Siemens  │Mitsubishi │Omron │Allen-Bradley│  │  │
│  │  │       │S7       │           │      │             │  │  │
│  │  ├───────┴─────────┴───────────┴──────┴─────────────┤  │  │
│  │  │         ... 6000+ driver DLLs ...                │  │  │
│  │  └──────────────────────────────────────────────────┘  │  │
│  └────────────────────────────────────────────────────────┘  │
└──────────────────────────────────────────────────────────────┘
```

- **Development system (TouchExplorer)**: Windows desktop application, based on MFC/C++ (presumed), providing project browser, screen designer, script editor
- **Runtime system (TouchView)**: Windows desktop runtime, responsible for data acquisition, alarm processing, screen rendering
- **Driver architecture**: each device protocol is compiled into an independent Windows DLL, communicating with the real-time database through a unified IO interface

#### 2.1.2 Cloud Edition KingView Architecture (KingView 8.0, based on WellinOS)

```
┌──────────────────────────────────────────────────────────────┐
│                 WellinOS Industrial Cloud OS                 │
│  ┌────────────────────────────────────────────────────────┐  │
│  │    KingView Cloud Edition - Engineering Environment    │  │
│  │  ┌─────────────────────────┬────────────────────────┐  │  │
│  │  │KingStudio               │Functional Unit Editor  │  │  │
│  │  │(UI editor)              │(FU development tool)   │  │  │
│  │  ├─────────────────────────┴────────────────────────┤  │  │
│  │  │            Cloud Store (Marketplace)             │  │  │
│  │  └──────────────────────────────────────────────────┘  │  │
│  └────────────────────────────────────────────────────────┘  │
│  ┌────────────────────────────────────────────────────────┐  │
│  │      KingView Cloud Edition - Runtime Environment      │  │
│  │  ┌──────────────────────────────────────────────────┐  │  │
│  │  │           Functional Unit (FU) Runtime           │  │  │
│  │  │  ┌───────┬───────┬─────────┬───────┬──────────┐  │  │  │
│  │  │  │AcqFU  │AlarmFU│SpriteFU │CtrlFU │DataProcFU│  │  │  │
│  │  │  ├───────┴───────┴─────────┴───────┴──────────┤  │  │  │
│  │  │  │   Model library (data model + FU model)    │  │  │  │
│  │  │  └────────────────────────────────────────────┘  │  │  │
│  │  └──────────────────────────────────────────────────┘  │  │
│  ├────────────────────────────────────────────────────────┤  │
│  │           Cluster multi-replica architecture           │  │
│  │  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  │  │
│  │  │   Primary    │  │  Secondary   │  │  Secondary   │  │  │
│  │  │   replica    │  │   replica    │  │   replica    │  │  │
│  │  └──────────────┘  └──────────────┘  └──────────────┘  │  │
│  └────────────────────────────────────────────────────────┘  │
│  ┌────────────────────────────────────────────────────────┐  │
│  │           IT Application Innovation OS Layer           │  │
│  │      Kylin / UnionTech UOS / RockyLinux / CentOS       │  │
│  └────────────────────────────────────────────────────────┘  │
└──────────────────────────────────────────────────────────────┘
```

Core architecture innovations of the Cloud Edition KingView:

- **Functional Unit (FU)**: the smallest deployable unit of the Cloud Edition KingView. Each FU is an independent software module (acquisition driver, alarm algorithm, sprite, control, data processing logic, etc.), which can be developed, deployed, and updated independently
- **Model library**: replaces traditional project files. Configuration is stored in the WellinOS model library in the form of data models and FU models; modifying configuration requires no restart
- **Online configuration**: traditional KingView's project file changes require reloading (causing monitoring interruption), while the Cloud Edition KingView's configuration changes require no FU restart
- **Cluster multi-replica**: unlike traditional dual-machine redundancy, each node runs a KingView instance, and data areas synchronize automatically between primary and secondary replicas, with user-transparent failover
- **Open automation**: built-in soft PLC/virtual PLC, following the IEC 61131-3 standard (IL, ST, SFC, LD, FBD five languages)
- **IT Application Innovation adaptation**: supports domestic CPUs such as Phytium and Kunpeng, domestic operating systems such as Kylin V10 SP1/SP2/SP3 and UnionTech UOS V2.0

### 2.2 HMI Rendering Mechanism

#### Traditional Edition (7.5 SP6)

- **Rendering engine**: Windows GDI+/Direct2D (presumed), based on MFC/Win32 window system
- **Screen design method**: drag-and-drop editor (Windows native UI), supporting bitmap, sprite, and basic graphic elements (line, sector, ellipse, rounded rectangle, polyline, polygon)
- **Animation system**: property animation (color change, position movement, size change, visibility toggle)
- **Graphics library**: 60+ kinds of 3D device graphic elements for the water supply industry (each with 15+ viewing angles), 33 categories of 2D graphic elements (10+ per category), 3,000+ graphic elements in total
- **Control library**: curve control, web control, 3D bar chart control, PID control, multimedia animation control, video monitoring control, ActiveX control, barcode/QR code control
- **Rendering optimization**: 7.5 SP6 introduced a new rendering technology, eliminating screen jaggies and edge artifacts, achieving screen "de-roughening"
- **Resolution conversion**: supports screen resolution self-adaptation

#### Cloud Edition (8.0)

- Based on KingStudio (interface functional unit editor)
- Supports 2D editor, drag-and-drop 2D device graphic elements
- Sprite runtime FU is responsible for final effect rendering
- Custom report editor, UI components, chart components

### 2.3 Data Acquisition and Drivers

KingView's biggest technical advantage lies in the **breadth of its driver library**:

#### Driver Library Scale

| Category | Supported protocols/devices | Typical driver examples |
|------|----------------|-------------|
| **PLC** | 3,000+ | Siemens S7-200/300/400/1200/1500, Mitsubishi FX/Q/L, Omron CJ/CP/CS, Allen-Bradley SLC500/CompactLogix/ControlLogix, Delta DVP/AS300, Xinje XG, Codesys, Beckhoff TwinCAT, Panasonic FP |
| **RTU/remote terminal** | 500+ | Various RTU devices |
| **Intelligent instruments** | 1,000+ | Mettler Toledo IND231, various flow meters/transmitters |
| **Power protocols** | 200+ | CDT, DNP3.0, IEC 101/103/104, DL/T645-1997/2007, Nanzi IEC103 |
| **Building automation** | 100+ | BACnet (to be confirmed), Modbus RTU/TCP |
| **Special devices** | 500+ | Zebra printer (ZPL command), Zebra scanner, Supcon smart card reader, Atlas OpenProtocol, RFID reader, weather driver |
| **IT protocols** | 50+ | OPC DA/UA, MQTT, HTTP/WebService (SOAP/REST), SNMP |
| **Total** | **6,000+** | — |

#### Driver Architecture

- Each driver is an independent Windows DLL file
- Drivers communicate with the KingView real-time database through a unified I/O interface
- Driver development tool: device manufacturers can use WellinOS to develop acquisition driver runtime FUs
- Supported link types: serial (COM), TCP, UDP, USB, PCI, etc.
- Supported communication modes: polling (Polling), event-triggered, passthrough
- Continuous driver updates: the official driver download area continuously releases new drivers (for example, in May-June 2025 there were as many as 60+ driver updates)

#### External Data Interfaces

KingView not only acquires data but also provides data externally:

| Interface protocol | Purpose |
|---------|------|
| **OPC DA/UA Server** | Provides data to third-party SCADA/MES, supports LAN and cross-public-network transmission, UA supports digital certificate encryption |
| **MQTT** | Connects to the company's product lines (KS, KH, KF, KV, IOServer) and third-party systems |
| **WebService (SOAP/REST)** | Provides data to MES/ERP/third-party cloud platforms, supports HTTP/HTTPS |
| **C++/C# API** | For secondary development |
| **HTTP Server** | Built-in HTTP Server, supports RESTful interfaces |
| **Database** | Directly writes to relational databases such as SQL Server, Oracle, MySQL |

### 2.4 Scripts and Expressions

KingView uses a **C-like script language** (not standard C, customized for KingView):

- **Event triggers**: variable change events, screen open/close events, timer events, key events
- **Script types**:
  - Screen scripts (associated with screens)
  - Application scripts (global)
  - Conditional scripts (condition-triggered)
  - Data change scripts (triggered when variable values change)
- **Built-in functions**: mathematical operations, string processing, file operations, database read/write, report operations, device communication, etc.
- **Expression engine**: supports arithmetic operations, logical operations, string operations, conditional expressions
- **Limitations**: not a general-purpose programming language (such as Python/JavaScript), has a learning curve

In the Cloud Edition KingView:
- The alarm algorithm FU can use machine learning algorithms (combining historical and real-time data)
- Soft PLC programming follows the IEC 61131-3 standard (ST/LD/FBD/SFC/IL)

### 2.5 Security Model

The security model of traditional KingView (7.5 SP6) is relatively basic:
- **User management**: local username/password
- **Access control**: user-level function permissions (screen access, variable read/write, parameter modification)
- **Electronic signature**: supports electronic signature confirmation for critical operations
- **Secondary authorization**: some operations require secondary authorization
- **Web publishing security**: OPC UA supports encrypted transmission with digital certificates

Cloud Edition KingView (8.0) security enhancements:
- **Cluster security**: the multi-replica architecture naturally provides high availability and security isolation
- **IT Application Innovation security**: based on domestic operating systems and CPUs, meeting independent and controllable security requirements
- **Cloud licensing**: license management and identity authentication via the WellinOS cloud

### 2.6 Scalability

| Dimension | Traditional Edition (7.5 SP6) | Cloud Edition (8.0) |
|------|-----------------|------------|
| Single machine | Supported | Supported |
| C/S architecture | Supported (client/server mode) | Supported |
| B/S architecture | Web publishing (limited) | Native B/S |
| Dual-machine redundancy | Supported | — |
| Cluster | Not supported | Multi-node horizontal scaling, unlimited scaling |
| Cloud deployment | Limited | Native WellinOS cloud ecosystem |
| Mobile | Limited | Supported via Cloud Edition |

---

## 3. Feature Overview

### 3.1 Visualization

- **Drag-and-drop screen editing**: visual graphics editor, drag graphic elements onto the screen
- **Graphics library system**: built-in rich industry graphics libraries (water treatment 3D graphic elements, general industrial equipment, pipes and valves, electrical symbols)
- **Sprite**: a composite graphic element that can define animation states and interactions
- **Control library**: curve control, report control, alarm control, multimedia control, Web control, video monitoring control
- **Animation effects**: color change, blinking, movement, scaling, rotation, visibility toggle
- **Multi-language switching**: supports runtime language switching
- **Template function**: screen templates are reusable

### 3.2 Alarm Management

- **Alarm definition**: limit alarms based on variable thresholds (high/low/high-high/low-low/deviation/rate of change)
- **Alarm levels**: multi-level alarm priority
- **Alarm records**: real-time alarm window + historical alarm query
- **Alarm acknowledgment**: supports acknowledgment comments
- **Alarm notification**: sound alarms, pop-up display
- **Alarm grouping**: organized by area/device
- **Alarm algorithm FU** (Cloud Edition): supports industry-specific alarm algorithms (such as production safety alarms and equipment failure prediction), and can combine sensor detection and thresholds, historical data, and machine learning
- **Alarm output**: alarm information can be written to databases and sent as MQTT messages


Alarm extension features:
- **Alarm suppression**: temporarily mask specific alarms during device start/stop or maintenance
- **Alarm linkage**: automatically execute scripts when alarms trigger (such as sending SMS, switching screens, starting recording)
- **Alarm statistics**: count alarm occurrences and durations by time period, area, and device
- **Alarm graded delay**: configurable alarm trigger delay to avoid false alarms caused by instantaneous fluctuations
- **Alarm deadband**: configure the deadband value for alarm recovery, preventing alarms from repeatedly triggering/clearing near the threshold

Alarm enhancements in KingView 8.0 Cloud Edition:
- Alarm algorithms run and update independently in the form of FUs
- Support industry-specific alarm logic (production safety, equipment failure prediction)
- Alarm algorithms can combine sensor data with historical data for machine learning inference
- Alarm FUs can be downloaded and traded on the cloud store

### 3.3 Trends and Historical Data

- **Real-time curve**: displays real-time trends of variables
- **Historical curve**: queries historical data and displays it as curves
- **Data storage**: built-in historical database / external KingHistorian / relational databases
- **Report system**:
  - Built-in report editor (no scripting needed, wizard-style creation)
  - Supports shift reports, daily reports, weekly reports, monthly reports, quarterly reports, annual reports, and free reports
  - Data sources: KingView historical database / KingHistorian / relational databases
  - Output formats: print, Excel, PDF


Advanced trend features:
- **Multiple curve overlay**: display up to 16 curves simultaneously on the same trend chart
- **Time range scaling**: support mouse drag scaling of the time range, from seconds to years
- **Data export**: trend data can be exported as CSV or Excel files
- **Curve comparison**: support displaying real-time curves and historical curves simultaneously for comparative analysis
- **Cross-day query**: support continuous trend display of historical data spanning multiple days

### 3.4 Recipe Management (Recipe)

- Recipe definition: a set of variable values
- Recipe operations: download, upload, save
- Compatible with the 6.x series recipe format


### 3.5 Database Integration

KingView supports interaction with multiple databases:
- **Relational databases**: SQL Server, Oracle, MySQL, Access
- **KingHistorian**: WellinTech's self-developed industrial real-time/historical database (high-performance time-series storage)
- **Data records**: write variable values to databases at intervals (historical data records)
- **SQL queries**: support executing SQL statements in scripts to read and write databases
- **Data reports**: display data in databases with the built-in report control

### 3.5 Web Publishing

- B/S architecture: remote monitoring via Internet/Intranet browsers
- Client functions: real-time screens, trends, alarms, reports in the browser
- Mobile access: view via mobile browsers
- Security: OPC UA encrypted transmission

### 3.6 Internationalization

- Multi-language support: Chinese-English switching
- Font and character set configuration
- KingView has deployments in international markets (Southeast Asia, Africa, South America, etc.)


Internationalization support details:
- **Multi-language switching**: supports real-time Chinese-English interface switching without restart
- **Multi-language engineering**: supports pre-defining multi-language labels in projects, with dynamic switching at runtime
- **Font support**: supports installing custom fonts (TrueType), adapting to character sets of different languages
- **Unicode encoding**: fully supports Unicode, compatible with multi-language characters
- **Overseas deployment**: has actual deployment cases in Southeast Asia, Africa, the Middle East, South America, etc.

### 3.7 Redundancy

- Traditional edition: dual-machine redundancy (primary/secondary switching)
- Cloud edition: cluster multi-replica architecture (automatic failover, user-transparent)

---

### 3.8 Third-Party System Integration

KingView achieves integration with upper-level information systems through various external interfaces:
- **OPC Server**: acts as an OPC DA/UA Server to provide real-time data to MES, ERP, LIMS, and other systems
- **MQTT publishing**: publishes key data to an MQTT Broker for consumption by IIoT platforms
- **WebService API**: provides SOAP and RESTful interfaces for Web systems to call
- **Database writing**: writes production data to SQL Server/Oracle/MySQL databases at intervals for MES queries
- **C++/C# SDK**: provides secondary development interfaces for customized integration
- **KingHtmlBridge**: interacts with Web frontends via JS interfaces

### 3.9 Mobile Access

- **Mobile App**: KingView provides mobile Apps (Android/iOS) to view real-time data and alarms
- **Mobile browser**: Web-published screens can be accessed directly in mobile/tablet browsers
- **Push notifications**: alarm information can be pushed to O&M personnel's phones via App
- **Mobile operations**: support limited remote operations on mobile (start/stop, parameter setting)

## 4. Current Status and Ecosystem

### 4.1 Current Versions

| Product | Latest version | Status |
|------|---------|------|
| KingView | 7.5 SP6 (March 2024) | Mainstream version, continuously updated |
| Cloud Edition KingView | KingView 8.0 (December 2024) | New-generation platform |
| KingSCADA | To be confirmed | High-end SCADA platform |
| KingHistorian | To be confirmed | Industrial real-time/historical database |
| KingPortal | To be confirmed | Web visualization |
| KingFusion | To be confirmed | Industrial Internet platform |
| KingIOServer | To be confirmed | Universal data acquisition server |

### 4.2 Product Family Tree

WellinTech has formed a complete product matrix from data acquisition to monitoring to integrated management-control:

```
┌──────────────────┐
│KingFusion        │ ← Industrial Internet platform (top layer)
│control fusion    │
├──────────────────┤
│KingPortal        │ ← Web visualization and reports
│Web portal        │
├──────────────────┤
│KingSCADA         │ ← High-end SCADA platform (large systems)
├──────────────────┤
│KingView          │ ← KingView HMI/SCADA (core)
│KingView          │
├──────────────────┤
│KingHistorian     │ ← Industrial real-time/historical database
│industrial db     │
├──────────────────┤
│KingIOServer      │ ← Universal data acquisition (bottom layer)
│data acq. srv     │
└──────────────────┘
```

### 4.3 Installation Volume and Market Data

According to public information:

- **Project count**: over 350,000+ projects (as of the end of 2023)
- **User count**: over 60,000+ users
- **Annual technical support hotline**: over 20,000+ calls
- **Market share**: No. 1 market share in the domestic configuration software market
- **Driver downloads**: the driver library is continuously maintained and updated (60+ driver updates in May-June 2025 alone)

### 4.4 Supported Platforms

| Platform | Traditional Edition (7.5 SP6) | Cloud Edition (8.0) |
|------|-----------------|------------|
| Windows XP/7/10 | ✓ | — |
| Windows Server 2008/2012/2016 | ✓ | — |
| Kylin V10 SP1/SP2/SP3 | ✗ | ✓ |
| UnionTech UOS V2.0 | ✗ | ✓ |
| RockyLinux 8.9 | ✗ | ✓ |
| CentOS 7.8/7.9/8.2 | ✗ | ✓ |
| Phytium CPU (S2500/D2000) | ✗ | ✓ |
| Kunpeng CPU | ✗ | ✓ (to be confirmed) |

### 4.5 Competitor Comparison

| Dimension | KingView | MCGS (Kunlun Tongtai) | ForceControl (Liko) | Wonderware (AVEVA) | WinCC (Siemens) |
|------|:---:|:---:|:---:|:---:|:---:|
| China market share | 1st | 2nd | 3rd | 4th-5th | 4th-5th |
| Driver count | 6,000+ | ~2,000 | ~2,000 | ~500 | ~500 |
| Price level | Low | Low | Medium-low | High | High |
- In China's domestic configuration software market, KingView and MCGS have long been a duopoly. KingView excels in "completeness" (many drivers, broad industries), while MCGS excels in "ease" (quick to learn, lower price).
- Compared with international brands, KingView's weaknesses are: low degree of internationalization, aging architecture (traditional edition is Windows only), weak Web/cloud capabilities (not filled until 8.0).
- After 2010, with the rise of domestic PLC brands (Inovance, Xinje, Delta), KingView became the preferred HMI partner for these domestic PLCs through comprehensive driver support, further consolidating its market position.
| Software maturity | High (20+ years) | Medium-high | Medium-high | Very high (30+ years) | Very high (30+ years) |
| IT Application Innovation adaptation | ✓ (8.0) | To be confirmed | To be confirmed | ✗ | ✗ |
| Degree of internationalization | Low | Low | Low | High | High |
| Cloud-native capability | ✓ (8.0) | To be confirmed | To be confirmed | Limited | Limited |
| Web HMI | ✓ (Web publishing) | ✓ | ✓ | ✓ | ✓ |
| Soft PLC | ✓ (8.0) | To be confirmed | To be confirmed | ✗ | ✗ |
| Community/ecosystem | Medium | Small | Small | Large (global) | Large (global) |

---

## 5. Market Positioning

### 5.1 Target Industries

| Industry | KingView market position | Typical applications |
|------|:---:|---------|
| Water treatment/sewage treatment | Leading | Water plant SCADA, pipe network monitoring, pump station control |
| Power | Strong | Substation monitoring, power plant auxiliary systems, distribution automation |
| Chemical | Medium | Process monitoring, safety interlocking |
| Building automation | Strong | HVAC monitoring, energy management, smart lighting |
| Municipal engineering | Leading | Urban water supply, gas, heating pipe networks |
| Environmental protection | Strong | Flue gas monitoring, water quality monitoring, solid waste treatment |
| General machinery | Medium | Equipment supporting HMI |
| Metallurgy | Medium | Blast furnace monitoring, steel rolling line monitoring |

### 5.2 Market Position

- **Chinese market**: the No. 1 domestic brand, No. 1 market share (by installation volume). Especially strong in the water treatment and municipal fields; according to public claims, its share in these segments exceeds 60%.
- **Global market**: mainly in China and neighboring developing countries (Southeast Asia, Africa). It began attempting internationalization in the 2020s, gaining some international market recognition through cost-effectiveness.
- **Brand awareness**: extremely high awareness among domestic automation engineers. KingView is almost the first stop for Chinese automation engineers learning HMI/SCADA.
- **Competitors**: MCGS (Kunlun Tongtai) closely follows in China, and the competition between the two in the Chinese market has continued for many years. ForceControl (Liko Technology) has a certain share in the process industry.

**Market share dynamics** (estimated, to be confirmed):
- China's small and medium-sized SCADA market (< 500 points): KingView ~35%, MCGS ~25%, Liko ~10%, other domestic ~10%, imported brands ~20%
- China's large SCADA market (> 5000 points): imported brands (WinCC/Wonderware) still hold an advantage, KingSCADA is in a catch-up phase
- Government/military domesticization replacement market: KingView 8.0 has a first-mover advantage thanks to IT Application Innovation adaptation
### 5.3 Price Tiers

- **Entry level** (KingView Development Edition 64 points): about ¥5,000
- **Mid-range** (512 points + Web publishing): about ¥20,000 - ¥40,000
- **High-end** (KingSCADA 10000 points + KingHistorian + redundancy): about ¥80,000 - ¥200,000
- **Low total cost of ownership**: about 20%-40% of foreign products with equivalent functions

### 5.4 Core Competitiveness

1. **6000+ driver library**: one of the widest device driver supports in the world; any common domestic PLC/instrument/device can find a driver. This is KingView's biggest moat — competitors would need 20 years to accumulate to this scale.
2. **Extremely strong cost-effectiveness**: for a SCADA system with equivalent functions, KingView's total license cost is only 20%-40% of foreign brands. For budget-constrained Chinese SMEs, this is a decisive factor.
3. **Deep industry accumulation**: 20+ years of project accumulation in water treatment, power, and municipal fields, accumulating a large number of industry templates, typical projects, and best practices.
4. **Native Chinese support**: fully Chinese interface, documentation, and technical support, with no translation delay or quality issues.
5. **Localized service**: a nationwide technical support and training network, providing on-site service.
6. **IT Application Innovation/domesticization**: KingView 8.0 meets domesticization replacement needs and has policy advantages in government and critical infrastructure projects.

**Competitive posture with imported brands**:
- In the low-to-mid-end market (< 2000 points), KingView has an overwhelming advantage
- In the high-end market (> 10000 points), KingView is catching up with imported brands through KingSCADA
- In the IT Application Innovation/domesticization market, KingView 8.0 has almost no competitors (MCGS and Liko's IT Application Innovation adaptation progress lags)
- In the international market, KingView is limited by brand awareness and insufficient English support

---

## 6. Product Features

### 6.1 Driver Library — The Great Wall

KingView's most core differentiated advantage is its **6000+ device driver library**. This is not only a quantitative advantage but also represents 20+ years of industry accumulation:

- **Breadth**: covers almost all industrial field device categories such as PLC, RTU, intelligent instruments, frequency converters, power protocols, building protocols, RFID, printers, scanners, weighing instruments, and weather stations
- **Domestic coverage**: comprehensively covers common domestic PLC brands in the Chinese market (Xinje, Delta, Inovance, Hollysys, etc.), which foreign SCADA products find hard to match
- **Continuous maintenance**: the driver library is continuously updated (dozens of updates monthly in the official driver area), with 60+ drivers released or updated in May-June 2025 alone
- **Self-developed + open**: core drivers are self-developed, while a driver development tool is provided for device manufacturers to develop their own

**Driver technology architecture depth**:
- Each driver is compiled into an independent Windows DLL, communicating with the real-time database through a unified IO interface
- Drivers are classified by link type: serial (COM), TCP, UDP, USB, PCI, DLL direct connection, etc.
- A single driver can simultaneously support multiple link types (for example, the ModbusMaster driver supports both COM and TCP)
- Driver versions are managed independently, not restricted by the KingView main program version

**Comparison with foreign SCADA drivers**:
- Wonderware: about 500 drivers, need to be extended via DA Server or third-party OPC Server
- WinCC: about 500 drivers, but devices within the Siemens ecosystem are plug-and-play
- KingView's 6000+ drivers do not rely on an OPC middleware layer, with higher direct communication efficiency, but are limited to the Windows platform
### 6.2 From Configuration Software to Industrial Cloud OS

WellinTech's transformation path reflects the strategic thinking of a traditional Chinese industrial software enterprise:

- **First generation (1995-2010)**: Windows configuration software (TouchExplorer + TouchView)
- **Second generation (2010-2023)**: product matrix expansion (KingSCADA, KingHistorian, KingPortal, KingFusion)
- **Third generation (2024+)**: WellinOS industrial cloud OS + Cloud Edition KingView

The core idea of WellinOS is "socialized division of labor" — turning 40 million Chinese automation engineers into "parts producers":
- Use WellinOS to develop FU (Functional Units) → upload to the cloud store → earn revenue
- Other users search the cloud store for needed drivers, sprites, controls, and alarm algorithms → use with one click

The goal of this model is to build an industrial software ecosystem similar to the Apple App Store.

### 6.3 Online Configuration — Update Without Downtime

One of the core technical breakthroughs of the Cloud Edition KingView is online configuration:

Traditional KingView: project file modification → runtime system reload → monitoring interruption → production impact

Cloud Edition KingView: configuration data modification (model library) → related FUs automatically sense the change → no restart → imperceptible update


### 6.5 Industry Templates and Fast Delivery

KingView has accumulated a large number of project templates in key industries:
- Water treatment industry: water source well monitoring, water treatment plant SCADA, sewage treatment plant SCADA, pipe network scheduling
- Power industry: substation integrated automation, generator monitoring, distribution SCADA
- Municipal industry: gas SCADA, heating SCADA, urban utility tunnel monitoring
- Building industry: building energy consumption monitoring, smart lighting control, air-conditioning group control

These templates significantly reduce the project delivery cycle for system integrators. For a typical medium-sized water plant SCADA project, using KingView templates can shorten the development cycle from 3 months to 3 weeks.


Template reuse mechanisms:
- Screen templates: save a screen as a template, import and modify it in a new project
- Variable group templates: pre-define variable structures commonly used in industries (such as the start/stop, running, and fault variable group for water pumps)
- Script templates: encapsulate common control logic as standard script libraries
- Alarm templates: pre-configured typical industry alarm rules
- Report templates: industry-standard report formats (daily, monthly, annual reports)

These templates allow experienced integrators to complete the engineering development of a standard water plant SCADA project within 1 week.

### 6.4 IT Application Innovation/Domestication Pioneer

KingView 8.0 Cloud Edition fully supports the IT Application Innovation environment:
- **CPU**: domestic processors such as Phytium, Kunpeng, Zhaoxin
- **Operating system**: domestic Linux distributions such as Kylin, UnionTech UOS
- **Significance**: responds to the strategic need for independent and controllable Chinese industrial core software, with unique advantages in government, military, and critical infrastructure projects


Technical significance of IT Application Innovation adaptation:
- The low-level reconstruction from Windows to Linux is the biggest technical challenge in KingView's history
- WellinOS, as a middleware layer, shields underlying OS differences, enabling FUs to run on different OSes
- IT Application Innovation adaptation is not only a political need but also opens up a brand-new incremental market for KingView (national defense and military, critical infrastructure)
- The stability of domestic Linux distributions (Kylin, UnionTech UOS) still needs time to be verified

### 6.5 Open Automation — Built-in Virtual PLC

The Cloud Edition KingView has a built-in soft PLC/virtual PLC that follows the IEC 61131-3 standard:
- Supports five programming languages: ST, LD, FBD, SFC, IL
- The virtual PLC breaks free from the hardware/software binding of traditional PLCs
- Can realize deployment of control programs from the cloud to field controllers
- Virtual PLC programs exist in the form of WellinOS FUs, which can run and be traded independently

---

### 6.6 Price Disruption Strategy

KingView's success in the Chinese market is largely attributed to its aggressive pricing strategy:
- For a SCADA system with the same functions, KingView's total cost (software license + engineering services) is about 1/5 to 1/3 of imported brands
- The free driver download strategy eliminates users' concern about "buying drivers"
- The free trial policy lowers customers' decision threshold
- Although this pricing strategy compresses profit margins, it achieves total growth through large-scale market coverage

This "low price for market" strategy has achieved great success in China's industrial automation market, directly leading to a significant decline in the share of imported brands such as Wonderware and iFIX in China's small and medium-sized project market.

## 7. Reference Value for OpenDIADS

### 7.1 Driver Architecture Design

The architecture of KingView's 6000+ drivers is the most direct reference for OpenDIADS HAL device driver design:

| KingView driver design | OpenDIADS HAL reference points |
|-------------|-----------------|
| Each driver is an independent DLL, communicating through a unified IO interface | OpenDIADS HAL Driver as an independent plugin (dynamically loaded), implementing a unified Driver trait |
| Drivers are continuously and independently updated | OpenDIADS driver plugins have independent version management and hot updates |
| Device manufacturers can develop their own drivers | OpenDIADS provides a Driver SDK, opening up third-party driver development |
| Drivers are classified by protocol type (serial/TCP/UDP/USB) | OpenDIADS driver interface abstracts the link layer (Serial, TCP, UDP, CAN, etc.) |

**OpenDIADS HAL driver interface design suggestions**:

```
// Reference KingView's driver layering idea
trait HalDriver {
    fn connect(&mut self, config: DriverConfig) -> Result<(), Error>;
    fn disconnect(&mut self) -> Result<(), Error>;
    fn read_signal(&self, signal_id: SignalId) -> Result<SignalValue, Error>;
    fn write_signal(&mut self, signal_id: SignalId, value: SignalValue) -> Result<(), Error>;
    fn subscribe(&self, signal_id: SignalId, callback: Box<dyn Fn(SignalValue)>) -> Result<(), Error>;
}

// Link layer abstraction (reference KingView's multiple link types)
enum LinkType {
    Serial { port: String, baud: u32, data_bits: u8, parity: Parity, stop_bits: u8 },
    Tcp { host: String, port: u16 },
    Udp { host: String, port: u16 },
    Can { interface: String },
    Pci,
    Usb { vendor_id: u16, product_id: u16 },
}
```

### 7.2 Online Configuration — OpenDIADS Runtime Hot Updates

The online configuration of the Cloud Edition KingView (configuration changes require no restart) is a key reference for OpenDIADS Runtime:

- **Traditional model**: configuration change → restart Runtime → service interruption → production impact
- **Target model**: configuration change → Config Barrier → applied at RT cycle boundary → no interruption

This fully matches OpenDIADS's existing D17 decision (Config Barrier + LockLevel). The Cloud Edition KingView achieves a similar capability through FU model + data model separation, and OpenDIADS can learn from it at the HAL configuration management level.

### 7.3 Middleware Abstraction for Multi-Protocol Data Acquisition

KingView needs to communicate with multiple protocols such as Modbus, S7, OPC UA, MQTT, and power protocols simultaneously. Its "unified IO interface + independent driver DLL" architecture pattern is consistent with the design philosophy of the OpenDIADS HAL amw (OpenDIADS Middleware) abstraction layer:

- KingView's unified IO interface ↔ OpenDIADS's amw Transport trait
- KingView's device driver DLL ↔ OpenDIADS's amw Implementation (amw_inproc, amw_zenoh, etc.)
- KingView's external data interfaces (OPC UA Server, MQTT, WebService) ↔ OpenDIADS's OPC UA Server + MQTT Bridge planning

### 7.4 Visualization Engine Design Comparison

| KingView HMI features | OpenDIADS Studio reference |
|---------------|-------------------|
| Drag-and-drop editor + graphics library system | The basic interaction pattern of the OpenDIADS Studio HMI designer |
| Sprite animation system | The animation state machine design of OpenDIADS HMI composite components |
| Property binding + animation | OpenDIADS HMI data binding and animation system |
| 3D device graphic elements | OpenDIADS Studio can consider WebGL/Three.js 3D graphic elements |
| Control library (curve, report, alarm, video) | The standard component library design of OpenDIADS Studio |
| Resolution and DPI adaptation | OpenDIADS frontend adaptive layout strategy |

### 7.5 B/S vs C/S Architecture Choice

KingView's evolution path from C/S (traditional edition) to B/S (cloud edition) provides a clear reference for OpenDIADS Studio:

- **Traditional C/S** (TouchExplorer + TouchView): mature and stable, but depends on Windows and requires client installation
- **Cloud B/S** (KingStudio browser-based + FU runtime): zero installation, cross-platform, but functions may not be as complete as the desktop edition

**OpenDIADS's recommended strategy**:
- **Phase 1**: desktop-first (Electron packaging), ensuring core functions (PLC programming, HMI design, simulation debugging)
- **Phase 2**: Web-ify key modules (HMI designer, monitoring screen runtime)
- **Phase 3**: full-stack Web-ification (including a Web IDE for PLC programming)

### 7.6 From Configuration to Open Automation

The path of KingView 8.0 introducing soft PLC/virtual PLC is highly consistent with OpenDIADS's Runtime positioning:

| KingView 8.0 capability | OpenDIADS corresponding capability |
|----------------|----------------|
| Virtual PLC (IEC 61131-3) | OpenDIADS Runtime (control program execution engine) |
| FU deployment from cloud to field | OpenDIADS Runtime remote deployment and management |
| FU independent operation and update | OpenDIADS module hot loading |
| Cloud store trading FUs | OpenDIADS Marketplace (plugins/templates/drivers) |

### 7.7 Ecosystem Strategy — "Making 40 Million Automation Engineers into Developers"

The "socialized division of labor" concept of the KingView cloud store provides inspiration for OpenDIADS's ecosystem building:

- KingView attracts device manufacturers to develop their own drivers → OpenDIADS attracts hardware manufacturers to adapt HAL drivers
- KingView cloud store allows trading FUs → OpenDIADS Marketplace allows trading plugins, templates, and HMI components
- KingView lowers the development threshold (KingStudio) → OpenDIADS Studio lowers the industrial software development threshold

### 7.8 IT Application Innovation/Domestication Path

If OpenDIADS considers the Chinese market in the future, KingView's experience in IT Application Innovation adaptation has reference value:
- OS adaptation: Linux (Kylin, UnionTech UOS)
- CPU adaptation: ARM64 (Phytium, Kunpeng), x86_64
- Audit support: domestic encryption algorithms (SM2/SM3/SM4)

### 7.9 Pitfalls to Beware Of

1. **Windows dependency**: traditional KingView is deeply bound to Windows (MFC/GDI+/DLL architecture), making Web transformation difficult. OpenDIADS should be designed cross-platform from day one.
2. **Maintenance burden of closed-source drivers**: 6000+ drivers maintained by a single company; as devices are updated and replaced, maintenance costs are extremely high. OpenDIADS should prioritize support for standard protocols (OPC UA, Modbus, MQTT) and encourage community driver contributions.
3. **Limitations of the C-like script language**: a non-standard scripting language causes learning costs and portability issues. OpenDIADS should choose a general-purpose language (Python/Lua/JavaScript) or support multiple languages.
4. **The gap between the cloud edition and old versions**: KingView 7.5 SP6 and 8.0 have completely different architectures, and the migration cost for old users is high. OpenDIADS should consider backward compatibility strategy early in architecture design.

---

> KingView's 30-year development journey provides OpenDIADS with a complete reference coordinate system: starting from configuration software, then product matrix expansion, then cloud-native transformation.
> OpenDIADS does not need to repeat KingView's Windows era, but should jump directly to a new-generation architecture that is cloud-native, cross-platform, multi-language, and IT Application Innovation compatible.
> This is exactly the embodiment of the late-mover advantage — standing on the shoulders of 30 years of industry accumulation, redefining the industrial SCADA platform with a modern technology stack.
> This requires courage, but does not require exploring from scratch — because KingView has already spent thirty years verifying which functions are truly needed on industrial sites.


## Appendix

### A. Version History

| Version | Release date | Key changes |
|------|---------|---------|
| KingView 1.0 | 1995 | China's first independently branded configuration software, Windows 3.1/95 platform |
| KingView 5.x | ~2000 | Introduced network edition (C/S architecture) |
| KingView 6.x | ~2005 | Functions greatly enhanced, introduced ActiveX support |
| KingView 7.x | ~2015 | Modernized UI, enhanced Web publishing, OPC UA support |
| KingView 7.5 SP3 | ~2021 | WebService, MQTT, report wizard |
| KingView 7.5 SP6 | 2024-03 | 3D graphic elements, new rendering technology, 34 function optimizations, improved OPC UA |
| KingView 8.0 (Cloud Edition) | 2024-12 | Based on WellinOS, FU architecture, cloud store, online configuration, IT Application Innovation adaptation, cluster |

### B. Product Family

| Product | Description |
|------|------|
| KingView | Core HMI/SCADA product |
| KingSCADA | High-end SCADA platform (large-scale distributed systems) |
| KingHistorian | Industrial real-time/historical database |
| KingPortal | Web visualization and report portal |
| KingFusion | Industrial Internet management-control fusion platform |
| KingIOServer | Universal data acquisition server |
| KingHtmlBridge | Web frontend interaction control |
| WellinOS | WellinTech industrial cloud OS (underlying platform) |
| KingStudio | Cloud Edition KingView interface functional unit editor |
| WellinTech Cloud Store | FU trading market |

### C. Terminology Table

| Term | Description |
|------|------|
| Configuration software | Configuration Software, HMI/SCADA configuration development platform |
| Functional Unit (FU) | The smallest deployable software unit in WellinOS |
| Sprite | A composite graphic element that can define animation states and interactions |
| Graphic element | Graphic element (basic graphic element: line, ellipse, rectangle, polygon, etc.) |
| TouchExplorer | KingView development system (project browser) |
| TouchView | KingView runtime system (runtime) |
| Real-time database | The core data engine of the KingView runtime system |
| I/O variable | A variable associated with external devices |
| Memory variable | A variable used only inside KingView |
| IT Application Innovation | Information Technology Application Innovation (China's domesticization replacement strategy) |
| Dual-machine redundancy | Two computers running simultaneously, primary/secondary switching |
| C/S architecture | Client/Server client/server architecture |
| B/S architecture | Browser/Server browser/server architecture |
| OPC DA/UA | Industrial communication standard (Data Access / Unified Architecture) |
| MQTT | IoT messaging protocol |

### D. Reference Links

- WellinTech official website: https://www.kingview.com
- WellinTech international site: https://www.wellintech.com
- Driver download center: https://www.kingview.com/download.php?type=2
- WellinTech knowledge base: https://www.kingsupport.cn
- KingView 7.5 SP6 introduction: https://www.kingview.com/pro_info.php?num=1000002
- Cloud Edition KingView 8.0: https://www.kingview.com/pro_info.php?num=1000582

### E. Document Version Information

- Document version: 1.0
- Generation date: 2026-07-13
- Author: OpenDIADS Team
- Review status: Draft
- Information sources: WellinTech official website (kingview.com), product release announcements, driver download center, industry reviews, and technical blogs
- Information marked "to be confirmed" requires further verification