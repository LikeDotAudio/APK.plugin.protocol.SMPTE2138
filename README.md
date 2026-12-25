# APK:lib:SMPTE2138

SMPTE ST 2138 (Catena / protobuf), as a Rust library: the seven ST 2138 `.proto` files compiled with prost, and one encode/decode pair for a `Param`, handed to Python when built with `--features python`.

| | |
|---|---|
| **Recipe** | none — a library, not a container: it is linked into the binaries that use it |
| **Source** | `SRC/` (this repository — https://github.com/LikeDotAudio/APK.plugin.protocol.SMPTE2138.git) — crate `apkaudio-smpte2138` (opt-in feature `python`; nothing enables it); `proto/` and `build.rs` — prost-build, so every build needs `protoc` |
| **Used by** | **DORMANT** (decided 2026-10-30): no crate depends on it; oaRustCore no longer mounts `smpte2138_codec`; `enabled = false` on the bus. It left the plugin workspace on 2026-10-30; revive by naming a consumer (e.g. a Catena plugin) that takes it by git tag. Both images that build it — `NODE.BareMetal/Docker/Dockerfile` and `DISCOVERY.Engine/Docker/Dockerfile` — install `protobuf-compiler` |
| **Workspace** | none — builds standalone (`cargo test` in `SRC/`, needs `protoc`; SDK by tag `sdk-v2.5`); not a DISCOVERY.Engine member since 2026-10-30 (dormant) |
| **Family / Category** | LIBRARY — protocol codec; no MQTT client, no socket, no port |

Was `APK:BareMetal/PLUGINS/PLUGIN:protocol:SMPTE2138`.


**Wiki:** [Documentation/README.md](Documentation/README.md) — principles, architecture and delivery.

## What it does

| File | What is in it |
|---|---|
| `SRC/proto/*.proto` | the SMPTE ST 2138 definitions (SMPTE copyright, BSD-style licence in each file): `menu`, `device`, `service`, `language`, `externalobject`, `param`, `constraint` |
| `SRC/build.rs` | compiles all seven into `OUT_DIR/st2138.rs`; no service generator, so `service.proto` (only the `CatenaService` gRPC service) emits nothing |
| `SRC/src/codec.rs` | `st2138::*` (the generated types); `parameter_for(name, value)` — a `Param` with an `en` name, type `FLOAT32` and the number in `value`; `value_of(param)` — that number back; `St2138Codec` (feature `python`) — `encode_parameter(name, value)` → bytes, `decode_parameter(bytes)` → `{name, type, value}` |
| `SRC/src/self_test.rs` | the self test, module name `smpte2138` |
| `SRC/config.ini` | `[smpte2138]` — `enabled = false` (read by the protocol census; nothing runs this codec) |

What it does **not** do: speak gRPC or open a socket. Until 2026-10-30 `encode_parameter` ignored its float and `config.ini` carried a `host`/`port` (50051) nothing read; both were fixed under LOOSE-smpte2138-codec, and `codec.rs` now pins the value as field 6 on the wire.

## On the bus

No MQTT client. The orchestrator (`NODE.BareMetal/SRC/Core/ORCHESTRATOR.hunter.VISA/src/mqtt.rs`) publishes `config.ini` retained at `APK.audio/System/Protocols/smpte2138/config`, with `/status` = `online` and, on a broker the bench owns, `/host`.

## Build and test

```sh
cd PODS/POD.THICK/LIBRARY/LIB.SMPTE2138/SRC
cargo test                     # 8 tests: 4 on the codec, 4 on the self test (needs protoc)
cargo build --features python  # the PyO3 half
```

Checked 2026-10-30: `cargo test` in `SRC/` (standalone) — 8 passed.

## Philosophy

- **Pay the requirement, then assert.** `protoc` was already installed by both images, so `build.rs` stopped gating proto compilation on the `python` feature and the codec check stopped being recorded `skipped` (`SRC/build.rs` header, PLAN-883.01).
- **Only what needs the interpreter is gated.** `parameter_for` is plain Rust over generated types; only the `St2138Codec` pyclass sits behind `python` (`SRC/src/lib.rs`, `SRC/src/codec.rs`).
- **Pin the wire.** The tests write down field 6 carrying the float, that the seventh proto emits nothing, and the ST 2138 wire numbers, so tidying `param.proto` shows up as a red test (`SRC/src/codec.rs`, `mod tests`).
- **Write the reader first.** No `host` / `port`, and no `topic_listen` / `topic_ignore` / `topic_publish` keys, because nothing reads them (`SRC/config.ini`).
- **Bake in, don't look up.** The self test reads `config.ini` through `include_str!` and checks the section still names the module (`SRC/src/self_test.rs`).

---

*© 2026 — Written & Maintained by Anthony P. Kuzub. MIT Licence.*

<!-- wiki:smoke -->
**Smoke test** — ✅ PASS 1/1 since 2026-10-30 12:51 EDT — [results](Documentation/%F0%9F%A7%A9Manual%20and%20Artifacts/SMOKE.md)
<!-- /wiki:smoke -->

## Documentation

- [Manual](Documentation/%F0%9F%A7%A9Manual%20and%20Artifacts/MANUAL.md) (Simplified Technical English, with screenshot)
- [Contracts](Documentation/%F0%9F%A4%9DStandards%20and%20Protocols/CONTRACTS.md)
- [Character](Documentation/%F0%9F%8F%9BPhilosophy/CHARACTER.md)
- [Development ideas](Documentation/%F0%9F%92%A1Notes%20and%20Ideas/DEVELOPMENT-IDEAS.md)
