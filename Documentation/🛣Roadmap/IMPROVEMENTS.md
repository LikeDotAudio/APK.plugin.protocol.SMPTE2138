# 🛣 Improvements — LIB.SMPTE2138 (from the 2026-10-30 architecture audit)

What this repo should change to meet the standard, most valuable first. Source: [🔍Audits/ARCHITECTURE-AUDIT.md](../%F0%9F%94%8DAudits/ARCHITECTURE-AUDIT.md).
← [Roadmap](INDEX.md)

Delivered items are recorded in [🌍Publishing/DELIVERY.md](../%F0%9F%8C%8DPublishing/DELIVERY.md).

| # | Improvement | Category | Effort (S/M/L) | Evidence |
|---|---|---|---|---|
| 1 | Make the crate standalone: drop `workspace =`, set its own edition, take `apkaudio-contracts` by `sdk-v0.5` tag — and leave the DISCOVERY.Engine `members` (the dormant decision). **Waiting on DISCOVERY.Engine (handoff filed):** both halves must land together (a crate naming `package.workspace` that the workspace no longer lists fails to build, and vice versa); the LIB side is a ready, verified patch | Coupling | S | `SRC/Cargo.toml:2,8` |
| 2 | Tag releases (`v0.1.0`) once standalone, so a future consumer pins one. **Needs owner:** push + publish the tag | Change management | S | `SRC/Cargo.toml:4` |
