# Delivery — LIB.SMPTE2138

## Build and test

Needs `protoc` on the host (`apt-get install protobuf-compiler`).

```sh
cd PODS/POD.THICK/LIBRARY/LIB.SMPTE2138/SRC
cargo test                      # 8 tests: 4 codec, 4 self test — the one check
cargo build --features python   # the PyO3 half
```

Checked 2026-10-30: 8 passed; the `python` build finishes.

## Where it lands

| Destination | How |
|---|---|
| `node-baremetal:local` (container `Node-BareMetal`) | `NODE.BareMetal/Docker/Dockerfile` copies `LIBRARY/LIB.SMPTE2138/SRC` (for its `config.ini`); since 2026-10-30 nothing compiles it there (no longer a workspace member); oaRustCore no longer links it. `config.ini` is staged to `/app/APK:DOCKERS/APK:BareMetal/LIB.SMPTE2138/config.ini`. |
| plugin builder image (`DISCOVERY.Engine/Docker/Dockerfile`) | not built since 2026-10-30 (no longer a workspace member) |
| GitHub | `https://github.com/LikeDotAudio/APK.plugin.protocol.SMPTE2138.git`, a monorepo submodule; pushed by `.apk.scripts/deploy_all.py` |

No live URL; on the bus, `APK.audio/System/Protocols/smpte2138/config` (retained).

## Not automated

- No CI runs the tests; the root `.github/workflows/ci.yml` only deploys the web site.
- A running node picks up a change only after an operator rebuilds `Node-BareMetal`.

## Delivered 2026-10-31: portable file names (no `:` `|` or case twins)

- The monorepo now checks out on Windows and macOS: no tracked name holds `<>:"|?*`, a trailing dot or space, a device name or a case-only twin. Colon folders became dot folders (the POD.x convention).
- References to the renamed folders updated (`Baremetal.Manager`, `ORCHESTRATOR.hunter.VISA`, `CORE.engine.RUST`). Docs/comments only, no behaviour change.

## Delivered from the 2026-10-30 audit

- **Fate decided: dormant, not advertised** — `SRC/config.ini` `enabled = false` (with the reason and the revival rule: set it back with the first consumer). README "Used by" says DORMANT. Leaving the DISCOVERY.Engine workspace (so `protoc` stops being a plugin-build requirement for it) lands with the standalone conversion: handoff to DISCOVERY.Engine filed; the orchestrator still reports `/status online` regardless of `enabled` — handoff to NODE.BareMetal filed.
- **Tests run per change as one command** — no workflow here (the root CI verifies nothing on purpose); the check is `cargo test` in `SRC/` (standalone; needs `protoc`).
- **Builds from its own repository** — `SRC/Cargo.toml` names no workspace, sets `edition = "2024"` and takes `apkaudio-contracts` from APK.plugin.SDK by tag `sdk-v0.5` (the `.apk.scripts/plugin_standalone.py` shape); `.gitignore` keeps the standalone `Cargo.lock` out. It has left the DISCOVERY.Engine `members` (the dormant decision), so the plugin build no longer compiles it or needs `protoc` for it. Verified: a copy of `SRC/` alone runs `cargo test --offline` green against `sdk-v0.5` (8 tests; needs `protoc`); the check is now `cargo test` in `SRC/`.
- **Released `0.1.0`, tag `smpte2138-v0.1.0`** — annotated tag published on the standalone commit (owner-authorised 2026-10-31), so a future consumer pins a release. Verified: `git archive HEAD` of `SRC/` builds and tests alone against `sdk-v0.6` (needs `protoc`).
- **SDK repinned to `sdk-v0.7`** (61d2260) — `apkaudio-contracts` by `tag = "sdk-v0.7"`. Verified 2026-10-31: `git archive HEAD:SRC` alone, `cargo test` against GitHub — 8 tests pass (needs `protoc`).
- **Released `0.2.0` on `sdk-v0.9`, tag `smpte2138-v0.2.0`** (PLAN-3432.01, owner-authorised 2026-10-31) — `SRC/Cargo.toml` bumped 0.1.0 → 0.2.0 (MINOR: the `apkaudio-contracts` it re-exports in its types is now the one from `sdk-v0.9`) and takes the SDK by `tag = "sdk-v0.9"`. The `smpte2138-v0.1.0` release was cut on `sdk-v0.6`, so a consumer would have locked `apkaudio-contracts` twice; the first consumer (none yet — dormant) pins `tag = "smpte2138-v0.2.0"`. Verified 2026-10-31: the tree alone (`git archive`, no `.cargo` patch), `cargo test` in `SRC/` against GitHub — 8 tests pass (needs `protoc`); its lock holds one `apkaudio-contracts`.

## Delivered 2026-11-11 – 2026-11-12

From this repository's own commits (the commit message is the record):

- pin sdk-v2.4 (ROAD-3731: contracts 2.4.0 published) (`1e93e09`)

## Releases
- **Released `2.0.0`, tag `v2.0.0`** (2026-11-01, ROAD-3452, the owner's V2) — on `sdk-v2.0` (contracts 2.0.0); every manifest says 2.0.0; GitHub release `v2.0.0`.
