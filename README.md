# APK:lib:SMPTE2138

SMPTE ST 2138 (CCM / protobuf), as a Rust library.

| | |
|---|---|
| **Recipe** | none — a library, not a container: it is linked into the binaries that use it |
| **Source** | `SRC/` (this repository — https://github.com/LikeDotAudio/APK.plugin.protocol.SMPTE2138.git) — `apkaudio-smpte2138` (feature `python` for oaRustCore); `proto/` and `build.rs` — prost-build, so a build needs `protoc` |
| **Used by** | the orchestrator and oaRustCore; a member of the plugin workspace (the plugin image installs `protobuf-compiler` for it) |
| **Workspace** | `APK:plugins:Build/SRC/Cargo.toml` |

Has a `config.ini` (`[smpte2138]`). Was `APK:BareMetal/PLUGINS/PLUGIN:protocol:SMPTE2138`.

---

*© 2026 — Written & Maintained by Anthony P. Kuzub. MIT Licence.*
