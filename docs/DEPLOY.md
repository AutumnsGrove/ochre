# Deploy

How this is meant to run: as a **service on an always-on box at home**, reached over a private mesh network, doing its
work unattended.

This document describes the **shape**, not anybody's infrastructure. Hostnames, addresses, ports and paths are filled in
from wherever it actually lands. It is also not permission to deploy — deploying is a separate, deliberate act that
Autumn asks for; see `AGENTS.md` § Boundaries.

Her words on why it leaves the laptop at all:

> we could let it rip there in quiet. that way it can run for a long time and i dont have to keep my laptop open. we dev
> it on the laptop, but then we ship it to the homelab.

## Why a small box is enough

The workload is HTTP calls to a model and pixel arithmetic. There is no training, no inference on the box, no GPU. A map
that takes a minute to grade is not a problem. **Do not optimise for compute here** — it is not the constraint.

The constraints are storage, uptime and supervision, in that order.

## The service shape

Copy what already works on the same box rather than inventing a unit file. The properties that matter, whatever the
framework:

| Property | Setting | Why |
|---|---|---|
| **Watchdog** | `Type=notify`, `WatchdogSec=120`, ping every 30 s | catches a *hang*, not just a crash. A sitting blocked on a socket looks healthy to `is-active` |
| **Restart** | `Restart=always`, `RestartSec=10` | one panic should not mean an afternoon offline |
| **Log to a file** | `StandardOutput=append:./logs/ochre.log` | the journal shows almost nothing useful; read the file |
| **Not root** | `User=autumn`, `WorkingDirectory` set | a root-run update leaves root-owned files that break the next build |
| **One binary, one subcommand** | `ochre serve --steer` | same shape as everything else on the box |

A container is the alternative if it ever grows a database and a frontend worth separating. It has not yet, so prefer a
supervised binary — fewer moving parts to fail at three in the morning.

## The web surface

The steering surface is for **looking and steering**, not for painting. She drags a finished sprite; she does not draw
in a browser.

- Listen on **loopback only**, published by a reverse proxy on the private network. The network is the boundary; the app
  has no login of its own.
- Take a **reserved port** from whatever map the host keeps, rather than picking one in a config file. An unreserved
  port becomes a collision in six months.
- Register it on the host's front door, if it has one, so it is one URL and one status dot like everything else.

## Cross-compiling

Either build on the box or cross-compile for the box's architecture from the laptop. **Pick one and write it down** — do
not maintain both, because they will drift and the difference will appear as a bug that only happens in production.

The box is likely `aarch64`; check rather than assume.

## Secrets

- The model key lives **outside every repo**, in a file with mode 600, read by the unit through `EnvironmentFile=`.
- It never appears in the repo, in `.env.example`, in a log line, or in a command line (a command line is visible to
  every process on the box).
- **An agent does not place this key.** Autumn does, and the local path is proven before any credit is spent.

## Storage, which is the real constraint

| What | Size | Kept where |
|---|---|---|
| Sitting logs (JSONL) | small — kilobytes per sitting | `data/`, **backed up** |
| Journals, SQLite | small | `data/`, **backed up** |
| Finished assets | small, and committed | `assets/` in the repo |
| Rendered previews | medium, and regenerable | `out/`, not backed up |
| Scratch canvases mid-sitting | **large** | `sittings/`, not backed up, **pruned on a timer** |

Two rules follow:

1. **The system card is not a workspace.** A big map canvas flushed to scratch on a card will wear it and fill it. Cap
   `sittings/` and prune it.
2. **The logs are the artefact and must be backed up from the first run**, not once it is working. An unbacked-up
   artefact is a thing that exists until it doesn't.

## Local development

The laptop runs everything, including model calls if wanted. The one property to preserve: **the loop must behave
identically with no network at all.** A sitting that only works on the box is a sitting whose failure cannot be
reproduced.

That is what milestone 0 in [`PLAN.md`](PLAN.md) is protecting.

## A deploy checklist

For whoever does it, once asked:

- [ ] Port reserved on the host, and registered on its front door if there is one
- [ ] The key file present, mode 600, owned by the right user
- [ ] Unit in place with the watchdog and the log file
- [ ] `is-active` **and** a deliberate hang test — kill it mid-sitting and watch it come back
- [ ] Reboot the host, confirm it returns without help
- [ ] One real sitting completes with the laptop shut
- [ ] The backup verified by **restoring a log from it**, not by watching a timer fire
