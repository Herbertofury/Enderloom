# Native research split host

This Rust library owns Enderloom's divider, workspace focus, and page slot. It does not implement a second browser. The local CLI verifies one retained [Noxviola](https://github.com/Herbertofury/Noxviola/blob/main/docs/SHARED-BROWSER-TECHNOLOGY.md) host-surface capture. It cannot open a URL, launch a browser, sign in, start a game, or authorize an install. The shipping app does **not** use this host yet.

## Reproduce from the repository root

Use Rust 1.88+ and the checked-in lock. Add `--offline` with a populated Cargo cache.

```sh
cargo test --locked --manifest-path native/browser-host/Cargo.toml
cargo clippy --locked --manifest-path native/browser-host/Cargo.toml --all-targets -- -D warnings
cargo run --locked --manifest-path native/browser-host/Cargo.toml -- capabilities --json
cargo run --locked --manifest-path native/browser-host/Cargo.toml -- verify-frame --json PATH_TO_REVIEWED_CAPTURE
```

The capture is not part of this repository. If unavailable, record the frame test as **not run**. A successful capability query is not a frame test. Exit 0 indicates success, 1 refused input, 2 usage error. Errors never echo paths or frame contents. No upload, daemon, or user profile.

## Host contract

- One `Split` per workspace. Supply physical dimensions and the saved left fraction. Map pointer down/move/up to `begin`, `moved`, `release`. Call `preview` once per display frame, not per pointer event. Redraw only when requested. Persist `saved_ratio()` and `browser()` **only** for an update with `save`. Never persist drag previews.
- Send pointer cancellation and lost capture to `cancel` with the owning pointer ID, not the cancellation coordinates. Escape cancels; blur rolls back without stealing focus. Arrows step 2%, Shift+arrows 8%, Home/End request 25/75% subject to pane bounds, Space or double-click resets, Enter or context click swaps. Return focus to the reported target.
- Request a one-use `ticket` from the destination split. Reject other owners even when both wire labels are `P1`. Layout changes revoke outstanding tickets, including a drag canceled back to the original size. Invalidate on disconnect; replace the split on navigation, detachment, reassignment, or a new window layout.
- Replay is limited to the producer's authored `night-archive-catalog-v1`, `noxviola.host-surface.v1`, request 1, 960×640 at scale 1 and zero scroll. The reviewed producer module SHA-256 is `ff5121b249f6c132a981db00b2a0c6a5f8d73d11d43cedd7ac9f4b2bcc901609`. The full finite file digest in `src/surface.rs` binds its precise header, LF and RGBA bytes. No general-purpose parser, live pipe reads, fallback renderer, page actions or private capture data. The CLI rechecks all 614,400 pixel values on both sides of an 18 px divider and verifies that every workspace and divider pixel remains untouched.

**Before production use:** connect a reviewed native Rust Noxviola interactive surface, not this file verifier or a system webview. Exercise real Full/Split, layout recovery, pointer and keyboard focus, account isolation, provider login, downloads, media, translation, accessibility, DPI and equal-work responsiveness. No fixture alone proves that migration.
