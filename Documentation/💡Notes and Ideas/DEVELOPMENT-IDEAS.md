# LIB.SMPTE2138 development ideas

Directions that the code and comments show. Work items are only in the monorepo `roadmap.htm`.

- **A consumer first.** `config.ini` says to set `enabled = true` in the same commit that names the first consumer, for example a Catena plugin.
- **The generated types are the asset.** All ST 2138 messages compile today; only one `Param` recipe uses them.
- **The service is waiting.** `CatenaService` is declared but has no generator. A gRPC host or client would need one (`SRC/build.rs`).
