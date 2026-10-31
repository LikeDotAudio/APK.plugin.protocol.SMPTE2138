# Architecture — LIB.SMPTE2138

`apkaudio-smpte2138` is SMPTE ST 2138 (Catena, protobuf) as a standalone Rust library (`SRC/Cargo.toml`, SDK by tag `sdk-v0.7`); dormant, and not a member of the plugin workspace since 2026-10-30. No container, no socket, no gRPC.

## Using it

From Python — only once a caller re-mounts it in oaRustCore with the `python` feature; today it is not mounted: oaRustCore dropped it, because no Python under `PODS/` imported it (`NODE.BareMetal/SRC/Core/CORE:engine:RUST/lib.rs`, the "NOT MOUNTED" comment), and no Cargo.toml in the tree enables the `python` feature. A Python caller re-adds the dependency with `features = ["python"]` and its `add_submodule!` in the same commit as the import:

```python
import oaRustCore
codec = oaRustCore.smpte2138_codec.St2138Codec()     # also oaST2138Codec_rs
wire  = codec.encode_parameter("Fader 1", -6.5)       # bytes: an ST 2138 Param
codec.decode_parameter(wire)                          # {'name': 'Fader 1', 'type': 6, 'value': -6.5}
```

From Rust the generated types are public as `apkaudio_smpte2138::codec::st2138::*`; the recipe functions are crate-private and reached through the self test.

## Inside

| File | Role |
|---|---|
| `SRC/proto/*.proto` | the ST 2138 definitions (SMPTE copyright, BSD-style licence in each): `menu`, `device`, `service`, `language`, `externalobject`, `param`, `constraint` |
| `SRC/build.rs` | prost-build over all seven into `OUT_DIR/st2138.rs`; no service generator, so `service.proto` (only `CatenaService`) emits nothing |
| `SRC/src/codec.rs` | `st2138` module; `parameter_for(name, value)` → `Param{name.en, type FLOAT32, value float32}`; `value_of(&Param)`; `St2138Codec` pyclass and `oast2138codec_rs` (feature `python`) |
| `SRC/src/self_test.rs` | `MODULE = "smpte2138"`; landing spots, `[smpte2138]` section, the parameter recipe |
| `SRC/config.ini` | `[smpte2138]` — `enabled = false` (dormant: no consumer, no process), `topic` |

## Data flow

Encode: name + float → `parameter_for` → `prost::Message::encode` → bytes to Python. Decode: bytes → `Param::decode` → dict of `name`, `type`, and `value` when it is a FLOAT32.

`config.ini` is staged by the NODE.BareMetal image build and published retained by the orchestrator at `APK.audio/System/Protocols/smpte2138/config` (`publish_protocol_configs`, `NODE.BareMetal/SRC/Core/ORCHESTRATOR:hunter:VISA/src/mqtt.rs`).
