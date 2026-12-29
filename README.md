# Phencord ChannelListCollapse

A plugin for [Phencord](https://github.com/aerosstube/phencord), the native Rust
client mod for Discord Phoenix. It collapses the channel list of a server to give
the chat more room.

ChannelListCollapse is included in Phencord 0.3.16 and later. This repository
keeps the plugin source and a prebuilt copy of its WebAssembly file.

## What it does

- **Toggle button** in the channel header: "Hide channel list" / "Show channel
  list". It only shows while a server is open.
- **Shortcut** for the current server. The default is `Ctrl+Shift+Backspace`.
  The settings also offer `Ctrl+Alt+Backspace`, `F8` and Off.
- **Per-server memory**: each server remembers whether its channel list is
  collapsed. The choice is stored in the plugin's own store as
  `collapsed_guilds` (comma-separated server ids, at most 512).
- **Settings**: `Toggle Button`, `What to Collapse` (`Whole channel list column`
  or `Channel list only`) and `Toggle Shortcut`.

Direct messages, Favorites and Discover are never changed. The plugin uses no
network access and asks for these permissions: `LocalStore`, `UiSurface`,
`UiTapLayout` and `Keybind`.

## Host support

A whole-sidebar collapse needs Phencord host support. The outer sidebar is a
`SidebarResize` pane, not a GPUI element with an id, so a plugin alone can only
hide the inner nodes and leaves the sidebar column in place.

Phencord 0.3.16 adds the ABI v3 call `set-sidebar-collapsed(collapsed: bool)` to
`host-ui-tap` (grant `ui-tap-layout`). While collapsed, the host answers the
`width` function of Discord's `SidebarResize` with the server-rail width and
gates the resize handle. The saved sidebar width is never changed, so expanding
restores the old width. The host hooks are installed when the plugin asks for a
collapse and are checked against the pinned Phoenix build first. If the host
cannot install the hooks, the plugin hides only the inner channel list.

The host support and this plugin were added upstream in
[aerosstube/phencord#79](https://github.com/aerosstube/phencord/pull/79) and
released in Phencord 0.3.16.

## Install

Use Phencord 0.3.16 or newer. ChannelListCollapse is bundled, so no file copy is
needed. Restart Phencord, then turn **ChannelListCollapse** on under **User
Settings > Phencord Settings > Plugins**.

The prebuilt files in `dist/` (`channel-list-collapse.wasm` and
`plugins-manifest.json`) are a clean build from the merged upstream source. They
can replace the bundled plugin file for testing, or be installed on a host that
has the sidebar collapse call without bundling this plugin. On Windows the
plugin folder is `%LOCALAPPDATA%\Phencord\plugins`.

## Use

Open a server and click the chevron button in the channel header, or press
`Ctrl+Shift+Backspace`. The chat takes the freed width. Press the shortcut or
button again to restore the sidebar. Choose **Channel list only** in the plugin
settings if you want to keep the outer sidebar and user panel.

## Limitations

- The full sidebar collapse needs the host support added in Phencord 0.3.16.
  Without it the plugin hides only the inner channel list.
- The sidebar layout hooks are checked for Discord Phoenix on Windows x86_64 and
  macOS. On Windows x86_64 the whole column collapses; on macOS and where the
  layout hooks are not available, the plugin falls back to hiding the channel
  list only, or does nothing where `UiTapLayout` is unavailable.
- Direct messages, Favorites and Discover are left alone.
- If a future Phoenix build changes the checked byte signatures, the host
  disables the layout hooks without touching the binary; the plugin then only
  hides the inner nodes.

## Build

Requirements: Rust with the `wasm32-unknown-unknown` target and an upstream
Phencord checkout at version 0.3.16 or newer.

```sh
rustup target add wasm32-unknown-unknown

# Clone the upstream Phencord release that includes the host support
git clone --branch v0.3.16 --depth 1 https://github.com/aerosstube/phencord.git phencord

# Run the plugin unit tests (fetches phencord-sdk at v0.3.16 from Cargo.toml)
cargo test

# Build the WebAssembly component and plugins-manifest.json into dist/
cd phencord
cargo run --release -p phencord-wasm-build -- \
  --plugin channel-list-collapse \
  --manifest-path ../phencord-channel-list-collapse/Cargo.toml \
  --out ../phencord-channel-list-collapse/dist
```

## Tests and live check

- `cargo test`: 17 plugin tests passed.
- `cargo clippy --all-targets -- -D warnings` and `cargo +nightly fmt --
  --check` in this repository: passed.
- Phencord checks on `0.3.16` (`0fc7405`): `cargo test --workspace`, `cargo
  clippy --workspace --all-targets -- -D warnings`, `cargo +nightly fmt --all --
  --check`, `bash scripts/check-file-lines.sh`, `python3
  scripts/check_plugin_docs.py` and `python3 scripts/test_site_docs.py`: passed.
- Live check on Windows x86_64 with the official Phencord 0.3.16 release
  (`0fc7405`, Discord Phoenix 2.0.102204): the header button and
  `Ctrl+Shift+Backspace` collapse and expand the whole sidebar, and the
  collapsed chat spans from the server rail to the right edge with no empty
  strip. The choice is kept per server (one server stayed collapsed while
  another opened expanded), and after a restart the collapsed server opened
  collapsed again. Turning the plugin off in the config restored the channel
  list without a restart, and turning it on collapsed the list again. The log
  shows `sidebar_collapse: hooks active` and no plugin or sidebar errors.
- The rebuilt `dist/channel-list-collapse.wasm` (sha256
  `8337b694e3ff014d89f6069034e1b2f1b743660d9711481b69f77a9dd60234f8`) was also
  loaded in the same Phencord 0.3.16 install and collapsed the remembered
  server.
- The dist artifact is built with path remapping and contains no local build
  paths.
- Screenshots from the live check are kept outside this public repository
  because they show private Discord chat content.

## Layout

- `src/lib.rs` - plugin logic, settings and manifest.
- `src/tests.rs` - unit tests using the Phencord SDK test harness.
- `dist/` - built `channel-list-collapse.wasm` and `plugins-manifest.json`.
- `LICENSE` - MIT license.
