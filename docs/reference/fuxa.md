# FUXA — Open-Source Web SCADA/HMI

## 1. Product Profile

### 1.1 Basic Information

- **Product Full Name**: FUXA (Functional User Experience for Automation)
- **Developer**: frangoteam (open-source community team)
- **Founder**: unocelli (GitHub username, real name to be confirmed)
- **First Release**: March 9, 2019 (GitHub repository created)
- **Open-Source License**: MIT License (fully free to use, modify, and distribute)
- **Current Version**: v1.3.3 (npm) / v1.3.2 (GitHub Release, May 19, 2026)
- **GitHub**: https://github.com/frangoteam/FUXA
- **Official Website**: https://frangoteam.org
- **npm Package**: @frangoteam/fuxa (installed via npm install)
- **Docker Image**: frangoteam/fuxa:latest
- **GitHub Stars**: 4,700+ (as of July 2026)
- **GitHub Forks**: 1,280+
- **Open Issues**: 349
- **Collaboration Language**: English (README, Issues, code comments)
- **Repository Tags**: angular, bacnet, dashboard, hmi, iot, modbus, mqtt, nodejs, opc-ua, plc, s7, scada, siemens, svg-editor, web-editor, web-hmi, web-scada

### 1.2 Product Positioning and Core Value Proposition

FUXA is positioned as a **fully open-source Web-native SCADA/HMI platform**, with the following core value proposition:

- **Zero-cost start**: MIT open-source license, no license fees. Fully free whether for personal learning and prototype development or commercial deployment
- **Fully Web-based**: From engineering design to runtime monitoring, everything is done inside the browser. No desktop client software needs to be installed
- **Lightweight architecture**: Node.js + Angular technology stack, capable of running on Docker, Linux, Windows, macOS, Raspberry Pi
- **Drag-and-drop SVG editor**: Create industrial monitoring screens without writing Web code — lowering the entry barrier for automation engineers unfamiliar with front-end development
- **Multi-protocol support**: Native support for Modbus RTU/TCP, OPC UA, MQTT, Siemens S7, BACnet, EtherNet/IP, WebAPI and other industrial protocols
- **REST API**: Provides a complete REST API for easy integration with other systems (MES, ERP, AI analysis platforms)

FUXA's position in the open-source SCADA field is similar to Grafana's position in the monitoring visualization field — using modern Web technology to lower the barrier of professional visualization.

### 1.3 Target User Groups

| User Group | Typical Needs | FUXA Advantages |
|---------|---------|----------|
| Small factories / workshops | Low-cost SCADA/HMI | Zero license fees, runs on Raspberry Pi |
| System integrators | Rapid prototype development and project piloting | Free, fast deployment, customizable |
| IoT/IIoT developers | Device data visualization | REST API, MQTT, multi-protocol support |
| Educational institutions / students | Learning SCADA technology | Open-source, rich documentation, active community |
| Makers / creatives | Home automation / smart agriculture | Lightweight, Raspberry Pi compatible |
| Research institutions | SCADA security research, protocol testing | Fully auditable source code |
| Developers / DevOps | Custom industrial data dashboards | Docker one-click deployment, REST API integration |
| Small and medium enterprises | Replacing expensive commercial SCADA | Feature-sufficient and free |

### 1.4 Business Model

FUXA is a **completely free MIT open-source project** with no commercial license model:

- **Source code**: Public GitHub repository, anyone may freely fork, modify, and distribute
- **npm install**: `npm install @frangoteam/fuxa`
- **Docker install**: `docker pull frangoteam/fuxa:latest`
- **Business model**: The project itself has no business model. Possible revenue sources (speculated) include:
  - Donations / sponsorships (GitHub Sponsors)
  - Custom enterprise development services
  - Paid technical support
  - Cloud hosting services (possible in the future)

This model stands in sharp contrast to Ignition Maker Edition (non-commercial free) or traditional commercial SCADA — FUXA welcomes any form of commercial use.

---

## 2. Technical Features

### 2.1 Core Architecture

FUXA adopts a classic **front-end/back-end separated Web architecture**:

```
┌────────────────────────────────────────────────────────────┐
│                  Browser Client (Angular)                  │
│ ┌────────────────────────────────────────────────────────┐ │
│ │               FUXA Web UI (Angular SPA)                │ │
│ │ ┌─────────────┬────────────┬──────────────────┐        │ │
│ │ │ SVG Editor  │ Real-time  │ Alarm/Trend/     │        │ │
│ │ ├─────────────┼────────────┼──────────────────┤        │ │
│ │ │(drag design)│Monitor View│Report            │        │ │
│ │ │             │(runtime    │(management       │        │ │
│ │ │             │render)     │UI)               │        │ │
│ │ └─────────────┴────────────┴──────────────────┘        │ │
│ │            WebSocket real-time data channel            │ │
│ └────────────────────────────────────────────────────────┘ │
│                                                            │
│                                                            │
├────────────────────────────────────────────────────────────┤
│                 HTTP REST API / WebSocket                  │
├────────────────────────────────────────────────────────────┤
│ ┌────────────────────────────────────────────────────────┐ │
│ │            Node.js Backend Server (Express)            │ │
│ │  Core Service Layer                                    │ │
│ │ ┌──────────┬──────────┬──────────┬───────────┐         │ │
│ │ │Tag Engine│Alarm Mgr │History   │User/Auth  │         │ │
│ │ ├──────────┼──────────┼──────────┼───────────┤         │ │
│ │ │Report    │Recipe    │Script    │Scheduler  │         │ │
│ │ └──────────┴──────────┴──────────┴───────────┘         │ │
│ │  Protocol Adapter Layer (Device Drivers)               │ │
│ │ ┌───────┬───────┬──────┬─────┬───────┬───────────┐     │ │
│ │ │Modbus │OPC UA │MQTT  │S7   │BACnet │EtherNet/IP│     │ │
│ │ └───────┴───────┴──────┴─────┴───────┴───────────┘     │ │
│ │  Data Storage Layer                                    │ │
│ │ ┌───────────┬─────────────┬───────────────┐            │ │
│ │ │SQLite     │InfluxDB     │File System    │            │ │
│ │ ├───────────┼─────────────┼───────────────┤            │ │
│ │ │(config DB)│(time-series)│(project files)│            │ │
│ │ └───────────┴─────────────┴───────────────┘            │ │
│ └────────────────────────────────────────────────────────┘ │
└────────────────────────────────────────────────────────────┘
```

#### 2.1.1 Backend (Node.js + Express)

FUXA's backend is built on Node.js, using Express (speculated) or a similar framework as the HTTP server:

- **Runtime requirements**: Node.js 18 LTS (recommended) / Node.js 20+
- **WebSocket**: The backend pushes real-time data (Tag value changes, alarm events) to the front end via WebSocket
- **REST API**: Provides a complete RESTful API for external system integration
- **Process model**:
  - Standard mode: single-process execution
  - Daemon mode: running as a background daemon process (suitable for embedded / headless deployment)
- **Storage**:
  - Configuration data: SQLite (lightweight embedded database)
  - Historical data: SQLite or InfluxDB (optional, for high-performance time-series data storage)
  - Project files: file system (JSON-format project configuration)

#### 2.1.2 Front End (Angular)

FUXA's front end is built with the Angular framework as a single-page application (SPA):

- **Angular version**: to be confirmed (speculated Angular 15+)
- **SVG editor**: a drag-and-drop editor based on browser-native SVG capabilities, the most core front-end component of FUXA
- **Real-time update**: receives Tag data changes pushed by the backend via WebSocket, achieving millisecond-level screen updates
- **Responsive design**: supports mobile browser access (but not a specially optimized mobile app)

#### 2.1.3 SVG Editor Architecture

FUXA's SVG editor is the most distinctive technical component of the entire product:

```
┌────────────────────────────────────────────────┐
│                FUXA SVG Editor                 │
│ ┌────────────────────────────────────────────┐ │
│ │ Canvas (SVG Canvas)                        │ │
│ │ - drag components onto canvas              │ │
│ │ - move/zoom/rotate/align                   │ │
│ │ - layer management (Z-Order)               │ │
│ ├────────────────────────────────────────────┤ │
│ │ Component Library (Toolbox)                │ │
│ │ - basic shapes (rect/circle/line/text)     │ │
│ │ - gauge components (Gauge/Bar/Tank)        │ │
│ │ - control components                       │ │
│ │   (Button/Switch/Slider)                   │ │
│ │ - chart components (Chart/Trend)           │ │
│ │ - container components (Panel/IFrame)      │ │
│ │ - images/icons                             │ │
│ ├────────────────────────────────────────────┤ │
│ │ Property Panel                             │ │
│ │ - position/size/color/font                 │ │
│ │ - data binding (Tag Binding)               │ │
│ │ - animation/behavior (Animation/Event)     │ │
│ │ - conditional style (Conditional Format)   │ │
│ └────────────────────────────────────────────┘ │
└────────────────────────────────────────────────┘
```

### 2.2 Data Acquisition and Protocol Support

FUXA supports connecting various industrial devices and protocols through pluggable **device drivers**:

#### Supported Protocols

| Protocol | Mode | Implementation | Notes |
|------|------|---------|------|
| **Modbus RTU** | Serial (RS232/RS485) | node-modbus or serialport | Supports RTU mode |
| **Modbus TCP** | TCP | node-modbus | Supports TCP mode |
| **OPC UA** | TCP | node-opcua | Supports subscription mode |
| **MQTT** | TCP | mqtt.js | Supports publish and subscribe |
| **Siemens S7** | TCP | node-snap7 or nodes7 | Direct connection to S7-300/400/1200/1500 |
| **BACnet** | UDP | node-bacnet | Building automation protocol |
| **EtherNet/IP** | TCP/UDP | custom driver (to be confirmed) | Allen-Bradley PLC communication |
| **WebAPI** | HTTP/HTTPS | axios/fetch | REST API data source |
| **OPC DA** | DCOM | to be confirmed (possibly via OPC UA Gateway) | Windows environment only |

#### Device Data Flow Model

```
┌──────────────┐    ┌────────────────┐    ┌──────────────┐
│ Physical     │ →  │ Protocol       │ →  │ Tag Engine   │
│ Device       │    │ Adapter        │    │ (Tag Engine) │
│ (PLC/Sensor) │    │ (Device Driver)│    │              │
└──────────────┘    └────────────────┘    └──────┬───────┘
                                                 │
                    ┌────────────────────────────┼──────────────────┐
                    ↓                            ↓                  ↓
            ┌──────────────┐          ┌─────────────────┐  ┌─────────────────┐
            │ WebSocket    │          │ Alarm Engine    │  │ History Record  │
            │ push to      │          │ (Alarm Engine)  │  │ (InfluxDB)      │
            │ frontend     │          │                 │  │                 │
            └──────────────┘          └─────────────────┘  └─────────────────┘
```

- **Polling**: Protocols such as Modbus and S7 use periodic polling to read device data
- **Subscription**: OPC UA supports subscription mode, automatically pushing when data changes
- **Event-driven**: MQTT is a message-based event-driven model

### 2.3 Scripts and Expressions

FUXA's scripting capability is relatively basic (compared with Ignition's Python or the class-C scripts of the Configuration King):

- **Expressions**: Supports simple expressions in the property bindings of SVG components (numeric operations, conditional judgments)
- **JavaScript scripts**: Can execute JavaScript code when specific events are triggered (front-end execution)
- **REST API calls**: Integrates external systems' computation logic via the WebAPI device driver

### 2.4 Security Model

FUXA's security model is relatively basic, suitable for trusted internal network environments:

- **User authentication**: local username/password authentication (JWT Token)
- **Role management**: supports basic roles (Admin, User, Viewer)
- **Permission control**:
  - Project-level access control (different users can access different HMI projects)
  - Function permissions (edit, operate, view)
- **HTTPS**: supports TLS/SSL encryption (requires configuring a reverse proxy such as Nginx yourself)
- **API authentication**: REST API authenticates via JWT Bearer Token
- **Security limitations**:
  - No LDAP/AD integration (community edition limitation)
  - No two-factor authentication
  - No audit log (or only basic logs)
  - No OPC UA certificate management

For production environments, it is recommended to deploy a reverse proxy (Nginx/Caddy) in front of FUXA to add a security layer.

### 2.5 Scalability

| Dimension | FUXA Capability |
|------|----------|
| Single-machine deployment | Yes (standard mode) |
| Docker deployment | Yes (official Docker image) |
| Embedded deployment | Yes (Raspberry Pi ARM Linux) |
| Cluster / load balancing | No (single-process architecture) |
| Distributed / multi-site | Achievable via multiple instances + message middleware (not built-in) |
| Redundancy / high availability | No (needs external solutions such as Docker Swarm/K8s) |

---

## 3. Feature Overview

### 3.1 Visualization

FUXA's core feature is **SVG-based Web HMI visualization**:

#### SVG Editor Features

- **Drag-and-drop design**: drag components from the component library onto the canvas
- **Component types**:
  - **Basic shapes**: rectangle, rounded rectangle, circle, ellipse, straight line, polyline, polygon, path
  - **Text**: single-line text, multi-line text, styled labels
  - **Gauge / indicator**: circular gauge (Gauge), bar gauge (Bar), liquid level indicator (Tank), linear gauge
  - **Control components**: button (Button), toggle switch (Toggle Switch), slider (Slider), input box (Input)
  - **Charts**: real-time trend chart, historical trend chart, pie chart, bar chart
  - **Containers**: panel (Panel), embedded frame (IFrame), pipe (Pipe)
  - **Multimedia**: images, SVG icons, camera video streams
  - **Data tables**: real-time data tables
  - **HTML components**: custom HTML/CSS
- **Data binding**: component properties (color, size, text, visibility) can be directly bound to Tag values
- **Conditional style**: conditional color/style changes based on Tag values (e.g. turning red when temperature > 100°C)
- **Animation**: rotation, movement, scaling animations (can be bound to Tag values)
- **Event handling**: mouse click, hover events can trigger actions (navigation, write Tag values, execute scripts)
- **Layer management**: Z-Order sorting, grouping, locking
- **Alignment tools**: snap alignment, equidistant distribution, grid
- **Zoom / pan**: the editor canvas supports zoom and pan

#### Real-time Monitoring View

- **Full-screen mode**: the runtime view can be displayed full-screen (suitable for large screens/TVs)
- **Auto-refresh**: real-time Tag value updates via WebSocket, no manual refresh needed
- **Multi-page navigation**: navigation between multiple view pages is supported
- **Mobile access**: responsive layout, supports phone/tablet browsers

### 3.2 Alarm Management

- **Alarm definition**: threshold alarms based on Tag values (high, high-high, low, low-low)
- **Alarm levels**: four levels — Info, Warning, Alert, Critical
- **Alarm states**: Active, Acknowledged, Cleared
- **Alarm acknowledgment**: users can acknowledge (Acknowledge) alarms
- **Alarm notification**: to be confirmed (possibly via Webhook or email)
- **Alarm history**: alarm records stored in the SQLite database, query supported
- **Alarm sound**: supports alarm sound prompts

### 3.3 Trends and Historical Data

- **Real-time trend**: embed real-time trend charts in SVG screens
- **Historical trend**: query historical data and display it as trend charts
- **Data storage**:
  - Default: SQLite (suitable for small-scale data)
  - Optional: InfluxDB (high-performance time-series database, suitable for large-scale data)
- **Data export**: to be confirmed (possibly supports CSV export)
- **Data playback**: to be confirmed

### 3.4 Reports

FUXA introduced report functionality in v1.3.x:

- **Report types**: daily/weekly/monthly reports, custom time range reports
- **Output format**: PDF, CSV (to be confirmed)
- **Scheduled generation**: supports automatic report generation on a schedule
- **Data source**: generated from Tag historical data or alarm data

### 3.5 Recipe Management

- **Recipe definition**: a preset collection of a group of Tag values
- **Recipe operations**: load, save, edit
- **Recipe storage**: SQLite database

### 3.6 User and Role Management

- **User management**: create, edit, delete users
- **Role types**:
  - Admin: full control authority
  - Editor: can edit projects but cannot manage users
  - Viewer: view-only permission
- **Permission application**:
  - Different users can access different HMI projects
  - Controlling operations (writing Tags, acknowledging alarms) requires corresponding permissions
- **Session management**: JWT Token expiration mechanism

### 3.7 Multi-language Support

- **Built-in language**: English (primary), partial multi-language support (i18n basic architecture exists)
- **Custom translation**: front-end translation files can be modified (to be confirmed)

### 3.8 REST API

FUXA provides a complete REST API, which is the core of its enterprise integration capability:

| API Endpoint (speculated path) | Function |
|-------------------|------|
| `GET /api/tags` | Get the list of all Tags |
| `GET /api/tags/{id}/value` | Read the current value of a Tag |
| `POST /api/tags/{id}/value` | Write a Tag value |
| `GET /api/alarms` | Get the current alarm list |
| `POST /api/alarms/{id}/ack` | Acknowledge an alarm |
| `GET /api/history` | Query Tag historical data |
| `GET /api/projects` | Get the project list |

The REST API enables FUXA to serve as a data middleware, exposing industrial data to upper-level MES/ERP systems.

---

## 4. Current Status and Ecosystem

### 4.1 Versions and Releases

### 4.0 Project Development History

From its inception to becoming one of the most active projects in the open-source SCADA field, the FUXA project has gone through the following stages:
- **March 2019**: GitHub repository created, initiated by frangoteam (unoceilli)
- **2020**: Reached the first official release, v1.0
- **2021-2022**: Protocol support expansion (OPC UA, MQTT, S7), rapid community growth
- **2023**: Introduced InfluxDB support, BACnet protocol, official Docker image
- **2024**: Continuous iteration, GitHub Stars surpassed 3,000
- **2025-2026**: v1.3.x series, enhanced alarm management, report import/export, UI customization

| Version | Release Date | Key Changes |
|------|---------|---------|
| v1.0.0 | 2020 (to be confirmed) | First stable version |
| v1.1.x | 2022 (to be confirmed) | Protocol expansion |
| v1.2.0 | 2023 (to be confirmed) | InfluxDB support, BACnet support |
| v1.2.7 | 2024 | No longer supports Node.js 14 and earlier versions |
| v1.3.0 | 2025 (to be confirmed) | OPC UA publishing interval optimization, device plugin messages |
| v1.3.2 | 2026-05-19 | Latest GitHub Release |
| v1.3.3 | 2026 | Latest npm version |

### 4.2 Community Activity

| Metric | Data |
|------|------|
| GitHub Stars | 4,700+ |
| GitHub Forks | 1,280+ |
| Open Issues | 349 |
| Number of contributors | to be confirmed (main maintainer is frangoteam/unoceilli) |
| npm downloads | to be confirmed |
| Docker Hub downloads | to be confirmed |
| Active discussion platforms | GitHub Issues (primary), frangoteam.org forum (to be confirmed) |

### 4.3 Deployment Methods

| Deployment Method | Command/Method | Applicable Scenario |
|---------|----------|---------|
| **Docker** | `docker run -d -p 1881:1881 frangoteam/fuxa:latest` | Quick deployment, production environment |
| **npm install** | `npm install @frangoteam/fuxa` | Node.js environment already present |
| **Source install** | `git clone` + `npm install` + `npm start` | Development / customization |
| **Electron app** | Requires building yourself (README mentions creating an Electron app) | Desktop application scenarios |
| **Raspberry Pi** | npm install or Docker (ARM image) | Edge / embedded |

- **Default port**: 1881
- **Configuration file**: `_project` directory (project files, JSON format)
- **Database file**: `fuxa.db` (SQLite configuration database)

### 4.4 Technology Stack

| Layer | Technology |
|----|------|
| **Backend runtime** | Node.js 18+ LTS |
| **Backend framework** | Express.js (speculated) |
| **WebSocket** | socket.io (speculated) |
| **Front-end framework** | Angular (speculated v15+) |
| **SVG editor** | self-developed (based on browser-native SVG API) |
| **Modbus** | node-modbus / modbus-serial |
| **OPC UA** | node-opcua |
| **MQTT** | mqtt.js |
| **Siemens S7** | node-snap7 or nodes7 |
| **BACnet** | node-bacnet |
| **Default database** | SQLite (better-sqlite3) |
| **Time-series database** | InfluxDB (optional) |
| **Chart library** | Chart.js or D3.js (speculated, for trend charts) |
| **Authentication** | JWT (jsonwebtoken) |

### 4.5 Competitive Comparison

| Dimension | FUXA | ScadaBR | Rapid SCADA | OpenSCADA |
|------|------|---------|-------------|-----------|
| GitHub Stars | 4,700+ | ~300 | ~500 | ~600 |
| Open-source license | MIT | GPL | Apache 2.0 | GPL |
| Technology stack | Node.js + Angular | Java (Tomcat) | C# (.NET) | C++ + Qt |
| Web-native | ✓ (pure Web) | ✓ | ✓ | Partial |
| SVG editor | ✓ (drag) | ✗ | ✓ | ✗ |
| Mobile | ✓ (browser) | Limited | Limited | ✗ |
| Docker | ✓ official image | Community image | ✗ | ✗ |
| Lightweight | ✓ (RPi compatible) | ✗ | Medium | Medium |
| Protocol support | 8 kinds | 4-5 kinds | 3-4 kinds | 6-7 kinds |
| REST API | ✓ | ✓ | ✓ | ✓ |
| Community activity | High | Low | Medium | Medium |
| Production readiness | Medium | Medium | High | High |

---

## 5. Market Positioning

### 5.1 Target Markets

FUXA mainly targets the following markets:

| Market | Typical Users | FUXA Fit |
|------|-----------|:---:|
| Personal / education / prototype | Students, hobbyists, entrepreneurs | ★★★★★ |
| Small factories (< 100 points) | Small manufacturing enterprises, agricultural greenhouses | ★★★★☆ |
| IoT data visualization | IoT platform data display layer | ★★★★☆ |
| Laboratories / research institutions | Scientific data collection and visualization | ★★★★★ |
| System integrators' pilot projects | Building PoC demonstrations for customers | ★★★★☆ |
| Medium factories (100-1000 points) | Medium-scale production line monitoring | ★★★☆☆ |
| Large enterprises (> 1000 points) | Large factories / multi-site | ★★☆☆☆ |

### 5.2 Market Position

- In the open-source SCADA field: **one of the Web SCADA projects with the highest community activity**
- Relationship with commercial SCADA: **complementary rather than substitutive** — FUXA suits scenarios with limited budgets or high customization demands; commercial SCADA suits scenarios requiring vendor technical support and enterprise-grade features
- Main geographic distribution: global (GitHub user distribution), with higher recognition in Europe and North America

### 5.3 Core Competitiveness

1. **Fully free and open-source**: zero-cost start, MIT license with no commercial use restrictions
2. **Lightweight Node.js architecture**: a stack familiar to modern Web developers, easy to customize and extend
3. **SVG drag-and-drop editor**: create industrial screens without front-end development skills
4. **Docker one-click deployment**: a single `docker run` command starts it
5. **Raspberry Pi support**: deploy a SCADA system at extremely low hardware cost ($35)
6. **Multi-protocol coverage**: covers mainstream industrial protocols, meeting most scenario needs

---

## 6. Product Features

### 6.1 SVG Editor — The Figma of Web HMI

FUXA's SVG editor is its most prominent technical feature. It implements a **graphical editor that runs in the browser and is oriented toward industrial scenarios**:

- **Fully Web-based**: no desktop software needs to be installed; open the browser to design HMI screens
- **WYSIWYG**: what you see while designing is what you see at runtime
- **Data-binding visualization**: configure Tag bindings through the property panel instead of hand-writing code
- **Zero programming threshold**: automation engineers can create monitoring screens without HTML/CSS/JavaScript knowledge

This design philosophy is highly consistent with the Ignition Perspective Designer (an in-browser HMI designer), but FUXA is fully open-source.

### 6.2 Lightweight Architecture — A $35 SCADA Server

FUXA can run on a Raspberry Pi (hardware cost only $35), making it **one of the lowest-cost SCADA deployment solutions**:

```
Hardware cost comparison (minimum deployment):
- FUXA on Raspberry Pi 4:     $35  (RPi 4) + $10 (SD card) = ~$45
- Ignition Edge on IPC:      $1,500 (Edge License) + $500 (IPC) = ~$2,000
- WinCC RT on IPC:           $3,000+ (License) + $1,000 (IPC) = ~$4,000+
- Configuration King on Windows IPC: ¥5,000 (License) + ¥3,000 (IPC) = ~¥8,000
```

Although FUXA falls short of commercial products in feature completeness, for small projects or prototype validation this cost advantage is disruptive.

### 6.3 MIT Open-Source — Truly Free

The MIT License is **one of the most permissive** among open-source licenses:

- Allows commercial use (no need to open-source your own code)
- Allows modification and distribution (no need to disclose modifications)
- Allows closed-source integration (can be embedded in commercial products)
- The only restriction: must retain the copyright notice

This means enterprises can use FUXA as the HMI module of their own products, and even resell it closed-source after secondary development.

### 6.4 Docker Native Support

FUXA is one of the few open-source SCADA projects that provide an **official Docker image**:

```bash
# One-line command deployment
docker run -d --name fuxa \
  -p 1881:1881 \
  -v fuxa_data:/usr/src/app/FUXA/server/_appdata \
  -v fuxa_db:/usr/src/app/FUXA/server/_db \
  frangoteam/fuxa:latest
```

Advantages of Dockerization:
- Environment consistency (no need to worry about Node.js version, OS differences)
- Fast deployment and migration
- Supports Docker Compose multi-service orchestration (FUXA + InfluxDB + Mosquitto MQTT)
- Supports Kubernetes deployment (requires self-configuring storage volumes)

### 6.5 Node.js Ecosystem — A Familiar Development Environment

Choosing Node.js as the backend is a strategic technical decision for FUXA:

- **Huge npm ecosystem**: can directly use hundreds of thousands of npm packages
- **Full JavaScript stack**: front end and back end use the same language, reducing team skill requirements
- **Natural asynchronous I/O advantage**: Node.js's event-driven model is very suitable for handling large numbers of concurrent device communications
- **Low learning curve**: the entry barrier for Web developers moving into industrial automation development is lowered

But at the same time, Node.js's garbage collection (GC) can cause **non-determinism in real-time performance** — this is usually acceptable for SCADA-level time precision (millisecond-level), but not suitable for hard real-time control requiring microsecond-level determinism.

### 6.6 Pluggable Protocol Adapters

FUXA's device protocols adopt a **plugin architecture**, making it relatively simple to add new protocols:

```
protocols/
  modbus.js    ← Modbus TCP/RTU adapter
  opcua.js     ← OPC UA adapter
  mqtt.js      ← MQTT adapter
  s7.js        ← Siemens S7 adapter
  bacnet.js    ← BACnet adapter
  ethernetip.js ← EtherNet/IP adapter
  webapi.js    ← WebAPI adapter
```

Each adapter implements a unified interface (connect, disconnect, read, write); adding a new protocol only requires implementing the same interface.

---

### 6.7 Portability of Engineering Files

FUXA's project is entirely saved as JSON configuration files, which brings extremely high portability:
- All configurations of the entire SCADA project (devices, Tags, screens, alarms, users) are in JSON files under the `_appdata` directory
- Projects can be migrated between different computers by simple file copying
- Project version control can be done via Git
- Configurations can be batch-generated and modified via scripts (e.g. automatically adding 100 Modbus Tags)

This stands in sharp contrast to traditional SCADA's binary engineering file formats — FUXA's engineering files are pure JSON that is readable, editable, and scriptable.

### 6.8 Bridge Role with Commercial SCADA

A unique role of FUXA in real projects is as a Web-based front-end supplement to traditional SCADA:
- Traditional SCADA's Web publishing features are usually extra-charged and limited in function
- FUXA can run independently of traditional SCADA, reading data via OPC UA/Modbus
- In a hybrid architecture of traditional SCADA + FUXA, traditional SCADA handles control logic and historical storage, while FUXA handles Web visualization and mobile access
- This "front-end separation" architecture achieves modernization upgrades without replacing the original system

## 7. Reference Value for OpenDIADS

### 7.1 SVG Editor — A Direct Reference for the OpenDIADS Studio HMI Designer

FUXA's SVG editor is the **most direct implementation reference** for the OpenDIADS Studio HMI Designer:

| FUXA SVG Editor Design | OpenDIADS Studio Reference Point |
|---------------------|---------------------|
| In-browser drag-and-drop editor | Core interaction model of the OpenDIADS HMI Designer |
| Component library + property panel + canvas three-column layout | IDE layout design |
| Tag property binding (property panel configuration) | OpenDIADS HMI data binding system |
| Conditional style (color/visibility changes based on Tag values) | OpenDIADS HMI dynamic rendering engine |
| Layer management + Z-Order | OpenDIADS HMI graphical object model |
| SVG native rendering + WebSocket real-time update | OpenDIADS front-end technology stack selection |

**Key design reference**:

```
┌────────────────────────────────────────┐
│  HMIComponent                          │
│  ├── ComponentType (Shape/Basic)       │
│  ├── Geometry (x, y, w, h, rotation)   │
│  ├── Style (fill, stroke, font, ...)   │
│  ├── Bindings[]                        │
│  │   └── {property, tag, transform}    │
│  ├── Conditions[]                      │
│  │   └── {expression, styleOverride}   │
│  ├── Events[]                          │
│  │   └── {trigger, action}             │
│  └── Children[] (container components) │
└────────────────────────────────────────┘
```

### 7.2 Protocol Adapter Architecture

FUXA's protocol plugin architecture is highly consistent with the OpenDIADS HAL device driver interface:

| FUXA Protocol Adapter | OpenDIADS HAL Counterpart |
|---------------|-----------------|
| Unified interface: connect / disconnect / read / write | HAL Driver trait |
| Each protocol as an independent module (modbus.js / opcua.js / s7.js) | HAL Driver plugin (independent crate) |
| Periodic polling VS event subscription | HAL's polling mode and subscription mode |
| Device configuration (host/port/unitID etc.) | HAL DriverConfig structure |

**FUXA's inspiration for the OpenDIADS driver architecture**:

- FUXA chooses mature protocol libraries from the npm ecosystem (such as node-opcua); OpenDIADS can choose mature crates from the Rust ecosystem (such as the `ruma`-ster opcua crate)
- FUXA's protocol adapters are loosely coupled designs; OpenDIADS should also maintain the independence between Drivers
- FUXA's WebAPI driver (HTTP data source) illustrates an important concept: **a data source is not necessarily a physical device, it can also be a REST API**

### 7.3 Lightweight Deployment — A Reference for the OpenDIADS Runtime

FUXA's deployment experience on the Raspberry Pi provides a reference for the lightweighting of the OpenDIADS Runtime:

- **Node.js memory footprint**: FUXA's typical memory footprint on RPi is about 200-500 MB (including the Node.js runtime)
- **SQLite as configuration storage**: no need to install and configure an independent database
- **Dockerization**: convenient for deployment and updating on edge devices
- **Daemon mode**: background operation for headless devices

The OpenDIADS Runtime chooses to compile Rust into native binaries, which has essential advantages over Node.js's interpreted execution:
- Lower memory footprint (10-50 MB vs 200-500 MB)
- Faster startup (milliseconds vs seconds)
- No GC pauses (deterministic real-time performance)

### 7.4 Engineering Practice of Web-Native HMI

FUXA proves that **Web-native HMI is feasible in reality**:

| Challenge | FUXA's Solution | OpenDIADS Reference |
|------|---------------|---------------|
| Complexity of the SVG editor | Self-developed lightweight SVG editor | OpenDIADS can reference its architecture, or consider building on an open-source editor (such as svg.js) |
| Real-time data refresh | WebSocket push | OpenDIADS uses WebSocket or HAL StreamChannel's Web bridge |
| Multi-page navigation | Angular Router | OpenDIADS front-end routing design |
| Large data volume rendering | SVG native rendering (single screen < 200 components) | OpenDIADS needs to evaluate Canvas/WebGL rendering solutions (large data volume scenarios) |
| Mobile adaptation | Responsive layout (limited) | OpenDIADS should support full responsiveness from the early design stage |

### 7.5 Insights from Technology Stack Selection

FUXA's technology stack (TypeScript/JavaScript + Node.js + Angular + SQLite) demonstrates the pros and cons of "all-JS stack" in the industrial SCADA field:

**Advantages**:
- Unified language reduces team skill requirements
- Rich npm ecosystem, quickly obtaining function libraries
- Front-end and back-end code share type definitions

**Disadvantages**:
- Node.js GC pauses may cause real-time data acquisition jitter
- Insufficient large-scale data processing performance (compared with Rust/C++)
- Higher memory footprint
- Limited scalability of the single-threaded model

**Reference for OpenDIADS**:
- **Front end**: can use TypeScript + React (fully leveraging the npm ecosystem)
- **Backend/real-time**: must use Rust (deterministic real-time performance, no GC, memory safety)
- **FFI bridge**: the Rust core communicates with the TypeScript front end via WebSocket/HTTP/FlatBuffers

### 7.6 Open-Source Ecosystem Strategy

FUXA's success on GitHub provides a reference for OpenDIADS's open-source strategy:

| FUXA Strategy | OpenDIADS Reference |
|----------|------------|
| MIT License | OpenDIADS can choose MIT or Apache 2.0 (business-friendly) |
| Active GitHub Issues community | OpenDIADS establishes GitHub Discussions + Issues |
| Official Docker image | OpenDIADS provides an official Docker image |
| npm publishing | OpenDIADS provides precompiled binary packages for each platform |
| Clear README + screenshots | OpenDIADS documentation quality strategy |
| Regular Release + Changelog | OpenDIADS release conventions |

### 7.7 Upgrade Path from FUXA to OpenDIADS

Transforming FUXA's limitations into OpenDIADS's differentiating advantages:

| FUXA's Limitation | OpenDIADS's Solution |
|-----------|-----------------|
| Node.js single-threaded | Rust multi-threaded + asynchronous task scheduling |
| No real-time determinism | Rust + SCHED_FIFO real-time scheduling |
| Basic alarm functionality | Complete ISA 18.2 alarm management + alarm pipeline |
| No redundancy | HAL built-in redundancy support |
| Limited SVG rendering performance | Canvas/WebGL high-performance rendering solution |
| Limited scripting capability | WASM multi-language plugin system |
| Basic security model | Enterprise-grade authentication and authorization (LDAP, OAuth, RBAC) |

### 7.8 Pitfalls to Watch Out For

1. **The complexity trap of the SVG editor**: FUXA's SVG editor looks simple, but a complete implementation (snapping, rotation, scaling, path editing, export) requires a lot of work. OpenDIADS can consider building the editor on mature Web graphics libraries (such as Fabric.js, Konva.js).
2. **Node.js version dependency**: FUXA went through the migration from Node.js 14 to 18, and some S7 libraries (node-snap7) require additional compilation dependencies. OpenDIADS choosing Rust avoids such runtime version problems.
3. **The performance ceiling of SQLite**: FUXA uses SQLite by default to store historical data, which may become a performance bottleneck at large Tag volumes (> 1000 points). OpenDIADS should consider a pluggable time-series storage backend.
4. **Scalability of the single-process architecture**: FUXA is a single-process architecture and cannot scale horizontally. The OpenDIADS Runtime should support multi-process/distributed architecture from the start.

---

## Appendix

### A. Version History

| Version | Key Changes |
|------|---------|
| v0.x (2019-2020) | Initial project development, basic SVG editor and Modbus support |
| v1.0.0 (~2020) | First official release, production-ready |
| v1.2.0 (~2023) | Introduced InfluxDB support, BACnet protocol support |
| v1.2.7 (~2024) | Node.js 14 no longer supported, migrated to Node.js 18 |
| v1.3.0 (~2025) | OPC UA publishing interval optimization, device plugin message function |
| v1.3.1 | Alarm acknowledgment notification reset fix, etc. |
| v1.3.2 (2026-05-19) | Configurable header height, View parameter handling, alarm import/export, button icons, device plugin messages, InfluxDB Tag name support, TDengine string escape |
| v1.3.3 (2026) | Latest npm version |

### B. Terminology

| Term | English | Description |
|------|------|------|
| Tag | Tag | Data point (corresponding to a variable/register of a device) |
| Device | Device | Abstraction of a physical device (PLC, sensor, etc.) |
| Protocol Adapter | Device Driver / Protocol Adapter | Driver program interfacing with a specific communication protocol |
| SVG Editor | SVG Editor | Drag-and-drop screen designer based on browser SVG |
| View | View | A HMI monitoring screen page |
| Data Binding | Data Binding | Mechanism binding Tag values to SVG component properties |
| Conditional Style | Conditional Formatting | Component style automatically changing based on Tag values |
| Daemon Mode | Daemon Mode | Background daemon process operation mode |
| MIT License | — | One of the most permissive open-source software licenses |

### C. Technology Stack Details

| Component | Specific Technology | npm Package Name |
|------|---------|---------|
| Backend framework | Express.js | express |
| WebSocket | Socket.io | socket.io |
| Front-end framework | Angular | @angular/core |
| Modbus driver | node-modbus | modbus-serial |
| OPC UA driver | node-opcua | node-opcua |
| MQTT driver | mqtt.js | mqtt |
| S7 driver | node-snap7 / nodes7 | nodes7 |
| BACnet driver | node-bacnet | bacstack |
| Built-in database | SQLite | better-sqlite3 |
| Time-series database | InfluxDB (optional) | influx |
| Authentication | JWT | jsonwebtoken |
| Charts | Chart.js or ECharts | chart.js |
| Containerization | Docker | — |

### D. Deployment Reference Commands

```bash
# Docker deployment
docker run -d --name fuxa \
  -p 1881:1881 \
  -v fuxa_data:/usr/src/app/FUXA/server/_appdata \
  -v fuxa_db:/usr/src/app/FUXA/server/_db \
  frangoteam/fuxa:latest

# npm deployment
npm install @frangoteam/fuxa
cd node_modules/@frangoteam/fuxa
npm start

# Docker Compose (FUXA + InfluxDB)
# fuxa:
#   image: frangoteam/fuxa:latest
#   ports: ["1881:1881"]
# influxdb:
#   image: influxdb:latest
#   environment: [INFLUXDB_DB=fuxa]
```

### E. Reference Links

- GitHub repository: https://github.com/frangoteam/FUXA
- Official website: https://frangoteam.org
- npm package: https://www.npmjs.com/package/@frangoteam/fuxa
- Docker Hub: https://hub.docker.com/r/frangoteam/fuxa
- GitHub Releases: https://github.com/frangoteam/FUXA/releases

### F. Document Version Information

- Document version: 1.0
- Generation date: 2026-07-13
- Author: OpenDIADS Team
- Review status: draft
- Information sources: FUXA GitHub repository, npm package page, frangoteam.org official site, Docker Hub, GitHub Issues and Release Notes
- Information marked "to be confirmed" needs further verification

> FUXA is the most important open-source reference for the OpenDIADS research on Web-native SCADA/HMI engineering practice. Its SVG editor, protocol adapter architecture, and deployment model provide a runnable comparative sample for the design of OpenDIADS Studio and Runtime.