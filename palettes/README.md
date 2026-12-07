# Palettes

**There is no palette here yet, and an agent must not invent one.**

Rig settled on 2026-12-07 that the look is one split held together by a single palette and a single resolution (Rig
D92, D94), in a static dusk with no day cycle (Rig D69). Which colours those are is Autumn's decision and has not been
made.

## What a palette is, here

A named ramp. Every colour on every canvas is one of these names, which is why the tool arguments take a name and never
a hex value: a painter that can write `#4a3b2a` has left the palette, and the palette is the thing making thirty
separate assets look like one place.

```jsonc
{
  "name": "place-holder",        // not "valley", not "dusk" - it is a placeholder
  "status": "PLACEHOLDER",
  "colours": [
    // name, hex, and a luminance ordering the gate can use for contrast checks
    { "name": "iron_dark",  "hex": "#1a1a1c", "l": 0.10 },
    { "name": "iron_mid",   "hex": "#3d3d42", "l": 0.24 }
  ]
}
```

Requirements, whenever it is chosen:

- **A single ramp for the whole game.** Not one per environment.
- **Ordered by luminance**, so C5's contrast check is arithmetic rather than judgement.
- **Small.** Rig's art reference earns its look from a limited set of colours and a lot of care, not from range.
- **Dusk.** Rig D69. Dim sky, low ambient, so that a light coming on has something to lift.

## Until then

A sitting may run against a palette whose `status` is not `"final"`. The manifest records the palette name and version,
so an asset painted against a placeholder is identifiable as one and can be regraded once the real ramp exists —
`grade` in the map room and a re-run in the sprite room.

This is the one place where painting against a stand-in is acceptable, and it is acceptable only because it is
recorded.
