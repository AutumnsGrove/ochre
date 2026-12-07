# Rules

The standing rules for this project, in the order they were set. Not style preferences — how this thing is built.
Several are inherited from Rig, where they were learned expensively.

## 1. Commit often. Very often.

Including while planning, including while reading. A document written, a decision recorded, a tool's signature
changed, a milestone finished — each is a commit.

- One commit, one idea. If the subject line needs "and", split it.
- Commit before stopping. The tree is clean at the end of every session.
- Never rewrite or squash planning history to make it tidier.

The history of what was rejected and when is the most valuable artefact early on, and it is the only one that cannot
be reconstructed.

## 2. The log must replay exactly.

This is the one invariant. Replaying a sitting's log rebuilds the same canvas, pixel for pixel, including the effects
of any undo. If a change breaks exact replay, the change is wrong — not the expectation.

Everything else in the spec may be revised. This does not.

## 3. Every mutation is an event, including the refusals.

A tool call, an undo, a refused undo, a steering note consumed, a check that failed, a fork — all of them go in the
log, in order. The log records what happened. It does not pretend things did not happen.

## 4. No tool computes the result.

From stillwet's principles, which are the reason any of this works: tools give **physics and constraints, not answers**.
A tool that computes the answer takes the decision away from the painter and puts a machine's perfection into the
picture, and that is exactly the "digital" look this project exists to avoid.

Concretely: no `autopalette`, no `cleanup`, no `beautify`, no `generate_asset`. If a tool would let a model skip
looking, it is the wrong tool.

## 5. There is no one-shot button.

The whole point of the sitting is that a picture is the sum of decisions made while looking at it. A batch mode
(milestone 4) runs many sittings; it does not skip them.

## 6. The gate is arithmetic, and it is not an opinion.

Checks measure things: is every pixel in the palette, is the door walkable, does the silhouette survive at a quarter
size. A check may not be "does it look good". When a check is wrong, it is changed deliberately and the change is
recorded — it is never quietly relaxed to let an asset through.

The corollary, learned in Rig's texture work: **a gate that passes is not evidence. Only a repeated or composited
result is evidence.** Mirroring a tile scores a perfect seam and looks like a hippie carpet. Every check must be
demonstrated on real output before it is trusted.

## 7. Never claim it works because it compiles or because it runs.

Drive the thing. Run a real sitting, attach the log, look at the picture. Announce and bound any long-running process
instead of leaving a window or a job on her desktop.

## 8. Leave the tree clean.

Everything committed, nothing half-finished, no generated output committed without a manifest line saying where it came
from.

## 9. Never write Autumn's opinions for her.

The `briefs/` directory contains her words. Expand them, organise them, quote them — never invent them. Where an agent
is proposing rather than recording, it marks the proposal as a proposal.

## 10. Anything large lives off-repo.

Models, checkpoints, source images and sitting scratch space are not committed. What is committed is small, crushed,
and provenance-stamped.
