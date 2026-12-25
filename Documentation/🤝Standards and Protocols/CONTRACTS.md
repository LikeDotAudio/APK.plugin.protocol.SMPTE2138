# LIB.SMPTE2138 contracts

## External standard

SMPTE ST 2138 (Catena). The seven files in `SRC/proto/` are the definitions, under SMPTE copyright with a BSD-style notice in each file: `menu`, `device`, `service`, `language`, `externalobject`, `param`, `constraint`, package `st2138`. `service.proto` declares only `CatenaService`; no code is generated from it.

## Rust

| Item | Kept at |
|---|---|
| `codec::st2138::*`, the generated types | `SRC/src/codec.rs:28` |
| `self_test::{MODULE = "smpte2138", self_test, self_test_json}` | `SRC/src/self_test.rs` |

`parameter_for` and `value_of` are private (`codec.rs:87`, `:104`).

## Wire shape that this codec writes

`Param` with `name.display_strings["en"]`, `type = FLOAT32`, `value.float32_value` (field 6 of `Param`) (`SRC/src/codec.rs:87-102`).

## Python (feature `python`, not enabled by any crate)

Module `oast2138codec_rs`, class `St2138Codec`: `encode_parameter(name: str, value_f32: float) -> bytes`, `decode_parameter(bytes) -> {name, type, value}` (`codec.rs:33-82`, `:112`).

## Config, `[smpte2138]`

`enabled = false`. The protocol census reads it. No `host`, `port` or `topic`. The orchestrator derives `APK.audio/System/Protocols/smpte2138` from the section name and publishes `/config`, `/status`, `/host`, retained.

## Build

`prost` and `prost-build` 0.12; `apkaudio-contracts` from the SDK tag `sdk-v2.5`; `protoc` on the host (`SRC/build.rs`).

## Self test

Checks: `landing_spots_build`, `config_section_still_names_this_module`, `a_parameter_name_maps_onto_the_wire`.
