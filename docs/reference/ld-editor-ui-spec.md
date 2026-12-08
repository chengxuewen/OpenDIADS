# LD Editor UI Layout + Operation Flow Specification (CODESYS / TwinCAT / TIA Portal)

> Source: CODESYS Ladder official documentation, TwinCAT 3 Infosys, TIA Portal V21 documentation, AutomationDirect, contactandcoil.com tutorials
> Date: 2026-08-05
> Purpose: Provide an executable interaction specification for the OpenDIADS LD editor React Flow topological refactor

---

## 1. Overall UI Layout

### 1.1 CODESYS Ladder (modern LD2 editor)

```
┌─────────────────────────────────────────────────────────────┐
│ Menu bar: File  Edit  View  Project  Build  Debug  Online   │
│ Tool bar: [Compile] [Online] [Breakpoint] [Search] [Zoom]   │
├──────────┬────────────────────────────────┬──────────────────┤
│          │                                │                  │
│ Declar.  │  Implementation area           │   ToolBox        │
│ (upper)  │   ┌───────────────────────┐    │   ┌────────────┐ │
│          │   │ Network 1  [Title]    │    │   │ Ladder     │ │
│ Variable │   │           [Comment]   │    │   │ Elements   │ │
│ declar.  │   │ ┃ ─┤ ├─┤ /├─( )─      │    │   │  Contact   │ │
│          │   │ ┃   branch...         │    │   │  Coil      │ │
│          │   ├───────────────────────┤    │   │  Block     │ │
│          │   │ Network 2  [Title]    │    │   │  Network   │ │
│          │   │ ┃ ─┤ ├─( )─           │    │   │  Branch    │ │
│          │   └───────────────────────┘    │   ├────────────┤ │
│          │                                │   │ Operators  │ │
│          │   Bottom-right tool bar:      │   │  AND/OR/...│ │
│          │   [Select][Move][Magnifier][Zoom]│ ├────────────┤ │
│          │                                │   │ FBs        │ │
│          │                                │   │  TON/CTU/..│ │
│          │                                │   └────────────┘ │
├──────────┴────────────────────────────────┴──────────────────┤
│ Message window / error list                                  │
└─────────────────────────────────────────────────────────────┘
```

**Key characteristics:**
- ToolBox is on the **right** by default (shared with FBD/CFC/SFC)
- Networks (rungs) are stacked vertically as a **list** (not a grid), one network per row
- Each network has a **number area** on its left (Network 1, 2, 3...), with a rectangle insertion mark beside the number
- The bottom-right corner of the edit area has a **floating tool bar** (select/move/magnifier/zoom)

### 1.2 TwinCAT 3 Ladder

```
┌─────────────────────────────────────────────────────────────┐
│ Menu bar: TwinCAT  PLC  Build  Debug  Online  View  Tools    │
│ Tool bar: [Compile] [Online] [Run] [Stop]                    │
├──────────┬────────────────────────────────┬──────────────────┤
│ Solution │                                │                  │
│ Explorer │   Editor window                │   Toolbox        │
│          │   ┌───────────────────────┐    │   ┌────────────┐ │
│ (device  │   │ Declaration Part (up) │    │   │ LD Elements│ │
│  tree)   │   ├───────────────────────┤    │   │  Contact   │ │
│          │   │ Implementation Part   │    │   │  Coil      │ │
│          │   │ ┌───────────────────┐ │    │   │  Box       │ │
│          │   │ │ Network 1         │ │    │   │  Network   │ │
│          │   │ │ ┃ ─┤ ├─( )─      │ │    │   ├────────────┤ │
│          │   │ ├───────────────────┤ │    │   │ Operators  │ │
│          │   │ │ Network 2         │ │    │   │ Functions  │ │
│          │   │ └───────────────────┘ │    │   │ FBs        │ │
│          │   └───────────────────────┘    │   └────────────┘ │
├──────────┴────────────────────────────────┤                  │
│ Output / Error List / Properties          │                  │
└───────────────────────────────────────────┴──────────────────┘
```

**Key characteristics:**
- Shares the same engine as CODESYS (TwinCAT is built on the CODESYS kernel)
- Toolbox is on the **right** by default
- Supports both a pure LD editor and a mixed LD/FBD editor
- The pure LD editor has **no explicit branch elements** -- branches are created implicitly by dragging element positions

### 1.3 TIA Portal LAD

```
┌─────────────────────────────────────────────────────────────┐
│ Menu bar: Project  Edit  View  Compile  Online  Options      │
│ Tool bar: [Compile] [Online] [Download] [Monitor]            │
├──────────┬──────────────────────────────────────────────────┤
│ Proj.tree│   Instruction tree            Editor area         │
│          │   ┌──────────────┐   ┌───────────────────────┐  │
│ PLC      │   │ Bit Logic    │   │ Declaration (upper)   │  │
│ ├─Blocks │   │ ├─ -\|\|-    │   ├───────────────────────┤  │
│ │ ├─OB1  │   │ ├─ -\|/\|-  │   │ Network 1: [Comment]  │  │
│ │ ├─FC1  │   │ ├─ -( )-    │   │ L ┃─\|\|─\|/\|─( )─R  │  │
│ │ └─FB1  │   │ ├─ -(S)-    │   ├───────────────────────┤  │
│ ├─Tags   │   │ └─ -(R)-    │   │ Network 2: [Comment]  │  │
│ └─Types  │   ├──────────────┤   │ L ┃─\|\|─( )─R        │  │
│          │   │ General      │   └───────────────────────┘  │
│          │   │ ├─Open Branch│                               │
│          │   │ ├─Close Branch│                              │
│          │   │ ├─Empty Box  │                               │
│          │   │ ├─Insert Net │                               │
│          │   │ └─Insert Input│                              │
│          │   ├──────────────┤                               │
│          │   │ Timer/Cnt    │                               │
│          │   │ Math/Move    │                               │
│          │   └──────────────┘                               │
└──────────┴──────────────────────────────────────────────────┘
```

**Key characteristics:**
- The instruction tree is on the **left** (below the Project tree or as a separate panel), not on the right
- The editor area contains a **declaration part (top) + network part (bottom)**
- Each network has a **comment row** (network title and comment merged into one)
- The left and right **power rails** are visible boundaries
- **Compact/Wide** spacing settings affect the vertical distance between elements

---

## 2. Network Row (Rung) Visual Structure

### 2.1 CODESYS

```
┌───────────────────────────────────────────────────────────────┐
│ Network 1    ← number (left margin, click to select whole net)│
│ Title line: "Motor Start Circuit"  ← double-click to edit     │
│ Comment line: "Start motor when sensor active"  ← dbl-click   │
│ Jump label: "LABEL_1"  ← double-click to edit (optional)      │
├───────────────────────────────────────────────────────────────┤
│                                                               │
│  ┃━━━━┤ ├━━━━┤ /├━━━━━━━━( )━━━━━┤                          │ ↑
│  ↑    ↑      ↑                    ↑                           │ element
│  left bus NO contact NC contact  coil                         │ area
│  (bus bar)                                                    │ (config-
│  ┃━━━━━━━━━━━┤ ├━━━━━━━━━━━━━━━━( )━━━━━┤                    │  urable
│      ↑ branch start (triangle mark)    ↑ branch end           │  height)
│                                                               │ ↓
├───────────────────────────────────────────────────────────────┤
│ [separator line: can be hidden in options]                    │
└───────────────────────────────────────────────────────────────┘
```

**Layout proportions (approximate):**
- Title line + comment line + jump label: about 20-30% of height (configurable show/hide)
- Element area: about 60-70% of height (auto-expands with element count)
- Separator line: about 10% of height (hideable)

**Option configuration (Ladder editor options):**
- `Show network title`: show/hide the title line
- `Show network comment`: show/hide the comment line
- `Show separator`: separator line between networks
- `Show addresses`: show variable addresses
- `Line breaks`: line breaking inside a network

### 2.2 TwinCAT

Essentially the same as CODESYS (same engine), with extra options:
- `Show box icon`: show an icon inside the Box element
- `Show network title`: same as CODESYS

### 2.3 TIA Portal

```
┌───────────────────────────────────────────────────────────────┐
│ Network 1: "Motor Start Circuit"  ← comment row (title+comment)│
├───────────────────────────────────────────────────────────────┤
│                                                               │
│  L ┃━━━━┤ ├━━━━┤ /├━━━━━━━━( )━━━━━━━━━━R                    │
│  ↑                ↑                    ↑                      │
│  left rail      NO/NC contacts        coil→right rail         │
│  (Left Rail)                          (Right Rail)            │
│                                                               │
│  L ┃━━━━━━━━━┤ ├━━━━━━━━━━━━━━━━━━( )━━━R                    │
│         ↑ branch open point (Open Branch)                     │
└───────────────────────────────────────────────────────────────┘
```

**Key differences:**
- The comment area in TIA Portal is a **single line** (title + comment merged), not CODESYS's three lines
- Shows the **left/right power rails** (Left/Right Power Rail) as visual boundaries
- Compact/Wide setting: controls the **vertical spacing** between elements (looser in Wide mode)

---

## 3. Insertion Point Marker Visual Specification

### 3.1 CODESYS / TwinCAT (identical)

| Marker shape | Color | Position | Meaning |
|---------|------|------|------|
| **Square** | Gray background, hover→green | **Inside** an existing element | **Replace**: the new element replaces the element at that position |
| **Rhombus/Diamond** | Gray, hover→green | **Above** the connection line | **Insert**: insert a new element at that connection line position (horizontal insert) |
| **Triangle-down (Triangle ▼)** | Gray, hover→green | **Above** the contact | **Parallel above**: open a new branch above that contact/element |
| **Triangle-up (Triangle ▲)** | Gray, hover→green | **Below** the contact | **Parallel below**: open a new branch below that contact/element |
| **Arrow (Arrow →)** | Gray, hover→green | Network **number area** | **New network**: insert a new network above that position |

**Interaction details:**
- Default color: **gray** (position markers are shown during dragging)
- Hover state: **green** (highlighted while the mouse rests, meaning "can release")
- The mouse pointer changes to a **+ (plus sign)** symbol
- Selected area (element already placed): **red** highlight + red outline

**Drag behavior:**
1. Drag an element out of the ToolBox → all available insertion points appear at once (gray markers)
2. Move the mouse over a marker → that marker turns green + the mouse becomes a +
3. Release the mouse → the element is inserted at that position

### 3.2 TIA Portal

TIA Portal **does not use** a gray diamond/triangle insertion marker system.

**Alternative mechanism:**
- After selecting an instruction, **click** the target position in the network (no dragging)
- Or **drag** from the instruction tree onto a blank spot in the network / onto an existing element
- Branches are created explicitly with the **Open Branch** / **Close Branch** instructions
- No topological insertion point markers -- the position is determined by the target element type

---

## 4. Placement Operation Flow

### 4.1 CODESYS / TwinCAT: drag-and-drop placement

```
Operation flow:
1. Select an element in the ToolBox (e.g. Contact)
2. Hold the left mouse button and drag out
3. Drag over the network → all available insertion points appear as gray markers
4. Move the mouse onto the target marker → the marker turns green + the mouse becomes a +
5. Release the mouse → the element is inserted

Placement modes:
┌────────────────────────────────────────────────────────┐
│ a) Horizontal insert (diamond marker)                  │
│    Existing: ┃━┤A├━┤B├━( )━                            │
│    Release on the diamond between A and B → ┃━┤A├━┤NEW├━┤B├━( )━ │
│                                                        │
│ b) Replace (square marker)                              │
│    Release on the square marker of B → ┃━┤A├━┤NEW├━( )━ │
│                                                        │
│ c) Parallel above (up-triangle marker)                  │
│    Release on the up-triangle of A → create new parallel branch above A │
│                                                        │
│ d) Parallel below (down-triangle marker)                │
│    Release on the down-triangle of A → create new parallel branch below A │
│                                                        │
│ e) New network (arrow marker)                           │
│    Drag to the arrow marker in the number area → insert new empty network above │
└────────────────────────────────────────────────────────┘
```

**Note: CODESYS Ladder (LD2) does not support menu/keyboard placement** -- dragging is mandatory.
Older FBD/LD/IL editors supported menu commands (Insert Contact / Insert Coil / ...).

### 4.2 TIA Portal: drag-and-drop + shortcut keys

**Method A: drag-and-drop**
1. Expand the instruction tree → Bit Logic Operations
2. Drag NO Contact to the target position in the network
3. Release → the contact is inserted (the position is determined by the nearest connection line)

**Method B: shortcut keys (key difference)**
```
F3    → insert normally-open contact at cursor position (NO Contact)
F4    → insert normally-closed contact at cursor position (NC Contact)
F5    → insert horizontal line at cursor position (connection line)
F6    → insert vertical line at cursor position (branch line)
F7    → insert coil (Coil)
F8    → insert empty box (Empty Box) -- the instruction is auto-matched after entering a name
Insert → general insertion command
```

**Placement rules:**
- All networks **must end with a coil or a Box**
- Contacts may only be in the **left logic area**, coils only in the **right output area**
- Coils are allowed only on branches drawn directly from a power rail

### 4.3 Operation flow comparison

| Operation | CODESYS LD2 | TwinCAT LD | TIA Portal LAD |
|------|-------------|------------|----------------|
| Place contact | Drag to diamond marker | Drag to diamond marker | F3/F4 or drag |
| Place coil | Drag to diamond marker | Drag to diamond marker | F7 or drag |
| Place FB | Drag to diamond marker | Drag to diamond marker | Enter name after F8 |
| Replace element | Drag to square marker | Drag to square marker | Drag to overwrite |
| New network | Drag Network to arrow marker | Drag Network to arrow marker | Insert or menu |
| Place branch | Drag to triangle marker | Drag to triangle marker | Open Branch instruction |

---

## 5. Branch Creation Flow

### 5.1 CODESYS Ladder (LD2) -- topological drag model

**Create an open branch (parallel contact):**
```
Steps:
1. Existing network: ┃━┤A├━┤B├━( )━
2. Drag new contact C out of the ToolBox
3. Drag to the ▼ (down-triangle) marker of contact A
4. Release → create an open branch:

   ┃━┤A├━━━━━━( )━
    ┃━┤C├━━━━━━/

Note: the branch automatically extends to the end of the network (open)
```

**Close a branch (create an OR construct):**
```
Steps:
1. Existing open branch:
   ┃━┤A├━━━━━━( )━
    ┃━┤C├━━━━━━/

2. Select the two branch lines (the line segments after contacts A and C)
   - Multi-select: Ctrl+click or drag-select
   - Selected line segments are shown as a small red square

3. Right-click → "Close Parallel Branch"

4. Result (closed branch, OR construct):
   ┃━┤A├━┓
    ┃━┤C├━╋━( )━
            ↑ close point (single vertical line = OR)
```

**SCE mode (Short Circuit Evaluation):**
- A closed branch defaults to OR mode (single vertical line)
- Right-click the vertical line → "Toggle Parallel Mode" → switch to SCE (double vertical line)
- SCE means: if the bypass condition is TRUE, skip the FB call

**Reopen a closed branch:**
```
Method 1: select one branch → drag the selection box to another branch
Method 2: select any branch → right-click → "Open Parallel Branch"
Note: with multiple parallel branches, Open opens all branches at once
```

### 5.2 TwinCAT LD -- position-implicit branch

**Same as CODESYS Ladder** (same engine). Differences:
- The TwinCAT pure LD editor has **no explicit Branch element**
- Branches are created entirely implicitly through **dragged element positions**
- The LD/FBD mixed editor supports explicit Branch elements

**Create a parallel branch:**
```
1. Existing: ┃━┤A├━( )━
2. Drag out contact B → drag to the ▼ marker of A → release
3. Automatically created:
   ┃━┤A├━━━( )━
    ┃━┤B├━━━/
```

**Close a branch (OR construct):**
```
1. Select the two branches (the line segments after the contacts)
2. Right-click → "Close parallel branch"
3. Result:
   ┃━┤A├━┓
    ┃━┤B├━╋━( )━
```

**Output branch restrictions:**
- Output branches can be created to the right of a coil
- An output branch **may hold only a coil or an FB**, never a contact
- Hover over the top of an existing coil/Box → a placement indicator appears → click → create a new output branch below

### 5.3 TIA Portal -- explicit Branch instruction

**Create a parallel branch (explicit instruction model):**
```
Steps:
1. Existing network: L ┃━┤A├━┤B├━( )━R
2. Open the instruction tree → General → Open Branch
3. Drag "Open Branch" to the position after contact A
4. Place contacts C and D in the new branch
5. Drag "Close Branch" to the position after contact B
6. Result:
   L ┃━┤A├━┓━┤B├━( )━R
          ┃━┤C├━┤D├━┛
```

**Branch rules:**
- Parallel branches **open downward and merge upward**
- Branches may be inserted only **after** an existing LAD element
- A branch may connect directly to a power rail (full parallel)
- Coils are allowed only on branches drawn directly from a power rail
- Nesting depth is recommended ≤3 levels (use SCL instead beyond that)
- Delete a branch: delete all elements in the branch → the branch is removed automatically

**Keyboard operations:**
```
Ctrl + 1  → insert NO contact
Ctrl + 2  → insert NC contact
Ctrl + 3  → insert coil
Ctrl + 4  → insert timer
Ctrl + 5  → insert counter
Insert    → general insertion
Delete    → delete selected element
```

---

## 6. Delete / Move / Modify Operations

### 6.1 CODESYS / TwinCAT

| Operation | Method | Description |
|------|------|------|
| **Delete a single element** | Select (red highlight) → Delete key | Or right-click menu Delete |
| **Delete a branch** | First delete all elements in the branch → then delete the branch marker (small square) | A non-empty branch cannot be deleted directly |
| **Move an element** | Select (red highlight) → drag to a new insertion point (square marker) | Available target positions are shown while dragging |
| **Replace an element** | Drag a new element onto an existing element → release when the existing element turns green | Seamless replacement, connections preserved |
| **Rename a variable** | Double-click `???` or the variable name on the element → enter a new name | Supports Input Assistant |
| **Modify a modifier** | Select a pin → right-click → Negate / Set/Reset / Edge Detection | The modifier is shown beside the element symbol |
| **Outcomment a network** | Select the whole network → right-click → "Outcommented" | The network turns gray + italic and does not participate in execution |
| **Edit title/comment** | Double-click lines 1/2/3 at the top-left of the network | Respectively title, comment, jump label |

### 6.2 TIA Portal

| Operation | Method | Description |
|------|------|------|
| **Delete a single element** | Select → Delete key | Or Edit → Delete |
| **Delete a branch** | Delete all elements in the branch → the branch disappears automatically | No explicit branch container to delete |
| **Move an element** | Drag to a new position | TIA re-routes the connections automatically |
| **Copy an element** | Ctrl+C → Ctrl+V | Cross-network copy supported |
| **Undo** | Ctrl+Z | Multi-step undo supported |
| **Comment** | Ctrl+/ | Comment/uncomment the selected logic |
| **Edit a network comment** | Click the network comment row → type directly | Single-line merged comment |

---

## 7. Shortcut Key Summary

### 7.1 CODESYS Ladder

| Shortcut | Function |
|--------|------|
| Delete | Delete the selected element |
| Ctrl+Z | Undo |
| Ctrl+Y | Redo |
| Ctrl+C/V/X | Copy/paste/cut |
| Tab | Jump to the next editable field |
| Shift+Tab | Jump to the previous editable field |
| Enter | Open the edit box of the selected field |
| Ctrl+Home | Jump to the start of the document (first network) |
| Ctrl+End | Jump to the end of the document (last network) |
| Right-click menu | All modify commands (Negate/Set/Reset/Edge/Branch) |

**Note: CODESYS Ladder (LD2) has no F3/F4/F5 function-key quick placement.** All placement must be done by dragging.

### 7.2 TwinCAT LD

Same as CODESYS (same engine). Additional:
| Shortcut | Function |
|--------|------|
| `/` | Toggle the selected contact between NO/NC (quick inversion) |

### 7.3 TIA Portal LAD

| Shortcut | Function |
|--------|------|
| F3 | Insert normally-open contact (NO Contact) |
| F4 | Insert normally-closed contact (NC Contact) |
| F5 | Insert horizontal line |
| F6 | Insert vertical line |
| F7 | Insert coil |
| F8 | Insert empty box (Empty Box) |
| Insert | General insertion command |
| Delete | Delete the selected element |
| Ctrl+Z | Undo |
| Ctrl+C/V/X | Copy/paste/cut |
| Ctrl+F | Find |
| Ctrl+H | Replace |
| Ctrl+B | Compile the current block |
| Ctrl+Shift+B | Compile all |
| Ctrl+F8 | Online change (download to PLC) |
| Ctrl+1 | LAD: insert NO contact (some versions) |
| Ctrl+2 | LAD: insert NC contact (some versions) |
| Ctrl+3 | LAD: insert coil (some versions) |

### 7.4 AutomationDirect (reference: standard LD shortcut key pattern)

| Shortcut | Function |
|--------|------|
| Esc | Return from tool mode to select mode |
| F3 | Insert NO contact |
| F4 | Insert NC contact |
| Shift+F1 | Insert rising-edge contact |
| Shift+F2 | Insert falling-edge contact |
| F5 | Insert horizontal line |
| F6 | Insert vertical line |
| Shift+F3 | Insert Set (latch) coil |
| Shift+F4 | Insert Reset (unlatch) coil |
| Shift+F5 | Insert rising-edge coil |
| Shift+F6 | Insert falling-edge coil |

---

## 8. Key Design Difference Summary

| Dimension | CODESYS Ladder | TwinCAT LD | TIA Portal LAD |
|------|---------------|------------|----------------|
| **Placement model** | Drag to insertion point marker | Drag to insertion point marker | Drag + shortcut keys F3-F8 |
| **Insertion point markers** | Diamond/triangle/square/arrow | Diamond/triangle/square/arrow | None (position determined implicitly) |
| **Branch model** | Topological drag (triangle marker) | Topological drag (triangle marker) | Explicit Open/Close Branch instruction |
| **Closed branch** | Select two line segments → Close | Select two line segments → Close | Automatic (Close Branch instruction) |
| **Toolbox position** | Right side | Right side | Left side (instruction tree) |
| **Network comment** | 3 lines (title/comment/jump label) | 3 lines (title/comment/jump label) | 1 line (merged) |
| **Power rail** | Left power rail visible | Left power rail visible | Both left and right power rails visible |
| **Spacing settings** | Configured through options | Configured through options | Compact/Wide mode toggle |
| **Replace** | Drag to overwrite (green highlight) | Drag to overwrite (green highlight) | Drag to overwrite or delete+insert |

---

## 9. Source URLs

| Source | URL |
|------|-----|
| CODESYS Ladder Overview | https://content.helpme-codesys.com/en/CODESYS%20Ladder/_ld_overview.html |
| CODESYS Programming in LD Editor | https://content.helpme-codesys.com/en/CODESYS%20Ladder/_ld_programming_in_ld_editor.html |
| CODESYS Branch | https://content.helpme-codesys.com/en/CODESYS%20Ladder/_ld_branch.html |
| CODESYS Common Graphical Editors | https://content.helpme-codesys.com/en/CODESYS%20Development%20System/_cds_common_functionalities_in_grafic_editors.html |
| CODESYS Closed Branch | https://content.helpme-codesys.com/en/CODESYS%20LD%20FBD/_cds_ld_element_closed_branch.html |
| CODESYS Insert Network | https://content.helpme-codesys.com/en/CODESYS%20Ladder/_ld_cmd_insert_network.html |
| TwinCAT Ladder Editor | https://infosys.beckhoff.com/content/1033/tc3_plc_intro/14585737227.html |
| TwinCAT Programming in LD | https://infosys.beckhoff.com/content/1033/tc3_plc_intro/14585739915.html |
| TwinCAT Common Graphical Editors | https://infosys.beckhoff.com/content/1033/tc3_plc_intro/2528216459.html |
| TwinCAT LD Options | https://infosys.beckhoff.com/content/1033/tc3_userinterface/14585828235.html |
| TwinCAT LD Branch Limits | https://industrialmonitordirect.com/blogs/knowledgebase/configuring-twincat-3-ladder-editor-branch-limits-and-workarounds |
| TwinCAT Tutorial (contactandcoil) | https://www.contactandcoil.com/twincat-3-tutorial/ladder-logic-editor/ |
| TIA Portal Keyboard Shortcuts | https://docs.tia.siemens.cloud/r/en-us/v21/program-editor/using-the-keyboard-in-the-program-editor |
| TIA Portal LAD Rules | https://docs.tia.siemens.cloud/r/en-us/v21/creating-lad-programs/branches-in-lad/rules-for-branches-in-lad |
| TIA Portal Branch Insertion | https://docs.tia.siemens.cloud/r/en-us/v21/creating-lad-programs/branches-in-lad/inserting-branches-into-the-lad-network |
| TIA Portal LAD Settings | https://docs.tia.siemens.cloud/r/en-us/v21/creating-lad-programs/settings-for-lad/overview-of-the-settings-for-lad |
| TIA Portal Keyboard Guide | https://industrialmonitordirect.com/blogs/knowledgebase/siemens-tia-portal-keyboard-shortcuts-complete-reference |
| TIA Portal Basic Instructions | https://t-ia-connect.com/en/tia-portal-basic-instructions |
| AutomationDirect LD Shortcuts | https://cdn.automationdirect.com/static/helpfiles/ls_plc/Content/C_ProcedureTopics/LP307-1.htm |
| CODESYS Forge Branch Discussion | https://forge.codesys.com/forge/talk/Engineering/thread/3053f3e5fc/ |