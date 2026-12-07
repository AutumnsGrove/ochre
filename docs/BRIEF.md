# The brief

What Autumn hands over before a sitting. It is not optional, and it is not a suggestion box at the top of a prompt — it
is the input the whole run is built from.

Her own instruction, which is why this document exists:

> i think us giving good guidance like our framework drawing that i do, a list of what is needed, maybe a few lines of
> description abotu the world, all of that is very much needed as input before we get started with it.

Four parts, and a fifth that is shared.

## 1. The framework drawing

**Hers, and nobody else's.** A rough layout on an iPad with a pencil: boxes, paths, and words describing what each thing
is. She has been explicit that this is within her ability — *"i cant draw super complex details but ive got a drawing
app on my ipad and thge apple pencil, i could absolutely draw up a rough outline of things and put words in boxes"* —
and explicit that it is the starting point.

The drawing is **the skeleton**. The map room paints a skin over it and is not permitted to invent the structure, for a
concrete reason: a generated map is plausible and wrong, full of doors that lead nowhere, and every gate in
[`SPEC.md`](SPEC.md) § The gate that exists for maps exists to catch that.

### What the drawing needs to carry

It does not need to be good. It needs to be **legible**, which is a different skill:

- **A box for every space**, however vague, with a word in it.
- **Paths or arrows for connections**, so it is clear what connects to what.
- **Doors marked**, distinctly from walls. One symbol, used every time.
- **Entry and exit points marked**, because C7 checks reachability from them.
- **Anything with a level change marked** — a stair, a ramp — so elevation is navigation rather than a jump (Rig D96).
- **A legend**, if a symbol is used even twice. Four lines, drawn once, saves an argument later.
- **Orientation stated** — which way is north, and roughly what the player's default view covers.

It is saved as `layout.png` in the brief's folder. If it is redrawn, that is a new brief version and a new hash, and
that is fine — that is what forking is for.

## 2. The asset list

One row per thing needed. This is the scope of the project, and it is the single most useful document in the brief
because it is the thing the studio gets checked against.

`assets.md`:

```markdown
| id | kind | size | count | ground | notes |
|---|---|---|---|---|---|
| cart-01 | prop | 24×16 | 1 | road, dirt | a hand cart, one wheel visible, loaded |
| crate-wood | prop | 16×16 | 1 | road, dirt | |
| shopfront-bakery | building | 96×80 | 1 | road | from the sketch, north wall |
| amanda | character | 16×24 | 4 dir | road, dirt, floor | the two-body read matters, see C4 |
| seth | machine | 32×40 | 4 dir | road, dirt, floor | must read as a machine at thumbnail |
```

- **`kind`** — `prop`, `building`, `character`, `machine`, `ui`, `fx`.
- **`size`** — in pixels, at the game resolution. This is a hard constraint, not a hint; C2 measures it.
- **`ground`** — what it will sit on. Needed by C5, and the reason a sprite sitting on the wrong ground is a failure
  rather than a matter of taste.
- **`id`** — stable, lowercase, hyphenated. It is the filename and the manifest key.

Nothing vague is allowed in `notes`. "Make it look nice" is not a note. "One wheel visible, tilted, loaded with pipe" is.

## 3. The world lines

**A few lines of description about the world**, in her words, so the model is painting the same place in every sitting
rather than inventing a world per asset. Short is correct. Say what the place feels like, what it is made of, what
condition it is in, and what is wrong with it.

These lines are **hers**. An agent may quote them, organise them and add to a separate suggestions section; it may not
write them.

## 4. References

A `refs/` folder. Photographs, screenshots, colour studies, anything that shows rather than tells. Kept small, and each
one gets a line in `refs/README.md` saying what it is being used for, because an unreferenced reference is a mystery in
six weeks.

**Not allowed:** a specific living artist's work, or a game's art, used as a style to copy. Rig's reference set is a set
of *works studied*, not a set of things to imitate frame by frame.

## 5. The palette — shared, not per-brief

A brief does not contain a palette. The game has **one ramp**, shared by every asset, because Rig D92 makes the look a
split held together by a single palette and a single resolution. The ramp lives in [`../palettes/`](../palettes/).

**It has not been chosen yet.** Do not invent one. A palette is Autumn's decision, and the studio should be able to run
against a placeholder that is clearly labelled as one.

## The folder

```
briefs/
  valley-01/
    brief.md        # the world lines, hers
    assets.md       # the list
    layout.png      # her framework drawing
    refs/
      README.md     # what each reference is for
      *.png
```

A brief is **immutable once a sitting starts**, and it is hashed into the log. Changing it mid-run would make the log
describe a painting session that was painting something else. To change it, edit it, commit it, and start a **new**
sitting — or fork.

## What a brief is not

- **Not a prompt.** It is not tuned for the model, and it should not be. It is the truth about what is wanted; the
  persona is the part written for the model.
- **Not a wish list.** Every row is a commitment to an asset that will be gated, measured and either used or thrown
  away.
- **Not an agent's document.** The drawing, the assets and the world lines are hers. An agent may structure the table
  and check that it is complete; it may not decide what the game needs.
