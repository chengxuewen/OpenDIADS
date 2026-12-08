# OPC UA — Industrial Communication Unified Architecture

> **IEC 62541 standardization — the industrial 4.0 communication standard from OPC Classic to the unified architecture**
> Standardization body: OPC Foundation (founded 1996)
> OPC UA first release: 2008 (specification Parts 1-8)
> Current version: OPC UA 1.05 (released 2022)
> License: specifications freely available, implementations must follow OPC Foundation compliance requirements
> Website: opcfoundation.org

---

## 1. Product Profile

### 1.1 OPC Foundation and Historical Evolution

The OPC Foundation was founded in 1996, initially created jointly by five industrial automation companies (Fisher-Rosemount, Intellution, Opto 22, Rockwell Software, Siemens) to solve the interoperability problem of data exchange between industrial applications on the Windows platform.

**The OPC Classic era (1996-2008)**:

OPC (OLE for Process Control) was originally based on Microsoft's COM/DCOM (Component Object Model / Distributed COM) technology. This choice was natural at the time — Windows was the dominant operating system for industrial host computers, and COM provided a standard mechanism for inter-process communication.

| OPC Classic specification | Full name | Function | Status |
|----------------|------|------|------|
| OPC DA (Data Access) | Data Access specification | Reading and writing of real-time process data | Superseded by OPC UA, but still widespread in legacy systems |
| OPC HDA (Historical Data Access) | Historical Data Access | Historical trend data and aggregate queries | Functionality integrated into OPC UA Historical Access |
| OPC A&E (Alarms & Events) | Alarms & Events | Process alarm notification, operator acknowledgement | Functionality integrated into OPC UA Alarms & Conditions |
| OPC Commands | Command specification | Control command dispatch | Functionality integrated into OPC UA Methods |
| OPC XML-DA | XML Data Access | Web Service-style data access | Transitional technology, superseded by OPC UA |
| OPC UA (Unified Architecture) | Unified Architecture | Fully re-architected service-oriented architecture | Current mainstream standard |

The inherent limitations of COM/DCOM eventually drove the birth of OPC UA:
1. **Windows platform lock-in**: COM/DCOM is Microsoft proprietary technology and cannot cross platforms
2. **Complex DCOM configuration**: DCOM security configuration for distributed OPC systems is regarded as the nightmare of industrial IT
3. **Outdated security model**: The COM security model was designed in the 1990s and does not meet modern industrial cybersecurity requirements
4. **Difficult firewall traversal**: DCOM uses dynamic port allocation, which is hard to manage with firewall policies
5. **Lack of data modeling capability**: OPC DA can only represent flat tag lists, with no information modeling capability

**OPC UA standardization process**:

| Year | Milestone | Description |
|------|--------|------|
| 2003 | OPC UA project launched | OPC Foundation decided to develop a new-generation architecture independent of COM |
| 2006 | OPC UA specification drafts released | First batch of Part 1-8 specification drafts for review |
| 2008 | OPC UA 1.00 released | Official release, becoming the basis of the IEC 62541 standard |
| 2010 | IEC 62541 standardization | OPC UA adopted as international standard IEC 62541 |
| 2015 | OPC UA 1.03 | Added preliminary PubSub support, HTTPS transport |
| 2017 | OPC UA 1.04 | PubSub officially released (UADP over UDP + MQTT broker), new Nano/Micro device Profiles |
| 2020 | OPC UA 1.04 revision | Security enhancements, extended Companion Spec support |
| 2022 | OPC UA 1.05 | Latest version, WebSocket transport standardized, new security policies |

### 1.2 Fundamental Differences Between OPC UA and OPC Classic

| Dimension | OPC Classic (DA/HDA/A&E) | OPC UA |
|------|------------------------|--------|
| Technical basis | Microsoft COM/DCOM (Windows proprietary) | Platform-neutral service-oriented architecture (SOA) |
| Data model | Flat tag (Tag) list | Object-oriented information model (Address Space + type hierarchy) |
| Discovery mechanism | Manual configuration of OPC Server ProgID/CLSID | Standardized Discovery Server (FindServers/GetEndpoints) |
| Transport protocol | DCOM (TCP port 135 + dynamic ports) | opc.tcp (TCP port 4840), opc.https (443), WebSockets |
| Security model | DCOM security (NTLM/Kerberos) | Multi-layer security: application authentication (x509) + user authentication + message signing/encryption + audit |
| Platform support | Windows only | Windows, Linux, macOS, VxWorks, embedded RTOS, Android, iOS |
| Data types | VARIANT (COM variant type, limited) | Extended type system (including enums, structs, multi-dimensional arrays, optional fields) |
| Data access | Synchronous/asynchronous Read/Write | Read/Write + Subscription (publish/subscribe) + MonitoredItem |
| Historical data | Separate specification (OPC HDA) | Built into OPC UA Part 11 |
| Alarms | Separate specification (OPC A&E) | Built into OPC UA Part 9 |
| Method invocation | None (OPC Commands is a separate specification) | Built-in Method node + Call service |
| Extensibility | No standard extension mechanism | Companion Specification + custom type system |

### 1.3 Product Positioning and Core Value Proposition

OPC UA's positioning evolved from the original "solving the interoperability problem of industrial software on Windows" to "the unified communication standard for industrial 4.0 and IIoT". Its core value propositions include:

1. **Platform independence**: From embedded sensors to enterprise cloud, one communication protocol covers the full stack
2. **Security-first design**: Multi-layer security (authentication + encryption + audit) is built in from the start of protocol design, not added afterward
3. **Information modeling capability**: It transmits not only data but also the semantics of data (types, relationships, metadata)
4. **Backward compatibility and forward extension**: Through Profile and Companion Spec mechanisms, it supports a wide range of device types and industry requirements
5. **The core communication standard of Germany's Industrie 4.0 RAMI 4.0**: RAMI 4.0 (Reference Architecture Model Industrie 4.0) designates OPC UA as the only recommended communication-layer standard

### 1.4 Relationship Positioning with OpenDIADS

The reference value of OPC UA for OpenDIADS lies mainly in two aspects:
- **Information modeling**: OPC UA's Address Space + Type System provides design references for the naming system and component interface model of the OpenDIADS HAL
- **Communication integration**: Exposing an OPC UA interface externally from the OpenDIADS Runtime is the key to interoperability with other industrial systems
- **Security**: OPC UA's multi-layer security model can be referenced for OpenDIADS's HalQoS security_domain

Reference value score: ⭐⭐⭐⭐⭐ (5/5)

---

## 2. Technical Characteristics

### 2.1 System Architecture

OPC UA adopts a service-oriented architecture (SOA), where clients access the server's data and functions through service calls:

```
┌─────────────────────────────────────────────────────────────┐
│                     OPC UA Client                            │
│  ┌───────────────────────────────────────────────────────┐  │
│  │  Client Application                                   │  │
│  │  ┌──────────┐  ┌──────────┐  ┌────────────────────┐  │  │
│  │  │ Data     │  │ Alarm    │  │ Historical Trend   │  │  │
│  │  │ Access   │  │ Receive  │  │ Analysis           │  │  │
│  │  └──────────┘  └──────────┘  └────────────────────┘  │  │
│  └───────────────────────────────────────────────────────┘  │
│  ┌───────────────────────────────────────────────────────┐  │
│  │  OPC UA Client SDK (UA Stack)                         │  │
│  │  ┌──────────┐  ┌──────────┐  ┌────────────────────┐  │  │
│  │  │ Serial-  │  │ Secure   │  │ Session            │  │  │
│  │  │ ization  │  │ Channel  │  │ Management         │  │  │
│  │  └──────────┘  └──────────┘  └────────────────────┘  │  │
│  └───────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────┘
                              │
                  ┌───────────┴───────────┐
                  │ OPC UA Binary / JSON   │
                  │ opc.tcp / opc.https /  │
                  │ WebSocket              │
                  └───────────┬───────────┘
┌─────────────────────────────────────────────────────────────┐
│                     OPC UA Server                            │
│  ┌───────────────────────────────────────────────────────┐  │
│  │  OPC UA Server SDK (UA Stack)                         │  │
│  │  ┌──────────┐  ┌──────────┐  ┌────────────────────┐  │  │
│  │  │ De-      │  │ Secure   │  │ Session            │  │  │
│  │  │ serial-  │  │ Channel  │  │ Management         │  │  │
│  │  │ ization  │  │          │  │                    │  │  │
│  │  └──────────┘  └──────────┘  └────────────────────┘  │  │
│  └───────────────────────────────────────────────────────┘  │
│  ┌───────────────────────────────────────────────────────┐  │
│  │  Server Application                                   │  │
│  │  ┌──────────────────────────────────────────────────┐ │  │
│  │  │              Address Space                        │ │  │
│  │  │  ┌────────┐  ┌────────┐  ┌────────┐  ┌────────┐ │ │  │
│  │  │  │Objects │  │ Types  │  │ Views  │  │Methods │ │ │  │
│  │  │  └────────┘  └────────┘  └────────┘  └────────┘ │ │  │
│  │  └──────────────────────────────────────────────────┘ │  │
│  └───────────────────────────────────────────────────────┘  │
│  ┌───────────────────────────────────────────────────────┐  │
│  │  Underlying data sources (PLC / DCS / database /      │  │
│  │  sensors...)                                          │  │
│  └───────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────┘
```

### 2.2 Information Model — Core

OPC UA's information model is its most distinctive technical feature. It is not a simple data transmission protocol, but a semantic, object-oriented data modeling framework.

**Address Space**:

The Address Space is the collection of all data and metadata that an OPC UA Server exposes to clients. Each element in it is a Node.

**Node Classes**:

| Node class | Description | Key attributes | OpenDIADS corresponding concept |
|---------|------|---------|---------------|
| **Object** | Structured data container (can contain Variable/Method/other Object) | NodeId, BrowseName, DisplayName, EventNotifier | component (a controller, a sensor, an actuator) |
| **Variable** | The actual carrier of data (value + metadata) | Value, DataType, ValueRank, AccessLevel, MinimumSamplingInterval, Historizing | Pin (the value carrier of a Signal) |
| **Method** | Callable operation (similar to function call) | InputArguments, OutputArguments, Executable, UserExecutable | RPC (remotely callable operation) |
| **ObjectType** | Type definition (template) of an Object | Defines the Variable and Method an Object instance should contain | Function block type definition (FUNCTION_BLOCK) |
| **VariableType** | Type definition of a Variable | Defines the data type, value range, engineering units of a Variable | Storage data type metadata |
| **ReferenceType** | Type definition of a Reference | Defines the semantics of relationships between nodes (Organizes, HasComponent, HasProperty, etc.) | Semantics of connection relationships between HAL components |
| **DataType** | Data type definition | Basic types (Int32, Float, String...) or custom structs | HAL 14 unified types |
| **View** | Filtered subset of the Address Space | Organizes nodes from a specific perspective (e.g., "maintenance view", "operator view") | Not applicable for now (OpenDIADS is runtime-oriented, not information browsing) |

**Core node identifiers**:

- **NodeId**: The unique global identifier of a node. It can be numeric (Numeric, i=85), string (String, "myTemp"), GUID, or Opaque (binary). The NodeId space is isolated by Namespace Uri and NamespaceIndex
- **BrowseName**: A human-readable, meaningful name used to browse in the Address Space
- **DisplayName**: A localized (multilingual) display name

**Basic structure of the Address Space** (under the root node):

```
Root (i=84)
├── Objects (i=85)          ← all instance objects (temperature sensors, valves, motors...)
│   ├── DeviceSet
│   │   ├── TemperatureSensor1
│   │   │   ├── CurrentValue (Variable)
│   │   │   ├── EngineeringUnits (Variable)
│   │   │   └── StatusCode (Variable)
│   │   └── Motor1
│   │       ├── Speed (Variable)
│   │       ├── Start (Method)
│   │       └── Stop (Method)
│   └── Server
├── Types (i=86)            ← type system (all ObjectType, VariableType, DataType definitions)
│   ├── ObjectTypes
│   │   ├── BaseObjectType
│   │   ├── FolderType
│   │   └── AnalogItemType (contains EURange, EngineeringUnits, InstrumentRange)
│   ├── VariableTypes
│   │   ├── BaseDataVariableType
│   │   └── AnalogItemType (derived from BaseDataVariableType)
│   ├── DataTypes
│   │   ├── BaseDataType
│   │   ├── Boolean, SByte, Byte, Int16, UInt16, Int32, UInt32, Int64, UInt64
│   │   ├── Float, Double, String, DateTime, Guid, ByteString
│   │   └── EUInformation (engineering units)
│   └── ReferenceTypes
│       ├── References (non-hierarchical)
│       ├── HierarchicalReferences (hierarchical)
│       │   ├── Organizes
│       │   ├── HasComponent
│       │   ├── HasProperty
│       │   └── HasSubtype
│       └── NonHierarchicalReferences
│           ├── HasTypeDefinition
│           └── HasModellingRule
└── Views (i=87)            ← filtered views of the Address Space
    └── MaintenanceView
        └── (shows only maintenance-related variables and alarms)
```

**Reference mechanism**:

OPC UA defines semantic relationships between nodes through References. A Reference is itself typed (ReferenceType), which is the core mechanism of the OPC UA information model.

| Reference type | Semantics | Example |
|--------------|------|------|
| Organizes | Organizational hierarchy (logical grouping, folder structure) | Objects → DeviceSet → TemperatureSensor1 |
| HasComponent | Component containment relationship (strong ownership) | TemperatureSensor1 → CurrentValue (the Variable is a part of it) |
| HasProperty | Property relationship (metadata, not deletable or renamable) | CurrentValue → EngineeringUnits (metadata property) |
| HasTypeDefinition | Type definition relationship | TemperatureSensor1 → AnalogItemType (what type this Object is) |
| HasSubtype | Type inheritance relationship | AnalogItemType → BaseDataVariableType (subtype relationship) |
| HasModellingRule | Modeling rule (mandatory/optional) | Marks whether a Variable is a mandatory inclusion |

### 2.3 Service Sets

OPC UA defines 37 services, divided into 10 service sets. The core services are as follows:

**Discovery Service Set**:
- `FindServers`: The client discovers available OPC UA servers in the network
- `GetEndpoints`: Obtains the server's available endpoints (Endpoint, including protocol, security policy, authentication method)
- `RegisterServer`: The server registers itself with the Discovery Server

**Session Service Set**:
- `CreateSession`: The client establishes a secure session with the server (exchanges certificates, negotiates security parameters)
- `ActivateSession`: Activates the session (client authentication — user/password or x509 certificate)
- `CloseSession`: Closes the session

**View Service Set**:
- `Browse`: Browses the tree structure of the Address Space (the client discovers which variables and objects exist on the server)
- `BrowseNext`: Subsequent request for paginated browsing
- `TranslateBrowsePathsToNodeIds`: Converts a human-readable path (e.g. "/Objects/DeviceSet/TemperatureSensor1/CurrentValue") into a NodeId

**Attribute Service Set**:
- `Read`: Reads one or more attribute values of a node (e.g. a Variable's Value, DataType, DisplayName)
- `Write`: Writes attribute values of a node
- `HistoryRead`: Reads historical data (raw data, processed data, events)
- `HistoryUpdate`: Writes historical data

**MonitoredItem Service Set**:
- `CreateMonitoredItems`: Creates monitored items in a Subscription (specifies which Variables' changes to monitor)
- `ModifyMonitoredItems`: Modifies the sampling interval, deadband, trigger conditions of monitored items
- `DeleteMonitoredItems`: Deletes monitored items
- `SetMonitoringMode`: Enables/disables monitored items
- `SetTriggering`: Sets trigger relationships (a change in one monitored item triggers reporting of other monitored items)

**Subscription Service Set**:
- `CreateSubscription`: Creates a subscription (defines publishing interval, lifetime, maximum notifications)
- `ModifySubscription`: Modifies subscription parameters
- `DeleteSubscriptions`: Deletes subscriptions
- `Publish`: The client polls for subscription notifications (the server packages changed data as a NotificationMessage and returns it)
- `Republish`: Retransmits lost notifications

**Method Service Set**:
- `Call`: The client calls a Method exposed by an Object on the server (with input arguments, returning output arguments)

**Query Service Set**:
- `QueryFirst` / `QueryNext`: Type-based queries (similar to SQL queries over the Address Space)

### 2.4 Publish/Subscribe (PubSub) — IIoT Core

OPC UA 1.04's PubSub (introduced in 2017) is its key extension into IIoT (Industrial Internet of Things). Unlike the traditional Client/Server mode (one-to-one bound communication), PubSub supports a one-to-many loosely coupled communication mode.

**Two PubSub transport modes**:

**1. Connectionless mode: UADP over UDP**
- UADP (UA Datagram Protocol) — OPC UA's custom UDP packet format
- Supports multicast: one Publisher sends data via UDP multicast, multiple Subscribers receive simultaneously
- Typical latency: 1-10ms (within a LAN)
- Typical bandwidth: 1-100 Mbps
- Applicable scenarios: machine-to-machine (M2M) real-time communication, data exchange between controllers
- No delivery guarantee (unlike the reliable connection of Client/Server mode)

**2. Broker-based mode: MQTT / AMQP**
- Messages are relayed through a message broker (Broker, e.g. Eclipse Mosquitto, EMQX)
- Publisher → Broker → Subscriber: fully decouples publisher and subscriber
- MQTT: lightweight IoT protocol, suitable for low-bandwidth, high-latency networks (e.g. WAN, cloud)
- AMQP: enterprise-grade message queue, suitable for advanced routing and transactional messages
- Supports JSON encoding (good compatibility with cloud applications) and UADP encoding (better performance)

**PubSub network message (NetworkMessage) structure**:

```
┌──────────────────────────────────────────────────────────────┐
│                    NetworkMessage Header                     │
│  ┌────────────────────┬───────────────────────────────────┐  │
│  │ PublisherId         │ DataSetWriterId                   │  │
│  └────────────────────┴───────────────────────────────────┘  │
├──────────────────────────────────────────────────────────────┤
│                    DataSetMessage                            │
│  ┌──────────────────────────────────────────────────────────┐ │
│  │ DataSetMessage Header                                    │ │
│  │ ┌───────────────┬──────────────┬─────────────────────┐ │ │
│  │ │SequenceNumber  │ Timestamp    │ Status              │ │ │
│  │ └───────────────┴──────────────┴─────────────────────┘ │ │
│  ├──────────────────────────────────────────────────────────┤ │
│  │ Payload                                                  │ │
│  │ ┌─────────────┬─────────────┬─────────────┬───────────┐│ │
│  │ │Field 1 Value│Field 2 Value│Field 3 Value│...        ││ │
│  │ │(Speed=1500) │(Temp=42.5)  │(Status=OK)  │           ││ │
│  │ └─────────────┴─────────────┴─────────────┴───────────┘│ │
│  └──────────────────────────────────────────────────────────┘ │
└──────────────────────────────────────────────────────────────┘
```

**Direct reference for OpenDIADS**: The publish/subscribe mode of OPC UA PubSub has a precise semantic mapping to the StreamChannel primitive of the OpenDIADS HAL. PubSub's DataSetMessage corresponds to one data frame of a StreamChannel.

### 2.5 Security Model

OPC UA's security design is its core advantage over most industrial communication protocols:

**Layered security model**:

```
┌──────────────────────────────────────────────────────┐
│         Application Layer (application-layer security) │
│  ┌────────────────────────────────────────────────┐  │
│  │  User Authentication                            │  │
│  │  ├── username/password                          │  │
│  │  ├── x509 user certificate                      │  │
│  │  └── WS-SecurityToken (Web service)             │  │
│  │  Authorization                                  │  │
│  │  ├── Role & Permission model                    │  │
│  │  └── Node-level read/write/execute permission   │  │
│  └────────────────────────────────────────────────┘  │
├──────────────────────────────────────────────────────┤
│         Communication Layer (communication-layer security) │
│  ┌────────────────────────────────────────────────┐  │
│  │  Application Authentication                     │  │
│  │  └── x509 certificate (client ↔ server mutual)  │  │
│  │  Message Security                               │  │
│  │  ├── Sign (signing — integrity + non-repudiation) │  │
│  │  ├── SignAndEncrypt (sign+encrypt — integrity + confidentiality) │  │
│  │  └── None (no security — only for isolated networks) │  │
│  └────────────────────────────────────────────────┘  │
├──────────────────────────────────────────────────────┤
│         Transport Layer (transport-layer security)      │
│  ┌────────────────────────────────────────────────┐  │
│  │  opc.tcp://  → UA Secure Conversation           │  │
│  │  opc.https:// → TLS (Transport Layer Security)  │  │
│  │  WebSocket   → WSS (WebSocket Secure over TLS)  │  │
│  └────────────────────────────────────────────────┘  │
└──────────────────────────────────────────────────────┘
```

**Security Policies**:

| Policy | Signing algorithm | Encryption algorithm | Key length | Security strength |
|------|---------|---------|---------|---------|
| None | none | none | — | Only for isolated systems (e.g. single-board test bench) |
| Basic128Rsa15 | RSA-SHA1 | AES128 | RSA 1024 | Deprecated (no longer meets minimum security requirements) |
| Basic256 | RSA-SHA1 | AES256 | RSA 1024 | Deprecated |
| Basic256Sha256 | RSA-SHA-256 | AES256 | RSA 2048 | Deprecated (deprecated in OPC UA 1.04) |
| Aes128-Sha256-RsaOaep | RSA-OAEP-SHA256 | AES128-SHA256 | RSA 2048 | Recommended (current production environment standard) |
| Aes256-Sha256-RsaPss | RSA-PSS-SHA256 | AES256-SHA256 | RSA 4096 | Recommended (high-security scenarios) |

**Audit**:
An OPC UA server automatically generates audit events (Audit Event), recording all security-related operations: session creation/closure, user authentication success/failure, variable writes (before-and-after value comparison), method calls (call arguments and results). Audit logs can be used for compliance checks and post-incident security analysis.

**Reference for OpenDIADS**:
- The security_domain marker of OpenDIADS HalQoS (D16 decision) can draw classification ideas from OPC UA's multi-layer security model
- OPC UA's permission model (Node-level read/write/execute control) can map directly to the permission checks of OpenDIADS's Signal and RPC
- OPC UA's audit events can be referenced for the operation audit function of the OpenDIADS industrial debugging bridge

### 2.6 Transport Protocol Options

| Transport protocol | URI Scheme | Description | Typical application |
|---------|-----------|------|---------|
| **UA TCP** | opc.tcp:// | OPC UA native binary protocol. Based on TCP, default port 4840. Highest performance (binary encoding, no extra encapsulation) | Shop-floor level, controller-to-controller communication |
| **HTTPS** | opc.https:// | OPC UA binary or JSON encoding over HTTPS. Supports standard Web security (TLS) | Enterprise level, WAN communication through firewalls |
| **WebSocket** | —(new, OPC UA 1.05) | Binary or JSON encoding over WebSocket. Allows browsers to act directly as OPC UA clients | Web HMI, cloud dashboards |

### 2.7 Profile System

OPC UA defines capability subsets of devices through the Profile mechanism, ensuring that devices of different complexity can claim a minimum conformant feature set:

| Profile | Target device | Core capabilities | Typical use case |
|---------|---------|---------|---------|
| **Nano Embedded Device Server** | Extremely constrained embedded devices (< 256KB RAM) | Contains only the most basic UA services (Read/Write basic-type variables), no type system, no session security | Smart sensors (temperature/pressure transmitters), RFID readers |
| **Micro Embedded Device Server** | Constrained embedded devices (< 1MB RAM) | Contains basic browsing (Browse), Subscription, x509 certificate security | Embedded controllers, edge gateways |
| **Standard UA Server** | Full-function industrial PC/server | Complete Address Space, type system, historical data, alarms and conditions, method calls | SCADA server, MES interface, DCS gateway |
| **Global Discovery Server** | Plant-wide discovery service | Registers endpoint information of all UA Servers in the plant | Centralized device discovery and management in large plants |
| **PubSub Publisher** | Data publisher | Publishes data via UDP (UADP) or MQTT (JSON/UADP) | High-speed data stream publishing (e.g. vibration monitoring, power analysis) |
| **PubSub Subscriber** | Data subscriber | Receives subscription data from UDP multicast or MQTT broker | Data analysis, cloud platforms |

---

## 3. Function Overview

### 3.1 Core Capability Matrix

| Capability | Status | Description |
|------|------|------|
| Data Access | Mature | Read/write real-time process variables, including analog (Engineering Units/EURange) and discrete values |
| Historical Access | Mature | Raw data queries, aggregate data processing, event history |
| Alarms & Conditions | Mature | Multi-level alarm state machine, Shelving, Acknowledge, Dialog |
| Methods | Mature | Remotely callable operations, with input/output arguments |
| Subscription | Mature | Push notifications driven by data changes, including Deadband and sampling interval |
| PubSub | Available | Two modes: UDP multicast + MQTT/AMQP broker |
| Discovery | Mature | Automatic discovery of OPC UA servers and their endpoints in the network |
| Audit | Mature | Automatic recording of security operations (session creation, variable writes, method calls) |
| Redundancy | Available | Transparent failover for clients (Transparent Failover) |
| Aggregation | Available | Server-side data aggregation (average, minimum, maximum, count, etc.) |
| Reverse Connect | Available | Client-initiated connection (traverses firewalls/NAT) |

### 3.2 Data Access in Detail

Key attributes of each Variable node:

- `Value`: The current value (any OPC UA data type)
- `DataType`: The exact data type of the value (e.g. Int32, Float, String)
- `ValueRank`: The dimensionality of the value (-2=Any, -1=Scalar, 0=Unknown, 1=one-dimensional array, 2=two-dimensional array...)
- `AccessLevel`: The effective access permission of the current client (readable/writable/subscribable)
- `UserAccessLevel`: The effective access permission of the current user
- `MinimumSamplingInterval`: The minimum sampling interval allowed for this variable (ms, hardware limit)
- `Historizing`: Whether historical data is recorded
- `StatusCode`: The quality flag of the value (Good/Bad/Uncertain + sub-status code)

**AnalogItem**:
A variable type derived from `BaseDataVariableType`, with engineering-unit semantics attached:
- `EURange`: Engineering unit range (e.g. -50°C to 150°C)
- `EngineeringUnits`: Engineering units (e.g. °C, MPa, rpm)
- `InstrumentRange`: The upper limit of the instrument's physical range
- The value is automatically converted from the raw value (e.g. 4-20mA ADC counts) to engineering units when read

**DiscreteItem**:
- `TwoStateDiscreteType`: Two-state switch quantity (Open/Closed, On/Off)
- `MultiStateDiscreteType`: Multi-state discrete quantity (e.g. a motor's Off/Starting/Running/Stopping/Fault states)

### 3.3 Alarms & Conditions

OPC UA's A&C model is an extremely complete alarm system design:

**Alarm state machine**:

```
  Inactive                 Active
       │                     │
       ├─────────────────────┤  condition satisfied/not satisfied
       │                     │
       ▼                     ▼
  Acknowledged          Unacknowledged
       │                     │
       ├── Confirm ──────────┤
       │                     │
       ▼                     ▼
   Shelved            Active+Unacknowledged
   (timed or manual shelving)
```

**Key alarm concepts**:
- **Condition**: A specific state (e.g. overtemperature, low pressure, network disconnection)
- **Alarm**: A Condition that requires operator attention
- **Event**: A state-change notification (no state tracking)
- **Shelving**: Temporarily suspends an alarm (e.g. ignoring alarms during a known maintenance window)
- **Acknowledge**: The operator confirms awareness of the alarm
- **Confirm**: The system automatically confirms (when the condition recovers automatically)
- **Area/Plant Hierarchy**: Organizes alarms by production area (facilitating alarm grouping and filtering)

### 3.4 Historical Access

OPC UA supports three historical data query modes:

1. **Historical Raw**: Stored raw sample points (timestamp + value + quality for each sample point)
2. **Historical Modified**: Sample points with additional processing information (e.g. interpolation, manual correction markers)
3. **Historical Aggregate**: Server-side aggregate computation (e.g. hourly mean, maximum, standard deviation), so the client does not need to pull all raw data
4. **Historical Events**: Queries of historical alarm and event records

---

## 4. Current Status and Ecosystem

### 4.1 Standardization and Adoption Status

| Dimension | Data |
|------|------|
| Current OPC UA version | 1.05 (released 2022) |
| IEC standardization | IEC 62541 (full set of standards, updated in sync with OPC UA specifications) |
| Germany Industrie 4.0 RAMI | OPC UA is the only recommended communication standard |
| EU industrial cloud initiatives | GAIA-X / Catena-X use OPC UA as the data exchange protocol |
| US IIC (Industrial Internet Consortium) | OPC UA is one of the core connection frameworks |
| Global NAMUR | Recommends OPC UA for process automation communication |
| China intelligent manufacturing standards system | OPC UA is incorporated into the GB/T 33863 series of standards |

### 4.2 Companion Specifications Ecosystem

OPC UA's companion specs are an important achievement of industry standardization — cooperating with industry-specific organizations to define information models specific to that industry:

| Companion specification | Drafting organization | Industry/domain |
|---------|---------|---------|
| **ADI** | OPC Foundation + analytical instrument manufacturers | Generic information model for analytical instruments (spectrometers, chromatographs) |
| **FDI** | FDI Cooperation (FieldComm Group + OPCF + PROFIBUS + FDT) | Field device integration (next-generation device integration standard unifying EDD and FDT) |
| **PLCopen** | PLCopen | IEC 61131-3 PLC information model (including program organization unit publishing/state) |
| **PackML** | OMAC | State machine and data model for packaging machinery |
| **Weihenstephan** | TU München | Unified state model for beverage filling lines |
| **AutoID** | AIM-D | Automatic identification devices (barcode scanners, RFID) |
| **Robotics** | VDMA | Generic information model for robot systems |
| **Machine Vision** | VDMA | Machine vision system model |
| **Machine Tools (umati)** | VDW | Generic interface standard for machine tools (CNC) |
| **EUROMAP 77/83** | EUROMAP | Information model for plastics and rubber machinery (injection molding machines) |
| **ISA-95 / IEC 62264** | ISA / IEC | Enterprise-control system integration (MES and DCS data exchange) |
| **MDIS** | MCS-DCS Interface Standard | Subsea production control system interface standard |
| **Powerlink** | EPSG | Power industry communication |

### 4.3 SDK Ecosystem

| SDK | Language | License | Description |
|-----|------|--------|------|
| **open62541** | C (99 standard) | MPL v2.0 | The most active open-source OPC UA implementation. Supports Server + Client + PubSub. Widely used in embedded devices and IoT projects |
| **UA-.NET Standard** | C#/.NET | GPL v2 + commercial license | Officially maintained by the OPC Foundation. Full support for Server + Client + PubSub |
| **node-opcua** | TypeScript/JavaScript | MIT | The most widely used Node.js OPC UA implementation. Supports Server + Client |
| **Python opcua-asyncio** | Python | LGPL | asyncio-based Python implementation. Suitable for rapid prototyping and data acquisition scripts |
| **S2OPC** | C | Apache 2.0 | OPC UA implementation designed for safety-critical systems (developed by ANSSI and Airbus) |
| **Unified Automation SDK** | C/C++/Java/.NET | Commercial license | The most mature commercial implementation. Industry-benchmark performance and reliability |
| **Softing SDK** | C++/.NET | Commercial license | Commercial implementation from a long-established German automation company |
| **Prosys OPC UA SDK** | Java | Commercial license | Leading Java implementation |
| **C++ SDK (open62541++)** | C++ | Various | Multiple C++ wrappers based on open62541 |

### 4.4 Integration with OPC UA over TSN

OPC UA over TSN (Time-Sensitive Networking) has been a key development direction since 2020. TSN is a set of IEEE 802.1 standards that provides deterministic latency and clock synchronization over standard Ethernet.

OPC UA over TSN combines:
- OPC UA (communication protocol + information model) — defines "what is said"
- TSN (deterministic network) — guarantees "when it arrives"

This enables OPC UA to meet the real-time requirements of field-level communication, directly challenging the position of traditional industrial Ethernet protocols such as PROFINET and EtherCAT.

---

## 5. Market Positioning

### 5.1 Competitive Analysis with Other Industrial Communication Protocols

| Dimension | OPC UA | MQTT | DDS | PROFINET / EtherCAT |
|------|--------|------|-----|---------------------|
| Information model | Powerful information modeling capability (type system, references, companion specs) | None (topic strings only) | Type-based topics (DDS Topic Types) | Limited semantics (device configuration GSD/GSDML files) |
| Communication mode | Client/Server + PubSub | Pub/Sub only | Pub/Sub (DCPS) | Producer/consumer + cyclic IO data exchange |
| Real-time performance | Medium (UA TCP 1-10ms) + TSN can reach < 1ms | Low (MQTT broker relay latency) | Low latency (< 100μs, DDS real-time implementations) | Extremely high (EtherCAT 100μs, PROFINET IRT 31.25μs) |
| Security | Multi-layer complete security (authentication, encryption, signing, audit) | Relies on TLS (basic security) | Security extensions (DDS Security) | Limited (industrial networks mainly rely on physical isolation) |
| Platform | Fully platform-neutral | Fully platform-neutral | Fully platform-neutral | Dedicated hardware/ASIC (slave side requires dedicated chips) |
| Cloud integration | UA TCP has difficulty traversing firewalls, requires UA proxy or PubSub MQTT | Naturally cloud-friendly (existing MQTT brokers in the cloud) | Requires DDS routing service to connect to the cloud | Not supported |
| Scale | Full stack from sensor to cloud | Full stack from device to cloud | Intra-system communication, large-scale distributed systems | Within a single control domain (< 100m cable) |
| Overhead | Medium (binary UA encoding) | Low (MQTT minimum 2-byte header) | Medium to high (DDS RTPS protocol) | Extremely low (EtherCAT processing on-the-fly) |

**Positioning summary**:
- OPC UA: The "common language" of industrial interoperability — used for inter-system integration, enterprise-level data exchange and cloud connectivity
- MQTT: The lightweight data pipeline from IIoT devices to the cloud — used for low-power sensors and cloud data lakes
- DDS: High-reliability distributed systems — used for defense, aerospace, autonomous driving
- PROFINET / EtherCAT: High-speed real-time fieldbus — used for motion control and sub-millisecond I/O refresh

OPC UA is not meant to replace PROFINET or EtherCAT, but serves as the standard for "horizontal integration" (cross-system, cross-platform data exchange), while fieldbus continues to handle "vertical" real-time device control. OPC UA over TSN attempts to break this division of labor, but it is still in the early deployment stage.

---

## 6. Product Features

### 6.1 Information Modeling Rather Than Data Transmission

OPC UA's most core differentiating feature: it not only transmits data (like Modbus), but also transmits the semantics of data. Every Variable in the Address Space carries a data type, engineering units, value range, instrument range, and quality flag — the receiver does not need an extra "tag mapping table" or "Excel configuration document" to understand the meaning of the data. The OPC UA server itself is the data dictionary.

### 6.2 Security-First Design

Unlike protocols such as Modbus (no security) and EtherNet/IP (optional security), OPC UA builds security into the core features at the protocol design stage rather than adding it afterward. Every layer has a corresponding security mechanism — transport-layer TLS, communication-layer message signing and encryption, application-layer user authentication and permission management. This multi-layer security design is the key reason OPC UA was adopted by the industrial network information security standard (IEC 62443).

### 6.3 From Sensor to Cloud

The OPC UA Nano Embedded Device Profile can run on sensors with < 256KB RAM, while the Standard UA Server can run in a data center. The same protocol, the same information model, covers the full stack from embedded devices → edge controllers → SCADA → MES → ERP → cloud.

### 6.4 The Ecosystem Power of Companion Specifications

Companion Specifications allow domain experts to define industry-specific information models without modifying the OPC UA core specification. This means OPC UA's scope of application can expand indefinitely — as long as an industry organization cooperates with the OPC Foundation to define that industry's information model.

### 6.5 Backward Compatibility and Forward Extension

The OPC UA Profile mechanism allows gradual adoption — starting from the simplest Nano Server and progressively adding functionality (Micro → Standard → PubSub). This mechanism avoids an "all-or-nothing" requirement on device manufacturers.

---

## 7. Reference Value for OpenDIADS

### 7.1 OPC UA Address Space vs OpenDIADS HAL Naming System (⭐⭐⭐⭐⭐)

OPC UA's Address Space and node-type system provide the most complete industrial reference for the component naming and interface model of the OpenDIADS HAL:

| OPC UA concept | OpenDIADS HAL mapping | Analysis |
|------------|-----------------|------|
| Object node (Organizes hierarchy) | component (a controller/sensor/actuator) | The OPC UA Objects tree corresponds to the HAL component topology |
| Variable node | Pin (the value carrier of a Signal) | Each Variable's Value + DataType + Quality corresponds to a HAL Pin's value + type + state |
| Method node | RPC primitive (remote procedure call) | The semantics of the OPC UA Call service for HAL RPC (request/response, timeout) |
| HasComponent reference | Sub-Pin containment relationship of component.interface | The Pin set under a component interface |
| HasProperty reference | Pin metadata (data type, engineering units, range) | Metadata properties of the configuration plane (Config Barrier) |
| ReferenceType hierarchy | Signal/StreamChannel connection relationship semantics | OPC UA's typed references can be referenced for semantic annotation of HAL connections |
| Type System (ObjectType/VariableType) | Function block type definition (FUNCTION_BLOCK template) | The OPC UA type system maps directly to the IEC 61131-3 type hierarchy |
| Browse Service | HalDiscovery (component discovery and endpoint enumeration) | Browser discovers which variables exist on a server → discovers which Pins a component has |
| Address space hierarchy | Hierarchical naming of component.interface.name | Objects → DeviceSet → Component → Interface → Pin |

### 7.2 OPC UA PubSub vs OpenDIADS StreamChannel (⭐⭐⭐⭐⭐)

The publish/subscribe mode of OPC UA PubSub has a precise structural mapping to the StreamChannel primitive of OpenDIADS:

| OPC UA PubSub | OpenDIADS StreamChannel | Mapping analysis |
|--------------|----------------------|---------|
| Publisher | StreamChannel writer (Writer) | Multiple Publishers can write to the same StreamChannel |
| Subscriber (UDP Multicast) | StreamChannel reader (Reader) | Multicast reception = StreamChannel's "multi-read" semantics |
| DataSetMessage | One frame of data of a StreamChannel | Contains SequenceNumber + Timestamp + value array |
| SequenceNumber | StreamChannel frame sequence number | Used to detect frame loss and out-of-order |
| PublisherId | Service identifier of HalDiscovery | Identifies the source of a StreamChannel |
| WriterGroup | Aggregated publishing group of multiple StreamChannels | Multiple stream data of the same period published together |
| UADP over UDP | amw_zenoh transport (UDP/IP) | High-performance transport layer |
| MQTT Broker | amw_mqtt transport (optional) | Cloud-friendly transport layer |

**Key design insights**:
1. OPC UA PubSub's DataSetMessage contains SequenceNumber and Timestamp — exactly the data frame structure that OpenDIADS StreamChannel needs. OpenDIADS can directly borrow the DataSetMessage frame format to design the StreamChannel frame header.
2. UADP's zero-copy design (binary encoding written directly into the UDP payload) corresponds to OpenDIADS's FlatBuffers strategy (D19) — avoiding JSON encoding overhead in performance-critical scenarios.
3. The MQTT broker mode validates the architectural feasibility of "decoupling publisher and subscriber through a message broker", consistent with amw's replaceable HalTransport trait design.

### 7.3 OPC UA Method Call vs OpenDIADS RPC (⭐⭐⭐⭐)

| OPC UA Method | OpenDIADS RPC | Comparison |
|-------------|------------|------|
| Call service (request/response) | RPC request/response | Fully consistent semantics |
| InputArguments (typed parameter list) | RPC request parameters (typed) | Consistent parameter serialization requirements |
| OutputArguments | RPC response result | Consistent return types |
| Executable flag | Runtime callability check | Config Barrier + LockLevel (D17) |
| UserExecutable flag | RBAC permission control | Operator/engineer permission distinction |
| StatusCode (Bad_MethodInvalid...) | RPC error code | Recommend adopting a similarly structured error type |

### 7.4 OPC UA Security vs OpenDIADS HalQoS security_domain (⭐⭐⭐⭐)

| OPC UA security feature | OpenDIADS HalQoS | Analysis |
|---------------|---------------|------|
| Application authentication (x509 certificate) | security_domain: "trusted" | Mutual trust verification between nodes |
| User authentication (user/pwd + x509) | RBAC permission model | Operator/engineer/administrator permission grading |
| Message signing (Sign) | Message integrity verification | Tamper prevention — optional on the data plane, mandatory on the control plane |
| Message encryption (SignAndEncrypt) | Message confidentiality | May not be needed in network-isolation scenarios |
| Audit | Industrial debugging bridge operation audit | Records all configuration changes and control operations |
| Security Policy | HalQoS.security_policy field | Recommend adding — different policies for local/isolated/protected |

### 7.5 OPC UA Design Patterns OpenDIADS Should Adopt

| Adoption | OPC UA pattern | OpenDIADS implementation suggestion |
|------|-----------|----------------|
| ✅ Adopt directly | Hierarchical Address Space naming (Objects → ... → Variable) | Three-level naming system of component.interface.pin |
| ✅ Adopt directly | Type System (value type + engineering units + range) | Metadata extension of the HAL 14 types (each Pin can carry EngineeringUnits and Range) |
| ✅ Adopt directly | DataSetMessage frame structure (SeqNum + Timestamp + Values[]) | The StreamChannel data frame format references it directly |
| ✅ Adopt directly | Structured StatusCode (Good/Bad/Uncertain → sub-status code) | Pin value quality flag replaces simple OK/Error |
| ✅ Adopt with modification | Method Call → RPC | Add timeout mechanism and degradation strategy (OPC UA Method has no built-in timeout) |
| ✅ Adopt with modification | PubSub Broker mode → amw transport | Use amw's HalTransport trait to implement different brokers (Zenoh as the primary implementation) |
| ⚠️ Adopt with caution | Complete Address Space (including Browse navigation) | Not needed in Phase 1 (adds runtime overhead), consider in Phase 2+ |
| ❌ Do not adopt | One UA Stack per server (heavyweight protocol stack) | OpenDIADS uses lightweight FlatBuffers + Zenoh (lower memory and CPU overhead) |

### 7.6 OPC UA Design Pitfalls OpenDIADS Should Avoid

| OPC UA pitfall | Lesson for OpenDIADS |
|------------|-----------------|
| **Protocol stack complexity**: open62541's single library exceeds 500,000 lines of C code; the learning and integration cost of a commercial UA stack is extremely high | OpenDIADS HAL must stay lightweight — the small interface of the amw transport trait is enough to replace the underlying transport |
| **Information overload**: The complete browsing and query mechanism of the Address Space produces unpredictable load in real-time systems | HAL Discovery should return a minimal information set (component name + Pin list + types), without browsing the entire topology |
| **Security performance tax**: x509 certificate verification and message encryption add hundreds of microseconds of latency to every request | Security design should be layered: encrypt the control plane (RPC/Config), make data-plane (Signal/StreamChannel) encryption optional |
| **XML Schema dependency**: OPC UA specifications use XML Schema to define types (although binary encoding is used at runtime) | OpenDIADS type definitions use FlatBuffers schema (.fbs files), which are more concise than XML Schema and usable at compile time |
| **Backward compatibility pressure**: Some deprecated security policies of OPC UA 1.00 (such as Basic128Rsa15) are still required to be supported | OpenDIADS starts from zero with no backward-compatibility baggage — define the current optimal security policy directly |

### 7.7 Summary: Key Reference Weights of OPC UA for OpenDIADS

| Reference area | Importance | Applicable phase | Key action |
|---------|--------|---------|---------|
| Address Space naming hierarchy → HAL naming system | P0 | Phase 1 | Design HAL component naming in the Objects/Component/Interface/Pin pattern |
| PubSub DataSetMessage → StreamChannel frame structure | P0 | Phase 1 | Borrow SeqNum+Timestamp+Values[] to design data frames |
| Method Call → RPC semantics | P0 | Phase 1 | Reference the error code system and parameter model of called methods |
| Type System → HAL type metadata | P1 | Phase 1 | Add engineering units and range metadata fields to Pin types |
| Security multi-layer model → HalQoS | P1 | Phase 2 | Reference OPC UA security policies for security_domain classification |
| Audit Event → debugging audit | P2 | Phase 2 | Audit records of RPC calls and Config changes |
| OPC UA over TSN → deterministic network | P3 | Phase 3+ | Reserve a TSN transport trait interface for amw |
| Companion Spec ecosystem → OpenDIADS industry extension | P3 | Phase 3+ | OpenDIADS can reference the industry information model definition mechanism of companion specs |

---

> **Document version**: 1.0 | **Written date**: 2026-07-13
> **Data sources**: OPC Foundation official specifications (Part 1-14), open62541 documentation, OPC UA 1.05 release notes, IEC 62541 standard, OPC Foundation marketing materials
> **Status**: Based on OPC UA 1.05 (2022) + companion specs and SDK status known as of 2026
> **(To be confirmed) annotations**: Some market share data and adoption rates are based on industry report estimates

---

### Supplementary Notes

#### About the "Protocol Debate" Between OPC UA and MQTT

The industrial IoT field has long had a "OPC UA vs MQTT" debate. In fact, this is a misunderstanding of the positioning of the two protocols — they are not competing but complementary:

- **OPC UA**: Standardized information model + secure Client/Server communication. Suitable for scenarios that need "data semantics" (not just values) and "security controllability" (who wrote what and when)
- **MQTT**: Lightweight publish/subscribe pipeline. Suitable for simple "sensor value → cloud" data flows that do not need semantic information

The PubSub MQTT mode after OPC UA 1.04 fuses the two — using OPC UA to define the information model (variable names, types, units) and MQTT as the transport pipeline (low-overhead publish/subscribe). This is exactly the mode OpenDIADS should adopt: the HAL defines the semantics of Signal/StreamChannel/RPC (similar to OPC UA's information modeling), and amw transport implements the underlying transport protocol (similar to OPC UA PubSub's MQTT/UADP transport selection).

#### About the Technical Evaluation of open62541

open62541 is currently the most active open-source OPC UA implementation (GitHub 2,500+ Stars, actively maintained). Its technical features:

- Pure C99 implementation (maximum cross-platform capability)
- Customizable memory model (static memory pool / dynamic allocation / custom allocator), suitable for embedded
- Supports Server + Client + PubSub
- Compiled Server library is about 200-300KB (depending on enabled features)
- Rust bindings exist but are not officially maintained (open62541-sys + community Rust wrappers)

If OpenDIADS needs to expose an OPC UA interface externally (integration with third-party systems), it can consider a FFI bridge via open62541 (similar to the C++ FFI bridge limited to non-RT threads in the D19 decision), running the OPC UA server in the I/O communication thread and exchanging data with the RT thread through Signal/StreamChannel.

#### Development Status of OPC UA over TSN (2026)

As of 2026, OPC UA over TSN has shown progress in the following industries:

- Controller manufacturers (B&R, Beckhoff, Siemens) have released hardware prototypes and firmware supporting OPC UA over TSN
- Laboratory environments and trade show demonstrations have shown deterministic controller-to-controller communication (< 100μs jitter)
- But large-scale production deployment is still in an early stage — the cost of TSN switches, configuration complexity and multi-vendor interoperability issues still require time to resolve
- OpenDIADS Phase 1-2 does not need to focus on OPC UA over TSN; it can reserve an amw_tsn transport trait when evaluated in Phase 3

#### OPC UA FX (Field eXchange) Initiative

The OPC Foundation launched the OPC UA FX (Field eXchange) initiative in 2023, aiming to extend OPC UA to field-level (Controller-to-Controller, C2C and Controller-to-Device, C2D) communication. This is the strategic direction of OPC UA extending downward from the "factory backbone network" to the "field device layer".

Core components of OPC UA FX:
- UAFX Connection Manager: Automatically establishes secure communication connections between controllers and between controllers and devices
- UAFX PubSub: TSN-based deterministic publish/subscribe, used for periodic data exchange between controllers
- UAFX Safety: Functional safety communication based on the OPC UA Safety specification (oriented to SIL2/SIL3 applications)
- UAFX Motion: Deterministic communication for motion control (sub-millisecond synchronization)

This means OPC UA will directly compete with traditional fieldbuses such as EtherCAT and PROFINET in the "real-time control" domain in the coming years. Long-term impact on OpenDIADS: if UAFX becomes mainstream, OpenDIADS's amw should consider reserving a UAFX transport trait interface.

#### The Best Position for OPC UA in the OpenDIADS Architecture

OPC UA should not be the "internal communication protocol" of the OpenDIADS HAL (internally use the lighter FlatBuffers + Zenoh), but rather the "external interoperability interface" of the HAL:

```
OpenDIADS Runtime
  ┌──────────────────────────┐
  │  RT thread (control logic)│
  │  Signal ← FlatBuffers →  │  internal: high-performance zero-copy communication
  │  StreamChannel ← Zenoh → │
  └──────────┬───────────────┘
             │
  ┌──────────▼───────────────┐
  │  OPC UA Gateway          │  external: standard industrial interoperability
  │  (UA Server on I/O thread)│
  │  Exposes: Address Space  │
  │  - Objects → component tree │
  │  - Variables → Pin values │
  │  - Methods → RPC endpoints │
  └──────────────────────────┘
```

Benefits of this design:
- Internal communication stays lightweight and high-performance (FlatBuffers + Zenoh)
- External systems access through standardized OPC UA interfaces (SCADA, MES, third-party systems)
- The OPC UA Gateway runs on a non-RT thread and does not affect the determinism of the control loop
- Consistent with the D19 multi-language strategy — the OPC UA Gateway can be implemented in C++ (via open62541), bridged to the Rust RT core through FFI

#### OPC UA Time-Series Data and OpenDIADS StreamChannel

OPC UA's Subscription and PubSub mechanisms provide quality-of-service guarantees for time-series data:
- Publishing Interval: The client can specify the data push interval (corresponds to the StreamChannel frame rate)
- Sampling Interval: The sampling rate of each MonitoredItem (corresponds to the Pin sampling period)
- Keep-Alive Count / Lifetime Count: Subscription lifecycle management (corresponds to the StreamChannel connection timeout and keep-alive mechanism)
- Queue Size: Buffer queue size (corresponds to the StreamChannel buffer capacity)

The design of OPC UA Subscription provides a directly referenceable template for the QoS parameters of OpenDIADS StreamChannel. OpenDIADS's HalQoS should borrow the three core parameters: Publishing/Sampling/Lifetime.

#### Evaluation of the Size and Complexity of the OPC UA Standard Library

As a "complete" industrial communication standard, OPC UA's specification documents are extremely large:
- Core specifications Part 1-14: over 1,500 pages
- Companion specifications: each Companion Spec adds 50-200 pages
- open62541 codebase: over 500,000 lines of C code
- node-opcua codebase: over 200,000 lines of TypeScript code

For OpenDIADS, this reinforces one key design principle: the OpenDIADS HAL should not attempt to implement the complete OPC UA protocol stack. The core of the HAL (Signal/StreamChannel/RPC + amw) should stay lightweight and focused, providing external interoperability through an optional OPC UA Gateway. Just as the Linux kernel stays minimal and modular, OPC UA's huge protocol stack should serve as an external module rather than an internal part of the HAL.

#### Final Recommendations for OpenDIADS

1. **Phase 1**: HAL internal communication uses FlatBuffers + Zenoh (lightweight, high-performance). Do not introduce an OPC UA dependency
2. **Phase 2**: Build an independent OPC UA Gateway module (based on open62541 FFI), exposing the Address Space interface on a non-RT thread
3. **Phase 2+**: Make the Gateway's Address Space automatically map the HAL's component topology (component.interface.pin → Objects/Component/Interface/Variable)
4. **Phase 3**: Evaluate whether native OPC UA PubSub support is needed (if the industrial 4.0 ecosystem requires OPC UA as a field-level communication protocol)
5. **Throughout**: Continuously monitor the development of OPC UA FX (Field eXchange); if it becomes an alternative to EtherCAT/PROFINET, reserve an amw_uafx transport trait for amw

#### Relationship Between OPC UA and MODACS/OpenDIADS History

The separation of OpenDIADS from MODACS (2026-07) requires complete de-MODACS-ification. As an industrial interoperability standard, OPC UA contains no MODACS-specific references and can be safely adopted by OpenDIADS as the external integration interface standard.

---

> This document is one of the OpenDIADS project technical reference document series.