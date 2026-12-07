# Assets

Finished assets live here, one folder each, small enough to commit.

```
assets/
  cart-01/
    cart-01.png          # the asset
    manifest.json        # provenance, and the numbers the gate measured
    log.jsonl            # optional: the sitting's log, if small and worth keeping
```

Marketing them here is how a sprite from the sprite room becomes available to the map room: `compose` and her drag both
look in this folder, and a missing manifest is a gate failure (C9).

## The manifest

Written by `publish`, checked by the gate, and never hand-edited.

```jsonc
{
  "id": "cart-01",
  "kind": "prop",
  "w": 24, "h": 16,
  "palette": "place-holder",
  "palette_version": 1,
  "ground": ["road", "dirt"],       // what it will sit on; C5 measures against this
  "scale": 4,                        // the integer factor the game will draw it at
  "sitting": "2026-12-08-a",
  "persona": "sprite-painter",
  "persona_hash": "…",
  "brief": "valley-01",
  "brief_hash": "…",
  "model": "…",
  "date": "2026-12-08",
  "checks": { "C1": true, "C2": true, "C3": 0.04, "C4": true, "C5": 0.31, "C9": true }
}
```

An asset with a failing check may be committed — abandoned work is evidence, and `RULES.md` rule 6 says a gate that
passes is not proof. It may not be **used**, and the manifest is how anyone finds out why.
