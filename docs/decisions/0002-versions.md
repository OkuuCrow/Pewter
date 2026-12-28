# 0002: Versions

Checked on 2026-12-28 with the crates.io API, `git ls-remote`, and the
wayland-protocols release list.

| What | Version | State |
|---|---|---|
| Rust | 1.100.1, edition 2024 | in use |
| iced (COSMIC fork) | git `0fd022eb` | built and tested, see 0001 |
| serde | 1.0.230 | in use |
| toml | 1.2.3 | in use |
| wayland-client | 0.31 | used by the test mouse |
| wayland-protocols-wlr | 0.3.12 | used by the test mouse |
| Smithay | git `907cdaa774f9d7d62a2767a4de98bd4c6780df12` (2026-12-22) | chosen for milestone 1, **not built yet** |
| wayland-protocols (upstream XML) | 1.50 | reference |
| zbus | 6.9.0 (released 2026-12-28) | chosen, not used yet |
| calloop | 0.14.5 | chosen, not used yet |
| tracing | 0.1.45 | chosen, not used yet |
| alacritty_terminal | 0.26.0 | chosen, not used yet |
| rusqlite | 0.44.0 | chosen, not used yet |
| resvg | 0.51.0 | chosen, not used yet |

Smithay 0.7.1 is on crates.io (2026-12-16). We pin a git commit as
planned. The pin goes in `Cargo.toml` as `rev =`, not only in `Cargo.lock`.
