# Deploy

How it runs on the homelab. **This document describes the shape, not permission.** Deploying is a separate, deliberate
act that Autumn asks for; see `AGENTS.md` § Boundaries.

The shape is copied from two services already on that box, so this should be the least inventive part of the project.

## Where it runs

The **Le Potato** (`lepotato`, `100.81.103.51`), the always-on primary server, reached over Tailscale. It is a small ARM
board and it does not need to be more than that: this workload is HTTP calls to a model and pixel arithmetic, and a
map that takes a minute to grade is not a problem.

Her words on why it goes there at all:

> we could let it rip there in quiet. that way it can run for a long time and i dont have to keep my laptop open. we dev
> it on the laptop, but then we ship it to the homelab.

## The two precedents to copy

**[`her-go`](../../homelab/docs/her-go.md)** — a service calling OpenRouter from systemd. This is the closer match and
the one to imitate:

| Property | Setting | Why |
|---|---|---|
| `Type=notify` + `WatchdogSec=120` | ping systemd every 30 s | catches a *hang*, not just a crash. A sitting blocked on a socket looks healthy to `is-active` |
| `Restart=always`, `RestartSec=10` | | one panic should not mean an afternoon offline |
| `StandardOutput=append:~/ochre/logs/ochre.log` | | `journalctl` shows almost nothing; read the file |
| `User=autumn`, `WorkingDirectory=/home/autumn/ochre` | not root | a root-run update leaves root-owned files that break the next build |
| `ExecStart=/home/autumn/ochre/ochre serve --steer` | | one binary, one subcommand, same shape as `her run` |

**[`Pixelsort`](../../homelab/docs/pixelsort.md)** — images on the box. Two things to take from it: the frontend
embedded in the binary, and the fact that **the images are the irreplaceable part**, which is why it has a nightly
backup and a dedicated R2 prefix.

Compose is the alternative if it ever grows a database and a frontend worth separating. It has not yet, so prefer
systemd.

## The web surface

Follow the house pattern for a service with a UI and no auth of its own:

- Listen on **loopback only**, proxied by `tailscale serve`. The tailnet is the boundary; the app has no login.
- Take a **reserved port** from the homelab's port map before using it. `8898` appears free and is *not* reserved —
  reserve it properly rather than picking it in a config file, or it will collide in six months.
- Register it on **Meridian**, the front door, so it is one URL and one status dot like everything else.

The surface is small: the canvas at game scale, the log tail, the gate failures, a note box. It is for steering and
looking, not for painting — she drags sprites, she does not draw in a browser.

## Cross-compiling

Build on the box, or cross-compile on the laptop for `aarch64-unknown-linux-gnu`. Building on the box is simpler and is
what `her-go` does with its self-update path; the trade is that the potato's build time is the price. Pick one and write
it down — do not maintain both.

## Secrets

- The model key lives at `~/.config/ochre/env`, **mode 600, outside every repo**, the way
  `~/.config/rig/openrouter.env` does for Rig.
- The unit reads it via `EnvironmentFile=`. It never appears in the repo, in `.env.example`, in a log line, or in a
  command line.
- An agent does not place this key. Autumn does, and the local path is proven before any credit is spent.

## Storage, which is the real constraint

This is the thing that will bite, and it is not compute.

| What | Size | Kept where |
|---|---|---|
| Sitting logs (JSONL) | small — kilobytes per sitting | `/data/`, **backed up** |
| Journals, SQLite | small | `/data/`, **backed up** |
| Finished assets | small, and committed | `assets/` in the repo |
| Rendered previews | medium, and regenerable | `/out/`, not backed up |
| Scratch canvases mid-sitting | **large** | `/sittings/`, not backed up, pruned |
| Source images and checkpoints, if any | huge | off the box entirely |

Two rules follow:

1. **The card is not a workspace.** A big map canvas held in memory and flushed to a scratch file on an SD card will
   wear it and fill it. Prune `/sittings/` on a timer, and cap it.
2. **The logs are the artefact and must be backed up from the first run**, not once it is working. Rig's homelab notes
   record the same gap twice — `her-go` keeps every memory in an unbacked-up `her.db`, and Warbler's data folder is
   empty and equally unprotected. Do not make it three.

The existing rclone credential on the box is scoped to `vaultwarden-backups`, so the interim move is Pixelsort's: write
under that prefix until a dedicated token exists. That is a known compromise, not a solution.

## Local development

The laptop runs everything, including the model calls if she wants them. The one difference to preserve: **the loop must
behave identically with no network at all**, which is what milestone 0 is for. A sitting that only works on the box is a
sitting whose failure cannot be reproduced.

## A deploy checklist

For whoever does it, once asked:

- [ ] Port reserved in the homelab's map, and registered on Meridian
- [ ] `~/.config/ochre/env` present, mode 600, owned by `autumn`
- [ ] Systemd unit in place with the watchdog and the log file
- [ ] `systemctl is-active` **and** a deliberate hang test — kill the process mid-sitting and watch it come back
- [ ] Reboot the box, confirm it returns without help
- [ ] One real sitting completes with the laptop shut
- [ ] `/data` backup verified by restoring a log from it, not by watching a timer fire
