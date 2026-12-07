# Plan

The order to build this in. Each milestone is finished when its **acceptance** is demonstrated, not when the code
exists. Milestone 0 has no model in it and must not be skipped — everything after it is built on whether it is right.

Rig's warning applies with force here: **do not claim something works because it compiles or because it runs.** Drive
it, attach the log, look at the picture.

---

## 0. The loop, with a painter that is a script

**Deliverable.** A Rust binary that takes a sitting definition and a **scripted painter** — a fake model that emits tool
calls from a file — and runs the loop: build a prompt string, step, mutate the canvas, append to the log, drain the
queue, run the gate, end.

No network. No tokens. No model. No web surface.

**Why first.** The loop, the log and the undo are the parts that are hard to fix later and impossible to test through a
model. A model makes every failure ambiguous: was that the prompt, the harness, or the art?

**Acceptance — all four, shown with output:**

1. **Determinism.** Run the same scripted sitting twice. Canvas hashes match.
2. **Replay.** Replay from the log alone. Canvas hash matches the live run.
3. **Undo.** A script containing an `undo` replays to a canvas identical to the state of the run immediately before the
   undone op. A second consecutive `undo` is refused, logged, and does not fire.
4. **The gate bites.** Feed it a deliberately broken asset — one off-palette pixel, one door in the paint with no
   walkable cell behind it — and confirm it fails with the right check id.

**Do not** add a model, a web page, or a database here. Files are enough.

---

## 1. The sprite room, for real

**Deliverable.** Every tool in [`ROOMS.md`](ROOMS.md) § Room one except `search`, implemented against a real canvas type.
`look` returns a real image at 1:1 and at game scale. `publish` writes a manifest. Checks C1–C5 and C9 implemented.

**Acceptance.**

- A hand-written script paints a recognisable **16×16 crate** and passes the gate. Start with a crate, not a cart — the
  simplest thing that can be right or wrong.
- The same for a **24×16 cart** with one wheel visible, which is a silhouette problem rather than a colour problem.
- `look`'s game-scale image is legible, and the thumbnails are small enough to judge (C3 and C4 depend on it).
- A published asset appears in `assets/` with a manifest whose provenance fields are all filled.

**Do not** wire a model yet. If a scripted painter cannot make a crate, a model will not either, and the tools are the
reason.

---

## 2. A model, one sitting, one asset

**Deliverable.** One model provider. Deepseek v4.1 flash through the opencode go subscription is the intended default
(K7); a Claude run happens once, as a quality baseline, before the cheap path is settled on.

**Acceptance.**

- One sitting paints one asset from one brief, unassisted, and the gate decides whether it worked.
- The log is readable by a human afterwards: what it looked at, what it changed, what failed.
- Autumn's judgement on that asset is recorded in this repo — her words, not a summary.
- Cost per sitting is recorded, in money, in the log or beside it. `K7` is a budget decision and needs a real number.

**Do not** tune the persona before there is an asset to tune it against.

---

## 3. The steering surface

**Deliverable.** A small web page: the canvas at game scale, the last screens of the log, the gate failures, and a note
box. Notes go into the queue (K4, [`SPEC.md`](SPEC.md) § The steering queue).

**Acceptance.**

- A note dropped mid-sitting shows in the log as consumed at a named step, and the next step visibly differs.
- Dropping a note does not pause the run, and does not slow it to a crawl.
- A note dropped after the sitting ends is held for the next one rather than lost.

---

## 4. Batch

**Deliverable.** Given a list of asset ids from one brief, run a sitting each, in sequence, unattended, over hours.
Stops a repeated failure rather than grinding on it. Writes a summary.

**Acceptance.**

- An overnight run of five assets produces five logs, five manifests, and a pass/fail summary.
- One deliberate failure does not stop the rest.
- The clock and the money spent are both reported.
- Nothing needs her laptop open. (Real deployment may be milestone 6; a local run with the lid shut is enough here.)

---

## 5. The map room

**Deliverable.** Layout ingestion from her `layout.png`, the mask, `brush`, `wash`, `dither`, `compose`, `grade`, and
checks C6, C7, C8, C10. `render` stays off.

**Acceptance.**

- One small map — a yard, not a valley — passes C6 and C7, and *she* agrees it is the place in her sketch.
- A sprite published in milestone 1 is composed onto it, and one is dragged on by hand and appears in the log as her op.
- C10's orphan-detail report names at least one real instance in a deliberately wrong layout. If it never fires on a
  place that is wrong, it is not working.

**Do not** attempt the map room with the crafts from milestone 1 alone; it needs the batch loop to iterate a canvas this
size.

---

## 6. Deploy

**Deliverable.** The binary on the homelab, as a service, with the web surface reachable on the tailnet and backups
running. See [`DEPLOY.md`](DEPLOY.md).

**Acceptance.**

- It survives a reboot and comes back without help.
- A hung process is caught and restarted rather than sitting there (the watchdog shape described in `DEPLOY.md`).
- A sitting completes while her laptop is shut and she is asleep.
- The disk does not grow without bound, and the irreplaceable part — the logs — is backed up.

---

## Definition of done, for every milestone

- Committed, in small commits, to `main`.
- `RULES.md` honoured: the log replays, nothing computes the result, the gate was not relaxed.
- The tree is clean.
- What was learned is written down here or in [`DECISIONS.md`](DECISIONS.md) — including what was wrong.
