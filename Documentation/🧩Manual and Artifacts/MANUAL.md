# LIB.SMPTE2138 manual

This manual uses ASD-STE100 Simplified Technical English.

## Purpose

LIB.SMPTE2138 (crate `apkaudio-smpte2138`) holds the SMPTE ST 2138 (Catena) protobuf definitions, compiled into Rust types. It also writes and reads one float parameter.

The library is DORMANT. No crate uses it. It has no gRPC client, no server, no socket, and no screen.

## Before you start

- You must have a Rust tool chain that supports edition 2024.
- You must have the `protoc` program. Every build needs it.
- For the Python class, you must have the `python` feature and a Python interpreter.

## Build and test

1. Open a terminal in `SRC/`.
2. Run `cargo test`.
3. Read the result. There are 8 tests.

To build the Python half, run `cargo build --features python`.

## Use the Python class

1. Create `St2138Codec()`.
2. Call `encode_parameter(name, value)` to get bytes.
3. Call `decode_parameter(bytes)` to get `name`, `type`, and `value`.

CAUTION: The decoder keeps the name, the type, and a float value only. It drops all other fields.

## The service in the definitions

The library has no screen. This picture shows the gRPC service that `service.proto` declares. The library does not implement it.

![The CatenaService remote procedures in service.proto](../%F0%9F%93%B8Shots/catena-service.png)

*Output of `grep` on `SRC/proto/service.proto`.*

## Troubleshooting

| Problem | Cause | Action |
|---|---|---|
| The build fails with "Failed to compile ST2138 protobufs". | `protoc` is missing. | Install `protoc`. |
| The result has no `value`. | The parameter holds no FLOAT32 value. | Read the type and use your own decoder. |
| The bus shows the protocol as off. | `enabled = false` is set. | This is correct while no program uses it. |

## Limits

- The library writes one language key, `en`.
- The library does not speak gRPC.
- The `.proto` files belong to SMPTE. Keep their copyright notices.
