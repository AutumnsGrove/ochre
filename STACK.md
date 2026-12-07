# Stack

Every dependency, and why it is here. **A crate without a row does not get added** — the row is written in the same
commit that adds it to `Cargo.toml`, and the reason has to be a sentence a person can disagree with.

Nothing has been added yet: this is the planned list for milestones 0–3, written before the first `cargo add` so the
first one is a decision rather than an accident. Rows marked **planned** are not in `Cargo.toml` until the milestone
that needs them, and the version is recorded here when it lands, pinned by `Cargo.lock`.

## Runtime

| Crate | Milestone | Licence | Why |
|---|---|---|---|
| `serde`, `serde_json` | 0 | MIT OR Apache-2.0 | The log is JSON Lines and the manifest is JSON. Both are read back by machines and by her, so the format is the interface |
| `sha2` | 0 | MIT OR Apache-2.0 | Canvas hashes, brief and persona hashes — the evidence in milestone 0's acceptance |
| `clap` | 0 | MIT OR Apache-2.0 | `run`, `replay`, `gate`, `snapshot`, `doctor`, `serve`. A subcommand per verb is what makes the deploy checklist checkable |
| `png` | 0 | MIT OR Apache-2.0 | Writing an asset and a preview. Not `image`: it is a decoder zoo with a C option, and this project needs one integer-pixel encoder |
| `tokio` | 3 | MIT | Async runtime for the HTTP surface. Milestones 0–2 are synchronous and do not pull it in |
| `axum` | 3 | MIT | `net/http`-equivalent routing for `/healthz`, the log tail and the note box. Small, and the house shape already includes it |
| `tracing`, `tracing-subscriber` | 2 | MIT | Structured process logs. **Not** the sitting log — that is JSONL on disk and survives the process, which is the whole point of `RULES.md` rule 2 |
| `rust-embed` | 3 | MIT | The SvelteKit build inside the binary, so the container is one process and the image is one file |
| `rusqlite` (`bundled`) | 3 | MIT | Journals and the queue. `bundled` compiles SQLite in, so the image needs no C library installed and the arm64 build needs no cross toolchain beyond musl |
| `reqwest` (`rustls-tls`, no default features) | 2 | MIT OR Apache-2.0 | The model call. `rustls`, never OpenSSL — an OpenSSL build is a libc and a certificate store in the image |
| `rustls` | 2 | Apache-2.0 OR ISC OR MIT | Comes with the above; listed because "never OpenSSL" is a rule and this is the crate that makes it true |

## Development only

| Crate / tool | Licence | Why |
|---|---|---|
| `proptest`, `arbitrary` | MIT OR Apache-2.0 | Property tests and fuzz seeds for every parser: the log reader, the manifest reader, the brief, the palette |
| `cargo llvm-cov` | MIT OR Apache-2.0 | Per-module coverage floors, never a global percentage |
| `cargo deny` | MIT OR Apache-2.0 | Licences, advisories, duplicates, banned crates. This file is only true if something checks it |
| `cargo audit` | MIT OR Apache-2.0 | Advisories against the lockfile, in CI as well as locally |
| `cargo fuzz` | MIT OR Apache-2.0 | Nightly, optional; the stable path is `proptest` |
| `svelte`, `vite`, `typescript`, `vitest`, `playwright` | MIT | Milestone 3's frontend. Dev-time only: built output is embedded, and no Node exists at runtime |

## Not chosen, and why

- **`sqlx`.** Legitimate alternative to `rusqlite`, with compile-time-checked queries. Deferred, not rejected: milestone
  3 decides once the journal schema exists. Whichever is chosen, there is **one writer** and a reader pool, and no
  transaction is held across a network call.
- **`image`.** A general image library for a project that paints integer pixels and writes one PNG. Its decoder surface
  is attack surface we do not read.
- **`sqlite3` / any C SQLite binding.** `CGO`-equivalent build problems in a static musl image, and `bundled` already
  solves it.
- **Any dependency that phones home.** No telemetry crate, no error-reporting service, no analytics. The only outbound
  call in this program is the model provider, and it is a documented exception (K7, O8).

## Licence policy

Permissive only — MIT, Apache-2.0, BSD-2/3, ISC, Zlib, MPL-2.0 — enforced by `cargo deny`. A copyleft dependency is a
written decision in [`DECISIONS.md`](docs/DECISIONS.md), not a line in a lockfile: the homelab already has one AGPL
service (Ivy) as a deliberate exception, and this project does not get a second by accident.
