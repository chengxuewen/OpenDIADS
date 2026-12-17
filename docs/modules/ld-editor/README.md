# LD Editor — frozen (reference D119)

> Ruling sync (D227-D251): D243 scopes this ported page as non-normative donor reference;
> D48 rules the Studio/Theia route for P2+ while P1 stays CLI-first (D119 references); D231
> keeps v1 prototype reference and v2 sole mainline; no implementation change here.

> Status: reference ported, frozen with the Studio route (D119). Reference only.

## Documents

| File | Source | What it covers |
|---|---|---|
| [`gap-analysis.md`](gap-analysis.md) | reference `ld-editor/gap-analysis.md` | LD editor vs four commercial PLC IDEs; gap matrix and priority plan |

Full translation of the reference analysis doc (brand normalised to OpenDIADS).

## Why frozen

The LD editor is a Studio-side component. D119 froze the IDE route in favour of the CLI-first
form. The one durable takeaway is the `LdGraph -> LD text -> Rust compiler -> HalProgram`
pipeline, which matches our own lowering shape.

## Dependencies

None. Not on the Phase-1 dependency path.