# Delivery — LIB.SMPTE2138

## Build and test

Needs `protoc` on the host (`apt-get install protobuf-compiler`).

```sh
cd PODS/POD.THICK/DISCOVERY.Engine/SRC
cargo test  -p apkaudio-smpte2138                     # 8 tests: 4 codec, 4 self test
cargo build -p apkaudio-smpte2138 --features python   # the PyO3 half
```

Checked 2026-10-30: 8 passed; the `python` build finishes.

## Where it lands

| Destination | How |
|---|---|
| `node-baremetal:local` (container `Node-BareMetal`) | `NODE.BareMetal/Docker/Dockerfile` copies `LIBRARY/LIB.SMPTE2138/SRC` and installs `protobuf-compiler`; linked with `python` into oaRustCore, which `apkaudio-orchestrator` depends on. `config.ini` is staged to `/app/APK:DOCKERS/APK:BareMetal/LIB.SMPTE2138/config.ini`. |
| plugin builder image (`DISCOVERY.Engine/Docker/Dockerfile`) | compiled as a workspace member (also installs `protobuf-compiler`); no plugin binary uses it |
| GitHub | `https://github.com/LikeDotAudio/APK.plugin.protocol.SMPTE2138.git`, a monorepo submodule; pushed by `.apk.scripts/deploy_all.py` |

No live URL; on the bus, `APK.audio/System/Protocols/smpte2138/config` (retained).

## Not automated

- No CI runs the tests; the root `.github/workflows/ci.yml` only deploys the web site.
- A running node picks up a change only after an operator rebuilds `Node-BareMetal`.
