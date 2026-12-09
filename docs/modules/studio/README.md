# Studio — Frozen (D119)

> Status: frozen. The IDE route is a vision, not a Phase-1 deliverable (D119 CLI-first).
> This directory holds the donor analysis; the one active takeaway is the `project.yaml`
> model, which already matches our F-4.

## Design documents

| File | What it covers |
|---|---|
| [`studio-analysis.md`](studio-analysis.md) | Donor Studio 4 domains; the `project.yaml` Cargo model (D114) |

## The one live takeaway

The donor's D114 ("Cargo model for IEC"): **folder = project**, thin `project.yaml`, one POU
per text file, plain text, Git-compliant. This is the same decision as our F-4, arrived at
independently. It is corroboration for our project entry model, not a new design.

## Why frozen

Theia / Electron IDE, plugin architecture, Device/Cell/Factory topology, and the HMI
designer are all either deprecated in the donor or deferred by D119 / D117.

## Dependencies

None. Studio is not on the Phase-1 dependency path.