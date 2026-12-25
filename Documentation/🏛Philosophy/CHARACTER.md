# LIB.SMPTE2138 character

## What it cares about

That what the code claims is what it sends. The crate is honest about being dormant and switches itself off on the bus: "the bus must not advertise ST 2138 as a live protocol" (`SRC/config.ini`).

## Its voice

- "The requirement was already paid for; only the assertion was being withheld." (`SRC/build.rs`).
- "a device was told a float parameter existed and never what it read" (`SRC/src/codec.rs`, on `parameter_for`).
- "a function asserting 2 + 2 as the crate's public entry point misrepresented the crate as unimplemented" (`SRC/src/lib.rs`).
- "`#![allow(unsafe_op_in_unsafe_fn)]` ... is not this crate's code" (`SRC/src/lib.rs`): one lint, named, not blanketed.

## Odd choices and their scars

| Choice | Scar |
|---|---|
| Proto compile is always on. | With it behind the feature, the one real check was recorded `skipped` by default (`build.rs`). |
| No port in the config. | `127.0.0.1:50051` was written there and nothing read it (`config.ini`). |
| Tests pin the enum numbers. | A "tidy" edit of `param.proto` would change the wire with no Rust change (`codec.rs`, tests). |
| A comment in `codec.rs` still says `oaComSMPTE2138/...` with "via Gemini". | It is the trace of where the file came from. |
