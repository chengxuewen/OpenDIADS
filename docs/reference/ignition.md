# Ignition SCADA (Inductive Automation)

## 1. Product Profile

### 1.1 Basic Information

- **Full product name**: Ignition SCADA / Ignition Platform (developed by Inductive Automation)
- **Vendor**: Inductive Automation, LLC
- **Headquarters**: Folsom, California, USA
- **Founded**: 2003
- **Founder**: Steve Hechtman (CEO, founder)
- **Key figures**: Carl Gould (CTO), Colby Clegg (CEO since 2018), Travis Cox (Co-Director of Sales Engineering)
- **Company type**: Private company (not listed, employee-owned)
- **Headcount**: About 300-400 (to be confirmed, still growing)
- **Ignition first release**: 2010 (Ignition 7.x was the first commercial release series)
- **Current version**: Ignition 8.3 (released 2024)
- **Official website**: https://inductiveautomation.com
- **User community**: https://forum.inductiveautomation.com

### 1.2 Product Positioning and Core Value Proposition

Ignition is positioned as a **next-generation Industrial Application Platform**, and its core value proposition fundamentally disrupts the traditional SCADA industry:

- **Unlimited Licensing Model**: Licensed per server, with no limit on clients, tags, or projects. A single server license automatically includes all clients — a fundamental opposition to the traditional per-point / per-client billing model.
- **Web-Native Architecture**: Ignition is essentially a web server platform; all engineering and runtime functionality is delivered through the browser. Designers and operators need no client software installed.
- **Cross-platform deployment**: The Gateway supports Linux, Windows and macOS, breaking the traditional SCADA dependence on Windows.
- **Modular platform**: The core platform is free to try, modules are purchased as needed, covering every scenario from edge to enterprise.
- **Open standards first**: Native support for OPC UA, MQTT (Sparkplug), SQL databases and REST APIs, embracing IT/OT convergence.

Ignition's commercial slogan is "The New SCADA", aimed at replacing the legacy SCADA products left over from the 1990s (such as Wonderware, iFIX, WinCC) with a modern internet architecture.

### 1.3 Target User Groups

| User group | Typical needs | Ignition advantages |
|---------|---------|-------------|
| Large enterprises / plants | Large-scale SCADA, centralized management of multiple sites, MES/ERP integration | Unlimited licensing + enterprise-grade architecture (Hub and Spoke, Scale-Out) |
| System integrators | Fast project delivery, reuse across projects, budget is the key constraint | No license cost pressure, templates and project reuse |
| Small and medium businesses | Low-cost entry-level SCADA system | Ignition Edge for small scenarios, Ignition Maker Edition free |
| OEM equipment manufacturers | Visualization/HMI embedded in the device | Ignition Edge embedded deployment |
| IIoT / digital transformation teams | MQTT data acquisition, edge computing, cloud integration | MQTT Engine + Distributor + Cloud Edition |
| Food and beverage / pharmaceutical / water treatment | FDA compliance, audit trail, batch reporting | Electronic signature, audit log, recipe management |
| Oil and gas / energy | Monitoring of large geographically distributed sites | Hub and Spoke architecture + redundancy |

### 1.4 Commercial Licensing Model

Ignition adopts a **per-server license, unlimited clients/tags/projects** model, which is its most notable market differentiator:

#### License Tiers

| Product tier | License model | Applicable scenario |
|---------|---------|---------|
| **Ignition Platform** | One-time purchase (perpetual license) | Core platform, the foundation of all modules |
| **Ignition Edge** | One-time purchase (perpetual license) | Edge devices (limited functionality: single project, single Tag Provider, no direct database connection) |
| **Ignition Cloud Edition** | Usage-based billing (recurring payment) | Cloud deployment scenarios |
| **Ignition Maker Edition** | Free | Personal / educational / prototype / non-commercial use |

#### Solution Suites

Ignition 8.3 packages its modules into five Solution Suites:

| Suite name | Included modules | Core function |
|---------|---------|---------|
| **Application Building Suite** | Perspective + Reporting | Mobile responsive HMI/SCADA + reporting |
| **Industrial Historian Suite** | Historian + SQL Historian | High-performance time-series data storage |
| **Enterprise Integration Suite** | MongoDB, Kafka, MQTT Transmission, MQTT Engine | Enterprise data integration and IIoT |
| **Alarm Management Suite** | Alarm Notification + Voice + SMS + Twilio | Advanced alarm notification |
| **DataOps Suite** | SQL Bridge + Web Development + Event Streams | Data orchestration and custom web |

#### Price Reference

- **Ignition Platform Base**: about $10,000 - $20,000 (one-time, to be confirmed, actual price requires a quote)
- **Solution Suites**: about $5,000 - $15,000 per suite (to be confirmed)
- **Individual Modules**: about $1,000 - $5,000 each (to be confirmed)
- **Ignition Edge**: about $1,500 - $3,000 (to be confirmed)
- **Support Plan** (including Upgrade Protection): 15%-20% of the license fee per year (to be confirmed)
- **Upgrade Protection**: with a Support Plan, newly added modules in the suites are automatically included for free

> **Key pricing strategy**: compared with traditional SCADA, large projects can save 50%-80% of license cost. For example: a traditional SCADA project with 5000 points + 10 clients may cost $50,000-$100,000 in license fees, while Ignition needs only $10,000-$30,000 (depending on module selection).

#### License Management

- Six-digit license key, activated online through the Gateway web interface
- Deactivation at any time and transfer of the license to another Gateway
- 30-day full-feature trial period (reset twice)
- Ignition Edge has a built-in 35-day local data cache

---

## 2. Technical Features

### 2.1 Core Architecture

Ignition uses a **three-tier architecture** with the Gateway as the central communication hub:

```
┌────────────────────────────────────────────────────────┐
│                        Client Tier                     │
│  ┌──────────────┬──────────────┬──────────────────┐    │
│  │ Vision       │ Perspective  │ Third-party (REST/WS)  │
│  │ (Java Swing) │ (HTML5/React)│                  │    │
│  │ Desktop      │ Web/mobile   │ Custom apps/API  │    │
│  │ client       │ browser      │                  │    │
│  └──────────────┴──────────────┴──────────────────┘    │
├────────────────────────────────────────────────────────┤
│                      Gateway Tier                      │
│  ┌──────────────────────────────────────────────────┐  │
│  │              Ignition Gateway (Java)             │  │
│  │  ┌─────────┬─────────┬──────────┬────────────┐   │  │
│  │  │Web Server│Tag Engine│Scripting│Alarm Engine│  │  │
│  │  ├─────────┼─────────┼──────────┼────────────┤   │  │
│  │  │History  │Report Engine│Security│Redundancy│  │  │
│  │  ├─────────┴─────────┴──────────┴────────────┤   │  │
│  │  │          Module Framework (OSGi)           │  │  │
│  │  └─────────────────────────────────────────────┘  │  │
├────────────────────────────────────────────────────────┤
│                       Data Tier                        │
│  ┌──────┬────────┬───────┬───────┬──────┬─────────┐    │
│  │ OPC UA│Modbus │MQTT   │SQL DB │Siemens│Allen-  │    │
│  │       │       │       │       │ S7    │Bradley  │    │
│  └──────┴────────┴───────┴───────┴──────┴─────────┘    │
└────────────────────────────────────────────────────────┘
```

#### 2.1.1 Gateway (core service)

The Gateway is the heart of Ignition — a Java-based server process responsible for:

- **Web server**: built-in Jetty/Tomcat (to be confirmed), providing HTTPS access and session management
- **Tag engine**: real-time data engine that manages all tags (supporting OPC UA, MQTT, Expression, Memory and other Tag Providers)
- **Script engine**: Jython (a Python 2.7 implementation on Java) used for server-side scripting
- **Alarm engine**: ISA 18.2-based alarm management, supporting Alarm Pipelines
- **History engine**: writes time-series data to SQL databases or the dedicated Ignition Historian engine
- **Report engine**: JasperReports-based report generation
- **Security model**: user authentication, roles/security levels, project-level access control
- **Redundancy**: supports Active-Standby redundancy

Gateway process characteristics:
- Runs on Java 11+ (in version 8.3)
- Memory footprint: typically 2-8 GB (depending on modules and tag count)
- Large heaps can be optimized with G1GC
- Supports Dual-NIC, allowing bridging of the enterprise network and the control network

#### 2.1.2 Designer (engineering environment)

The Designer is a **cross-platform desktop IDE** (based on Java/Swing or the Eclipse RCP framework), launched from the browser (Java Web Start or direct download):

- The project tree manages all resources (windows, templates, scripts, reports, transaction groups, etc.)
- Tag Browser browses and edits all tags
- Vision Designer: traditional desktop HMI screen designer
- Perspective Designer: Web/mobile HMI screen designer (runs in the browser since version 8.1)
- Transaction Group Designer: data acquisition and forwarding configuration
- Scripting Console: interactive Python script development
- A simplified Perspective Designer is also built into the Gateway web interface

#### 2.1.3 Vision Module (desktop HMI)

Vision is Ignition's **traditional desktop HMI module**, rendered with Java Swing:

- Launch method: click to launch from the Gateway web page (Java Web Start) or install the client locally
- Rendering engine: Java 2D (Swing), limited hardware acceleration
- Component library: buttons, labels, charts, tables, alarm components, trend charts and 100+ standard components
- Window management: supports popup windows, Docked Windows, multiple monitors
- Template system: reusable window templates can be created
- Data binding: direct binding to Gateway tags (Property Binding)
- Scripting: Python event scripts (ActionPerformed, PropertyChange, etc.)
- Limitations: not mobile responsive, depends on the Java runtime, less modern than Perspective

#### 2.1.4 Perspective Module (Web/mobile HMI)

Perspective is Ignition's **next-generation web-native HMI module** (introduced with Ignition 8.0 in 2019) and represents Ignition's future direction:

- **Technology stack**: front end based on React/TypeScript (inferred), back end communicating with the Gateway in real time over WebSocket
- **Design method**: screen design entirely in the browser (Perspective Designer is a web application), no desktop software installation required
- **Responsive layout**: supports Flexbox and CSS Grid layout, one design adapts to phone, tablet and desktop
- **Session management**: each browser tab / mobile connection is a session, and a session has its own lifecycle and properties
- **View and Container**:
  - A View is the basic design unit (one HMI screen)
  - A Container handles the layout of child components (Coordinate, Flex, Breakpoint, Column, etc.)
- **Component system**: buttons, text, charts, gauges, maps, alarm tables, QR code scanners and 200+ built-in components
- **Data binding**: two-way binding, transforms, expression binding
- **Scripting**: supports Python event scripts (server-side execution) and client-side scripts (JavaScript, limited)
- **Native mobile features**: camera scanning, GPS positioning, push notifications
- **Offline mode**: supports local cached operation when the network is down
- **Power Chart**: high-performance time-series chart component, supporting rendering of millions of data points

Perspective module compared with the Vision module:

| Feature | Vision | Perspective |
|------|--------|------------|
| Rendering technology | Java Swing | HTML5/React |
| Designer | Desktop application | Browser |
| Mobile | Not supported | Native support (responsive) |
| Number of components | 100+ | 200+ |
| Performance | Medium (single-threaded Swing) | High (WebWorker + Canvas) |
| Deployment | JRE installation required | Zero installation (browser is enough) |
| Offline support | Not supported | Supported |
| Future direction | Maintenance mode | Main development focus |

### 2.2 Data Acquisition and Communication

#### 2.2.1 Tag Provider Architecture

Ignition's tag system uses a **Provider pattern**, with each data source as a Tag Provider:

| Tag Provider | Description | Protocol |
|-------------|------|------|
| **OPC UA** | Built-in OPC UA Client, connects to any OPC UA Server | OPC UA TCP |
| **MQTT Engine** | Subscribes to MQTT Sparkplug messages, auto-generates tags | MQTT Sparkplug |
| **Modbus** | Modbus TCP/RTU device driver | Modbus |
| **Siemens** | Direct connection to Siemens S7 series PLCs | S7 Protocol |
| **Allen-Bradley** | Direct connection to Rockwell Logix series PLCs | EtherNet/IP, CSP |
| **SQL Bridge** | Reads and writes data from SQL databases | JDBC |
| **Memory** | In-memory tags (no external data source) | None |
| **Expression** | Tags computed from expressions over other tags | None |
| **Web API (WebDev)** | REST API data source | HTTP/HTTPS |
| **OPC DA** | Legacy OPC DA Server connection (Windows only) | DCOM |
| **BACnet** | Building automation protocol (third-party module or built-in, to be confirmed) | BACnet/IP |

#### 2.2.2 MQTT-first IIoT Architecture

Ignition is the first commercial SCADA platform to treat MQTT Sparkplug as a **first-class citizen**:

- **MQTT Engine**: subscribes to MQTT topics (Sparkplug format), automatically discovers devices, creates tags and establishes data flows — no manual configuration needed
- **MQTT Distributor**: publishes Ignition's internal tag data as MQTT Sparkplug messages
- **MQTT Transmission**: advanced MQTT publishing engine supporting custom payload formats
- MQTT modules developed in cooperation with Cirrus Link Solutions

The automatic tag creation flow of MQTT Engine:
```
MQTT Broker ──Sparkplug──> MQTT Engine ──auto-create Tag──> Tag Engine
   │                            │
   │  Device birth message      │  Auto discovery:
   │  (NBIRTH/DBIRTH)           │  - Group ID → Tag Folder
   │                            │  - Edge Node ID → UDT Instance
   │  Data message              │  - Metric → Tag
   │  (NDATA/DDATA)             │
```

#### 2.2.3 OPC UA Integration

Ignition has a complete built-in OPC UA protocol stack:

- **OPC UA Client**: connects to any OPC UA Server, supporting Data Access, Alarms & Conditions, Historical Access
- **OPC UA Server**: exposes Ignition tags as an OPC UA address space for third-party clients
- Supported security policies: None, Basic128Rsa15, Basic256, Basic256Sha256, Aes128Sha256RsaOaep, Aes256Sha256RsaPss
- Supported user authentication: anonymous, username/password, certificate

### 2.3 Scripting and Expression Engine

#### Python Scripting (Jython)

Ignition uses **Jython** (a Python 2.7 implementation on the Java platform) as its scripting language:

- **Gateway scripts**: executed at Gateway startup or on a schedule, for background tasks
- **Client scripts**: executed when client events fire (button clicks, tag changes, window opens, etc.)
- **Tag event scripts**: scripts triggered when a tag value changes
- **Alarm pipeline scripts**: custom logic within the alarm handling flow
- **Transaction Group scripts**: executed during data acquisition/forwarding

Python scripts can access:
- The `system` library: Ignition core APIs (tag reads/writes, database operations, alarm management, etc.)
- Java class libraries: Java APIs are directly callable through Jython
- Third-party JARs: custom Java libraries can be imported

#### Expression Language

Expression Tags use a simplified expression syntax for data computation:

```
// Expression Tag example
{tag1} + {tag2} * 1.5
if({temperature} > 100, "HIGH", "OK")
```

#### SQL Integration

Ignition provides first-class SQL database integration:
- **SQL Bridge**: bidirectional data synchronization (Tag ↔ SQL)
- **Transaction Groups**: periodically write tag data to SQL databases
- **Named Queries**: predefined SQL queries, parameterizable, callable from any module
- **Database connection pooling**: supports MySQL, PostgreSQL, SQL Server, Oracle, MariaDB, SQLite, etc.

### 2.4 Security Model

Ignition 8.3 introduced an upgraded security architecture:

#### Authentication

- **Local users**: user management built into the Gateway
- **Active Directory / LDAP**: enterprise directory service integration
- **Federated Identity**: SAML, OAuth 2.0, OpenID Connect (Okta, Azure AD, Google, etc.)
- **Two-factor authentication (2FA)**: supported through identity providers (IdP)

#### Authorization

- **Security Levels**: replacing the traditional role model, using hierarchical inheritance
  - Example: a user of `Operator/LineB` automatically inherits the permissions of the `Operator` level
- **Project-level access control**: different users/roles can access different projects
- **Component-level security**: individual UI components can have visibility/operability permissions
- **Tag-level security**: read/write permissions on tags
- **Source IP restriction**: access control based on network location

#### Communication Security

- **TLS/SSL**: Perspective clients use HTTPS + WSS (WebSocket Secure)
- **OPC UA security**: supports Sign & Encrypt
- **Guest mode**: unauthenticated users have restricted access only (Guest mode is enforced to prevent unauthorized writes)

### 2.5 Scalability Architecture

Ignition offers several enterprise-grade deployment architectures:

| Architecture pattern | Description | Typical scenario |
|---------|------|---------|
| **Basic** | Single Gateway | Small to medium plants |
| **Scale-Out** | Multi-Gateway cluster (horizontal scaling) | High-concurrency client access (thousands of clients) |
| **Hub and Spoke** | Central Gateway + remote edge Gateways | Geographically distributed multi-site (oil and gas fields, water networks) |
| **Enterprise** | Multi-level Gateways (plant level → regional level → enterprise level) | Large multinational enterprises |
| **Cloud-Based** | Gateway deployed in the cloud (AWS/Azure/GCP) | Pure cloud / hybrid cloud scenarios |

The Scale-Out architecture is implemented with the **front-end load-balancing Gateway + back-end Worker Gateway** pattern:
```
           ┌─────────────┐
           │  Load       │
           │  Balancer   │
           └──────┬──────┘
      ┌───────────┼───────────┐
┌─────┴─────┐┌────┴─────┐┌────┴─────┐
│ Front-end ││ Front-end││ Front-end│
│ Gateway 1 ││ Gateway 2││ Gateway 3│
└─────┬─────┘└────┬─────┘└────┬─────┘
      └───────────┼───────────┘
         ┌────────┴────────┐
    ┌────┴────┐      ┌────┴────┐
    │ Backend │      │ Backend │
    │ Gateway │      │ Gateway │
    │ (Data)  │      │ (Data)  │
    └─────────┘      └─────────┘
```

### 2.6 Web-Launch Technology

One of Ignition's most distinctive technologies is its **Web-Launch mechanism**:

- The user opens a browser and accesses the Gateway URL (for example `http://gateway:8088`)
- After login, the Vision client is automatically downloaded and launched from the Gateway via **Java Web Start** (JNLP)
- Perspective clients render directly in the browser (pure web application)
- No manual software installation on clients; the Gateway manages version updates
- After launch, clients communicate with the Gateway over a high-speed binary protocol (or WebSocket)

---

## 3. Feature Overview

### 3.1 Visualization

| Feature | Vision (desktop) | Perspective (web/mobile) |
|------|--------------|----------------------|
| Screen design | Desktop Designer (Swing) | Browser Designer |
| Component library | 100+ standard components | 200+ components |
| Charts | Easy Chart (basic charts) | Power Chart (high-performance time-series charts) |
| Gauges | Various gauge components | Modern gauge components |
| Tables | Table, Power Table | Table, Flex Repeater |
| Maps | Not supported | Built-in map component |
| 3D | Not supported | Third-party support or planned |
| Animation | Color/position/size animation supported | CSS animation supported |
| Multilingual | Translation supported | Built-in i18n |
| Templates | Window templates | View templates + UDT |

### 3.2 Alarm Management

Based on the ISA 18.2 standard:

- **Alarm definitions**: tag-based threshold alarms (high/low/high-high/low-low/deviation/rate of change)
- **Alarm Pipeline**: configurable processing flow (filter → split → notify → store)
- **Alarm notification**: Email, SMS, voice calls (through the Alarm Notification Suite), Teams/Slack (Webhook)
- **Alarm acknowledgement**: acknowledgement comments and electronic signature supported
- **Alarm archiving**: alarm history automatically stored in SQL databases
- **Shelving**: temporarily shelving alarms (time-based or permanent)
- **Alarm grouping**: organized by area, equipment, priority

### 3.3 Trending & Historian

| Component | Description |
|------|------|
| **SQL Historian** | Stores tag data in standard SQL databases (MySQL/PostgreSQL/SQL Server) |
| **Ignition Historian** | Dedicated high-performance time-series database engine (10-100 times faster than SQL Historian) |
| **Data compression** | Deadband compression + Swinging Door compression |
| **Data backfill** | Data cached during network loss, backfilled after recovery |
| **Power Chart** | High-performance client chart, supporting rendering of millions of points, zoom, pan |
| **Easy Chart** | Basic trend chart (used under Vision) |

### 3.4 Reporting

- Based on the JasperReports engine (open-source Java reporting tool)
- Supports PDF, Excel, HTML, CSV output
- Automatically generated and sent (email) on schedule
- Parameterized reports (generated after the user enters parameters)
- Supports subreports

### 3.5 Recipe Management

- Recipe definition: a set of tag values
- Recipe storage: SQL database
- Recipe operations: download (write to PLC), upload (read from PLC), compare
- Recipe security: can be confirmed with an electronic signature

### 3.6 User and Role Management

- Local users + Active Directory/LDAP + Federated Identity
- Security level system (hierarchical inheritance)
- User Source supports mixing multiple identity providers

### 3.7 Redundancy

- Active-Standby redundancy
- Heartbeat monitoring + automatic failover
- Historical data synchronization
- Requires two licenses (primary node + backup node)

### 3.8 Multilingual Support

- Vision: translation text managed through Translation Manager
- Perspective: built-in i18n framework, supporting dynamic language switching
- Translation file format: JSON key-value pairs

### 3.9 Other Modules

| Module | Function |
|------|------|
| **OEE (Overall Equipment Effectiveness)** | Overall equipment effectiveness calculation and dashboard |
| **SPC (Statistical Process Control)** | Statistical process control charts |
| **Enterprise Administration** | EAM controller for centralized management of multiple Gateways |
| **Web Development** | Develop custom web pages with Python (Flask-like) |
| **Event Streams** | Event-driven data pipelines |
| **Kafka** | Apache Kafka integration (consume and publish) |
| **MongoDB** | MongoDB database integration |
| **SMS Notification** | Send SMS through a GSM Modem |
| **Twilio Notification** | Send SMS/voice through the Twilio cloud service |
| **Voice Notification** | Telephone voice notification |

---

## 4. Current Status and Ecosystem

### 4.1 Current Versions

| Product | Version | Status |
|------|------|------|
| Ignition Platform | 8.3 | Mainstream version |
| Ignition Edge | 8.3 | Active development |
| Ignition Maker Edition | 8.x | Active (free edition) |
| Ignition Cloud Edition | 8.x | Available on AWS/Azure/GCP |

### 4.2 Version History

| Version | Release date | Key milestones |
|------|---------|-----------|
| Ignition 7.x | 2010 | First commercial release, introduced Web-Launch and unlimited licensing |
| Ignition 7.5 | 2012 | Introduced the Vision Module |
| Ignition 7.7 | 2014 | Introduced OPC UA |
| Ignition 7.8 | 2016 | Introduced the MQTT Module (in cooperation with Cirrus Link) |
| Ignition 7.9 | 2016 | Introduced the Perspective Module (Beta) |
| Ignition 8.0 | 2019 | **Official release of Perspective** — mobile responsive HTML5 SCADA |
| Ignition 8.1 | 2021 | Perspective Designer runs in the browser, architecture upgrade |
| Ignition 8.3 | 2024 | Solution Suites, security upgrade (SAML/OAuth/OpenID), Power Chart optimization |

### 4.3 Installed Base

- Deployed in 100+ countries worldwide (to be confirmed)
- System integrator certification network: 3,000+ certified integrators (Integrator Program)
- Downloads: more than 100,000 downloads (to be confirmed)
- Customer cases include: Amazon, Tesla, Coca-Cola, Shell, Heineken, etc. (public cases)

### 4.4 Community and Ecosystem

| Ecosystem component | Description |
|---------|------|
| **Ignition Forum** | Active technical community (forum.inductiveautomation.com), tens of thousands of registered users |
| **Inductive University (IU)** | Free online training platform, 200+ video courses, including certification exams |
| **Integrator Program** | Three-tier certification system (Registered → Certified → Premier), 3,000+ companies worldwide |
| **Ignition Exchange** | Community module and resource sharing platform |
| **Ignition Community Conference (ICC)** | Annual conference (Folsom, CA), attended by users and integrators worldwide |
| **Third-Party Modules** | Sepasoft (MES/OEE), Cirrus Link (MQTT), EAM, Kymera, etc. |
| **GitHub** | Open-source Python script libraries and tools |

### 4.5 Supported Platforms

| Platform | Gateway | Designer | Vision Client | Perspective Client |
|------|---------|----------|---------------|-------------------|
| Windows | ✓ | ✓ | ✓ | ✓ |
| Linux | ✓ | ✓ | ✓ | ✓ |
| macOS | ✓ | ✓ (limited) | ✓ | ✓ |
| Docker | ✓ | ✗ | ✗ | ✓ |
| iOS | ✗ | ✗ | ✗ | ✓ (browser) |
| Android | ✗ | ✗ | ✗ | ✓ (browser) |
| Raspberry Pi | ✓ (Arm Linux) | ✗ | ✗ | ✓ (browser) |

### 4.6 Competitor Comparison

| Dimension | Ignition | Wonderware (AVEVA) | iFIX (GE) | WinCC (Siemens) | VTScada (Trihedral) |
|------|---------|-------------------|-----------|----------------|---------------------|
| License model | Per server (unlimited) | Per tag count | Per tag count | Per tag count | Per tag count |
| Web native | Yes | Partial | Limited | Limited | Yes |
| Platform | Linux/Win/macOS | Windows | Windows | Windows | Windows |
| Scripting language | Python (Jython) | VBScript/.NET | VBA | VBScript/C# | Proprietary scripting |
| MQTT support | First-class citizen | Limited | Limited | Limited | Not supported |
| Mobile | Native responsive | Web client | Limited | Limited | Web client |
| Entry cost | Medium | High | High | High | Medium |
| Large project cost | Low | Very high | Very high | Very high | Medium |

---

## 5. Market Positioning

### 5.1 Target Industries

| Industry | Typical applications |
|------|---------|
| Food and beverage | Production line monitoring, batch management, FDA compliance |
| Pharmaceutical | 21 CFR Part 11 compliance, audit trail, batch reporting |
| Water / wastewater treatment | Multi-site remote monitoring (Hub and Spoke) |
| Oil and gas | Wellhead monitoring, pipeline SCADA, geographically distributed sites |
| Energy / power | Substation monitoring, renewable energy management |
| Automotive manufacturing | MES integration, production line visualization |
| Packaging | Production line OEE, SPC |
| Building automation | Energy management, HVAC control |
| IIoT / digital transformation | MQTT data acquisition, edge-to-cloud data pipelines |

### 5.2 Market Position

- North American market: one of the fastest-growing SCADA platforms
- Recognized by Gartner, ARC Advisory Group, Frost & Sullivan
- Clear price and architecture advantages over traditional SCADA vendors (AVEVA/GE/Siemens)
- Industry leader in the MQTT/IIoT space

### 5.3 Price Tiers

- **Entry level (Ignition Edge)**: $1,500 - $3,000
- **Mid range (Platform + 1-2 Suites)**: $15,000 - $40,000
- **Enterprise (all modules + redundancy)**: $50,000 - $100,000+
- Compared with equivalent traditional SCADA configurations, 50%-80% can be saved

### 5.4 Geographic Distribution

- **Main market**: North America (USA, Canada)
- **Growth markets**: Europe, Australia, South America
- **Asian market**: relatively new, expanded through partners

### 5.5 Core Competitiveness

1. **Unlimited licensing**: eliminates the cost anxiety of traditional SCADA
2. **Web native**: cross-platform, zero-install clients
3. **IT/OT convergence**: MQTT, SQL, REST, Kafka as first-class citizens
4. **Python scripting**: lowers the engineering learning cost
5. **Modularity**: from edge to enterprise, purchased as needed

---

## 6. Product Highlights

### 6.1 The Unlimited Licensing Model — a Disruptive Business Model

Ignition's unlimited licensing model is the single most central differentiator of the whole product. Traditional SCADA products charge by "point count × client count", which leads to:
- Expanding the system requires continuously increasing license fees
- Project managers must estimate point counts precisely during planning (often leading to over-purchasing or under-provisioning)
- License fees make up a large share of integrator quotations, compressing profit

Ignition broke this model:
- One server license = unlimited tags + unlimited clients + unlimited projects
- Integrators can buy once and reuse without limit
- End customers can freely expand the system without extra license cost

This is not merely a pricing strategy but the **establishment of architectural trust** — Inductive Automation used "unlimited" to express its confidence in the scalability of its platform.

### 6.2 Web-Launch Technology — Installation-Free Deployment

Ignition's Web-Launch mechanism solves one of the most painful problems in industrial IT environments: client software deployment and maintenance.

Traditional SCADA: install the View client on every operator station → update machine by machine on upgrade → version inconsistency causes problems.

Ignition: all clients launch from the Gateway → upgrading the Gateway upgrades all clients → version consistency guaranteed.

### 6.3 Perspective — Mobile-First SCADA

The release of Perspective in 2019 marked a turning point for the SCADA industry:

- **For the first time**, brought mobile responsive design to industrial SCADA
- The same set of screens adapts to phones, tablets and desktops
- Designers design in the browser (a Figma-like workflow)
- The session concept upgrades the traditional "window" to a modern "session"

Perspective's significance in industry is similar to the impact of React Native on mobile development — using the web technology stack to deliver a near-native experience.

### 6.4 MQTT Sparkplug First

Ignition is the earliest commercial SCADA platform to make MQTT Sparkplug a core data protocol. This decision is consistent with Ignition's architectural philosophy:

- **Decentralization**: MQTT natively supports publish/subscribe, with no single point of failure
- **Auto discovery**: Sparkplug allows automatic discovery of devices and tags, reducing engineering configuration
- **Report by Exception**: reduces bandwidth consumption
- **State awareness**: Sparkplug's Birth/Death certificate mechanism provides device online status

### 6.5 Gateway-Centric Architecture

Ignition concentrates all intelligence in the Gateway; clients are "dumb terminals":
- All data acquisition is done in the Gateway (not in clients)
- Clients receive data over a binary protocol (rather than acquiring it themselves)
- Unified security policy and audit logging

This architecture makes Ignition naturally suited to cloud deployment and multi-level architectures.

### 6.6 Inductive University — a Free Education Ecosystem

IU provides 200+ hours of free video training, including certification exams. This lowered the learning barrier for Ignition while creating a user lock-in effect — engineers who learn Ignition are more likely to recommend Ignition.

---

## 7. Reference Value for OpenDIADS

### 7.1 Web-Native HMI Architecture Design

Ignition Perspective is the **most direct reference** for the web strategy of the OpenDIADS Studio IDE:

| Ignition Perspective design | OpenDIADS Studio reference point |
|--------------------------|---------------------|
| Browser-Based Designer | Should OpenDIADS Studio provide an HMI designer that runs entirely in the browser? |
| React + WebSocket real-time communication | OpenDIADS front-end technology stack choice (React/Vue/Svelte + WebSocket) |
| Responsive layout (Flexbox/CSS Grid) | OpenDIADS HMI editor layout engine design |
| Session management | Client session model of the OpenDIADS Runtime |
| Offline mode support | Offline caching strategy of the OpenDIADS Runtime |

**Key design decision**: should OpenDIADS Studio be **web first** or **desktop first**?
- Ignition's experience: Vision (desktop) → Perspective (web); keeping two product lines in parallel doubles the maintenance cost
- If OpenDIADS starts from scratch, it should consider **web first**, with the desktop edition wrapped through Electron

### 7.2 Lessons from the Unlimited Licensing Model

Ignition's unlimited licensing model is a direct reference for OpenDIADS's commercialization path:

| Ignition strategy | OpenDIADS reference |
|-------------|------------|
| Platform free + modules charged | OpenDIADS Studio basic edition free, advanced modules (simulation, debugging, analysis) charged |
| Per server rather than per point/client | OpenDIADS Runtime could choose per-instance / per-CPU-core licensing |
| Low-priced Edge edition | OpenDIADS lightweight Runtime edition for edge / Raspberry Pi |
| 30-day full-feature trial | OpenDIADS offers a full-feature time-limited trial (30 days or longer) |

### 7.3 Gateway-Centric Architecture and Its Relation to HAL

Ignition's Gateway architecture (all data acquisition concentrated in the Gateway) shares similar thinking with the OpenDIADS HAL design:

- Ignition Gateway Tag Provider ↔ OpenDIADS HAL Signal/StreamChannel
- Ignition Gateway manages all protocols uniformly through Tag Providers ↔ OpenDIADS HAL abstracts the transport layer through amw (OpenDIADS Middleware)

**Key reference points**:
- Ignition's Tag Provider plugin architecture can be referenced for the **device driver / protocol adapter architecture** of the OpenDIADS HAL
- Each Tag Provider implements a uniform interface (start/stop/read/write/subscribe) — exactly the HAL amw trait definition
- MQTT Engine's "auto-discover devices and create tags" mechanism can be referenced for automatic topology discovery in the OpenDIADS HAL

### 7.4 Multi-Protocol Adapter Design

Ignition's Tag Provider design provides a reference for OpenDIADS's device driver / protocol adapter architecture:

```
OpenDIADS HAL Driver Architecture (referencing Ignition Tag Provider):
┌─────────────────────────────────────────────┐
│           HAL Driver Manager               │
│  ┌───────┬────────┬────────┬───────────┐   │
│  │Modbus │ OPC UA │ MQTT   │ S7/Siemens│   │
│  │Driver │ Driver │ Driver │ Driver    │   │
│  ├───────┴────────┴────────┴───────────┤   │
│  │     Driver Interface (trait)        │   │
│  │  - connect()                        │   │
│  │  - read(tag) → Signal               │   │
│  │  - write(tag, value)               │   │
│  │  - subscribe(tag, callback)         │   │
│  └──────────────────────────────────────┘   │
│                 ↕                            │
│         HAL amw Transport                  │
└─────────────────────────────────────────────┘
```

### 7.5 Alarm Management (ISA 18.2)

Ignition's Alarm Pipeline design is the reference for the OpenDIADS alarm system:

- Alarm lifecycle management: Active → Unacknowledged → Acknowledged → Cleared
- Alarm pipeline: Filter → Split → Notify → Store
- Alarm Shelving
- Electronic signature acknowledgement

OpenDIADS can implement a similar alarm processing pipeline in the Runtime.

### 7.6 OPC UA Integration Strategy

Ignition's built-in OPC UA Server + Client pattern is worth referencing in OpenDIADS:

- Should the OpenDIADS Runtime have a built-in OPC UA Server? — Yes, this is crucial for interoperability with third-party SCADA/HMI
- Mapping between OPC UA and the HAL signal system: OPC UA Variable ↔ HAL Signal
- The OpenDIADS OPC UA Server can be a Transport implementation of amw

### 7.7 Scripting Language Strategy

Ignition chose Python (Jython) as its scripting language. Reference for OpenDIADS:

- **Python as an extension language**: high familiarity among industrial engineers, a gentle learning curve
- **The Jython problem**: Python 2.7 is no longer maintained; Ignition faces pressure to upgrade to GraalPy/Python 3
- OpenDIADS choice: consider **WASM plugins** (not tied to a specific language) or **Lua** (lightweight embedding)

### 7.8 Community and Ecosystem Building

Ignition's ecosystem building strategy is worth learning from in OpenDIADS:

| Ignition ecosystem component | OpenDIADS reference |
|------------------|------------|
| Inductive University (free training) | OpenDIADS Academy (online docs + video courses + certification system) |
| Integrator Program (certified integrators) | OpenDIADS partner ecosystem (integrators + OEMs) |
| Ignition Exchange (module sharing) | OpenDIADS Marketplace (plugin/template/driver store) |
| Forum (technical community) | OpenDIADS Community (forum + GitHub Discussions) |
| ICC (annual conference) | OpenDIADS Conference |

### 7.9 Web IDE Architecture Trade-offs

Learning from the Ignition Perspective Designer:

- **The Perspective Designer runs entirely in the browser** — this is a signal for OpenDIADS Studio
- Traditional industrial IDEs are all desktop applications (TIA Portal, CODESYS, TwinCAT); Ignition was the first to prove that **industrial SCADA engineering can be done in the browser**
- OpenDIADS Studio should evaluate: can core functionality (PLC programming, HMI design) be webified?
  - **Recommended strategy**: HMI design fully webified, PLC programming desktop first (web implementations of LSP + syntax highlighting are still limited in industrial IDEs)

### 7.10 Pitfalls to Watch Out For

From Ignition's development history, OpenDIADS should note:

1. **Vision ↔ Perspective dual-line maintenance**: two HMI product lines bring a maintenance burden. OpenDIADS should choose a single technology stack from day one.
2. **Jython (Python 2.7) lock-in**: depending on a specific language runtime may become technical debt 10 years later. Long-term maintainability must be considered when choosing an embedded script engine.
3. **Java dependency**: the Gateway's dependence on the Java runtime is a burden in some embedded/Linux RT scenarios. The OpenDIADS Runtime should consider a C/Rust implementation to guarantee real-time behavior and low footprint.
4. **MQTT vendor lock-in**: Ignition's MQTT modules depend on Cirrus Link; a breakdown of that cooperation could affect the product line. OpenDIADS's core communication components should be self-developed or use fully open-source implementations.

---

## Appendix

### A. Product Family

| Product | Description |
|------|------|
| Ignition Platform | Core platform, including Gateway + Designer |
| Ignition Edge | Edge edition (limited functionality, single project single Tag Provider) |
| Ignition Maker Edition | Free edition (non-commercial use: education/personal/prototype) |
| Ignition Cloud Edition | Cloud deployment edition (usage-based billing) |
| Perspective Module | Web/mobile HMI module |
| Vision Module | Traditional desktop HMI module |
| MQTT Engine | MQTT Sparkplug subscription engine |
| MQTT Distributor | MQTT Sparkplug publishing engine |
| MQTT Transmission | Advanced MQTT publishing engine |
| Alarm Notification | Alarm notification module |
| OEE | Overall equipment effectiveness |
| SPC | Statistical process control |
| Reporting | Reporting module |
| SQL Bridge | SQL data bridging |
| Web Development | Custom web development |
| Enterprise Administration | Multi-Gateway management |

### B. Glossary

| Term | English | Description |
|------|------|------|
| Gateway | Gateway | Ignition's core server process |
| Tag | Tag | Data point (analog, digital, string) |
| Tag Provider | Tag Provider | Data source abstraction (OPC UA, Modbus, MQTT, Memory, etc.) |
| Perspective | Perspective | Web/mobile HMI module |
| Vision | Vision | Traditional desktop HMI module |
| Designer | Designer | Engineering development IDE |
| Solution Suite | Solution Suite | Module packaging sales model |
| Upgrade Protection | Upgrade Protection | Continuous update support plan |
| Inductive University | Inductive University (IU) | Free online training platform |
| Integrator Program | Integrator Program | Three-tier certified integrator system |
| Alarm Pipeline | Alarm Pipeline | Alarm processing flow |
| MQTT | Message Queuing Telemetry Transport | IoT messaging protocol |
| Sparkplug | MQTT Sparkplug | MQTT industrial payload specification |
| OPC UA | Open Platform Communications Unified Architecture | Industrial communication standard |

### C. Reference Links

- Inductive Automation official website: https://inductiveautomation.com
- Ignition documentation (8.3): https://www.docs.inductiveautomation.com/docs/8.3
- Ignition forum: https://forum.inductiveautomation.com
- Inductive University: https://inductiveuniversity.com
- Ignition Exchange: https://inductiveautomation.com/exchange
- Ignition pricing: https://inductiveautomation.com/pricing/ignition
- Cirrus Link (MQTT partner): https://www.cirrus-link.com
- Sepasoft (MES modules): https://www.sepasoft.com

### D. Document Version Information

- Document version: 1.0
- Generated date: 2026-07-13
- Author: OpenDIADS Team
- Review status: Draft
- Information sources: Inductive Automation official website, Ignition User Manual (8.3), Ignition Forum, Inductive University, ICC conference materials, third-party technical blogs and analyst reports
- Information marked "to be confirmed" needs further verification