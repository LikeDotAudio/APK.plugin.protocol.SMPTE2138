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

## `service.proto`: `CatenaService` RPCs (declared, no code generated)

`SRC/proto/service.proto:46-85`: `DeviceRequest`, `GetPopulatedSlots`, `ExecuteCommand`, `ExternalObjectRequest`, `ParamInfoRequest`, `SetValue`, `GetValue`, `MultiSetValue`, `UpdateSubscriptions`, `GetParam`, `Connect`, `AddLanguage`, `LanguagePackRequest`, `ListLanguages`, `RefreshToken`, `RevokeAccess`.

## Messages generated

| File | Messages and enums |
|---|---|
| `param.proto` | `ParamType`, `ParamInfo`, `DataPayload` (SHA-256 `digest`, `:84`), `Param`, `Value`, `StructValue`, the list types, `Import`, the request and response payloads, `ExecuteCommandPayload`, `Exception`, `CommandResponse`, `Empty` |
| `device.proto` | `Device`, `DeviceComponent`, `RemoveComponents`, `DeviceRequestPayload`, `ConnectPayload`, `TrapMessage`, `SlotList`, `PushUpdates`, `RefreshTokenPayload`, `ConnectionStatus`, `RevokeAccessPayload`, `RevocationResponse` |
| `constraint.proto` | `Alarm`, `Constraint` and the range, choice and alarm-table constraints |
| `menu.proto` | `Menu`, `MenuGroup` |
| `language.proto` | `LanguagePack`, `LanguagePacks`, `PolyglotText`, `AddLanguagePayload`, `LanguagePackRequestPayload`, `LanguageList`, `Slot` |
| `externalobject.proto` | `ExternalObjectRequestPayload`, `ExternalObjectPayload` |

The test pins `ParamType` numbers: 0 undefined, 6 FLOAT32, 7 STRING, 33 STRUCT_VARIANT_ARRAY, 50 DATA (`SRC/src/codec.rs:152-156`).

`decode_parameter` uses the `en` name, else the first name; it returns `value` only for a FLOAT32 value, and fails with a Python `RuntimeError` on bad bytes (`codec.rs:54-76`).

Key line: `enabled = false` is at `SRC/config.ini:14`.

## Audit coverage

Read completely: `SRC/Cargo.toml`, `SRC/build.rs`, `SRC/config.ini`, `SRC/src/lib.rs`, `codec.rs`, `self_test.rs`, the seven files in `SRC/proto/`, `.gitignore`.
Not read: `README.md` and the other pages in `Documentation/`. The protobuf definitions were not compared with the published SMPTE text.
