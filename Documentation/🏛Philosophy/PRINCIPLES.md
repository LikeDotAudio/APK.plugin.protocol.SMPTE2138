# Principles — LIB.SMPTE2138

The principles `apkaudio-smpte2138` keeps, each pointed at the code that keeps it. Ecosystem rules: the monorepo's [Bare Metal golden rules](../../../../../../Documentation/%F0%9F%8F%9BPhilosophy/Bare%20Metal/goldenrule.md) and [Doctrine](../../../../../../Documentation/%F0%9F%8F%9BPhilosophy/Doctrine/readme.Doctrine.md); cited, not copied.

## Kept

1. **The standard's own definitions, compiled.** The seven SMPTE ST 2138 `.proto` files are compiled by prost at build time; nothing is hand-transcribed. — `SRC/build.rs` (`compile_protos` over `proto/*.proto`), `SRC/src/codec.rs:27–29` (`include!` of `OUT_DIR/st2138.rs`).
2. **Pay the requirement, then assert.** `protoc` is installed by both images that build this workspace, so `build.rs` compiles the protos unconditionally and the codec check runs on a plain `cargo test` instead of being recorded `skipped`. — `SRC/build.rs` header (PLAN-883.01), `SRC/src/lib.rs:13–18`.
3. **Only what needs the interpreter is gated.** `parameter_for` and `value_of` are plain Rust over generated types; only the `St2138Codec` pyclass and `#[pymodule]` sit behind `python`. — `codec.rs:31–72` (gated), `codec.rs:87` and `:104` (not).
4. **What the caller hands in reaches the wire.** `encode_parameter(name, value)` sets `Param.value` to a FLOAT32 kind and `decode_parameter` hands it back. — `parameter_for` (`codec.rs:87`), `value_of` (`codec.rs:104`); pinned by `the_float_argument_is_field_6_on_the_wire` (`codec.rs:179`) and checked by the self test `self_test_parameters` (`codec.rs:230`). This was broken until 2026-10-30 (LOOSE-smpte2138-codec).
5. **Pin the wire numbers.** ST 2138 assigns the `ParamType` values; a test asserts them so an edit to `param.proto` shows up red. — `the_build_script_compiled_the_protos_and_six_of_the_seven_produced_types` (`codec.rs:132`).
6. **Write the reader first** (golden rule 1). `config.ini` holds only `enabled` (read by the census; `false` while dormant — the bus must not advertise a protocol nothing speaks) and `topic` (read by the orchestrator's `publish_protocol_configs`); no `host`/`port`, no topic quad. — `SRC/config.ini`.
7. **Bake in, don't look up** (golden rule 6). The self test reads `config.ini` via `include_str!`. — `SRC/src/self_test.rs:41`.

## Where the code falls short

- **A codec nobody calls.** The Python surface is not mounted: oaRustCore dropped it, because no Python under `PODS/` imported it (`NODE.BareMetal/SRC/Core/CORE:engine:RUST/lib.rs`, the "NOT MOUNTED" comment), and no Cargo.toml in the tree enables the `python` feature. A Python caller re-adds the dependency with `features = ["python"]` and its `add_submodule!` in the same commit as the import; there is no Catena (gRPC) client or server here.
- **The decoder narrows.** `decode_parameter` returns `name` (the `en` string, else the first), `type` and a FLOAT32 `value`; every other `Param` field a device sets is dropped (`codec.rs:54–79`).
