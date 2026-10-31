# 🔍 Architecture audit — LIB.SMPTE2138 (2026-10-30)

Audited against the APK.audio multi-repo architecture standard: coupling, boundaries, duplication, contracts.
← [Audits](INDEX.md) · Improvements: [🛣Roadmap/IMPROVEMENTS.md](../%F0%9F%9B%A3Roadmap/IMPROVEMENTS.md)

## Bounded context
The SMPTE ST 2138 (Catena) protobuf definitions compiled with prost, plus one `Param` encode/decode pair and an opt-in PyO3 wrapper. Rust library `apkaudio-smpte2138`; 7 `.proto` files (1,092 lines), 3 Rust files (474 lines). Everything was read except the `.proto` bodies.

## Context map
| Talks to | How (topic / endpoint / file / import) | Relationship |
|---|---|---|
| DISCOVERY.Engine workspace | `workspace = "../../../DISCOVERY.Engine/SRC"` (`SRC/Cargo.toml:2`), listed as `../../LIBRARY/LIB.SMPTE2138/SRC` in that workspace's members | Shared build by path |
| contracts (NODE.BareMetal) | `apkaudio-contracts = { path = "../../../NODE.BareMetal/SRC/contracts/rust" }` (`SRC/Cargo.toml:8`) — used for the self-test report shape | Conformist by path |
| Orchestrator (NODE.BareMetal) | publishes `SRC/config.ini` retained at `APK.audio/System/Protocols/smpte2138/config` | Published Language (config only) |
| protocol census (NODE.BareMetal) | reads `enabled` from `SRC/config.ini` | Customer |
| Consumers | none — README "Used by: no crate depends on it"; no `apkaudio-smpte2138` reference anywhere else in `PODS/POD.THICK` | — |

## Scorecard
| Category | Score (0–3) | Finding |
|---|---|---|
| Coupling & Cohesion | 1 | inherits its edition from another repo's workspace and takes the contracts by relative path; cannot build from its own clone |
| Boundary Integrity | 3 | prost/pyo3 confined to `codec.rs`; pyo3 behind the `python` feature; the public types are the standard's own (Published Language) |
| Duplication Control | 3 | one copy of the ST 2138 protos; NODE.BareMetal's `Core/build.rs:5` records that compilation moved here |
| Testing & Contracts | 2 | 4 codec tests pin `Param.value` as field 6 on the wire + 4 self tests, one command; no consumer to drive a contract |
| Change management | 2 | DORMANT and `enabled = false`; `0.1.0`, no tags (needs owner) |
Score key: 3 meets the standard · 2 minor gaps · 1 significant gaps · 0 absent / violated.

## Findings
1. **Not buildable alone (open — waiting on DISCOVERY.Engine).** `SRC/Cargo.toml:2` `workspace = "../../../DISCOVERY.Engine/SRC"` and `edition.workspace = true`; `SRC/Cargo.toml:8` path-dep on the contracts. The standalone manifest is ready and verified but must land with the engine dropping it from `members`.
2. **Good: wire-level tests.** `SRC/src/codec.rs` (4 `#[test]`) and `SRC/src/self_test.rs` (4) assert that `parameter_for`/`value_of` round-trip and that the float lands in `Param.value`.
3. **Good: honest config.** `SRC/config.ini` dropped the unread `host`/`port` (50051), declares no `topic_*` keys it does not read, and now says `enabled = false`.
4. **Shared build cost (open — with finding 1).** Because it is a workspace member, `protobuf-compiler` is installed in both `NODE.BareMetal/Docker/Dockerfile` and `DISCOVERY.Engine/Docker/Dockerfile` for this crate alone; it goes when the crate leaves the workspace.
