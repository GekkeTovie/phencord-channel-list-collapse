# Phencord ChannelListCollapse

A plugin for [Phencord](https://github.com/aerosstube/phencord), the native Rust
client mod for Discord Phoenix. It collapses the channel list of a server to give
the chat more room.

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

Direct messages are never changed. The plugin uses no network access and asks
for these permissions: `LocalStore`, `UiSurface`, `UiTapLayout` and `Keybind`.

## Host support

A whole-sidebar collapse needs Phencord host support. The outer sidebar is a
`SidebarResize` pane, not a GPUI element with an id, so a plugin alone can only
hide the inner nodes and leaves the sidebar column in place.

The host support adds the ABI v3 call `set-sidebar-collapsed(collapsed: bool)`
to `host-ui-tap` (grant `ui-tap-layout`). While collapsed, the host reports the
server-rail width to the sidebar layout paths and gates the resize handle. The
saved sidebar width is never changed, so expanding restores the old width. Every
signature is checked against the pinned Phoenix build before a hook is installed.
The current implementation targets Discord Phoenix on Windows x86_64.

This host support is offered upstream in
[aerosstube/phencord#79](https://github.com/aerosstube/phencord/pull/79) and
lives in the branch `feat/channel-list-collapse` of
[GekkeTovie/phencord](https://github.com/GekkeTovie/phencord). A normal
upstream Phencord release does not have the new host call yet; there the plugin
falls back to hiding only the inner channel list and keeps the user panel
visible.

## Install

Build or download `channel-list-collapse.wasm` and copy it into the Phencord
`plugins` folder:

- Windows: `%LOCALAPPDATA%\Phencord\plugins\channel-list-collapse.wasm`

Use a Phencord build with the host support described above. For the full
sidebar collapse on Windows x86_64, that means building the fork branch or the
merged upstream release. Restart Phencord, then turn **ChannelListCollapse** on
under **User Settings > Phencord Settings > Plugins**.

A prebuilt copy from this repository is in `dist/`:
`channel-list-collapse.wasm` and `plugins-manifest.json`. The artifact in `dist/`
is a clean build from the Phencord workspace and contains no local build paths.

## Use

Open a server and click the chevron button in the channel header, or press
`Ctrl+Shift+Backspace`. The chat takes the freed width. Press the shortcut or
button again to restore the sidebar. Choose **Channel list only** in the plugin
settings if you want to keep the outer sidebar and user panel.

## Limitations

- The full sidebar collapse needs Phencord with the host support from the pull
  request. Without that support the plugin hides only the inner channel list,
  so the user panel and controls stay visible.
- The full sidebar layout hooks are validated for Discord Phoenix on Windows
  x86_64. On other systems the host compiles a safe stub and the plugin falls
  back to hiding the inner channel list only, or does nothing where
  `UiTapLayout` is unavailable.
- Direct messages are left alone.
- If a future Phoenix build changes the checked byte signatures, the host
  disables the layout hooks without touching the binary; the plugin then only
  hides the inner nodes.

## Build

Requirements: Rust with the `wasm32-unknown-unknown` target and a Phencord
checkout with the host support.

```sh
rustup target add wasm32-unknown-unknown

# Clone the Phencord fork with the host support next to this repository
git clone -b feat/channel-list-collapse https://github.com/GekkeTovie/phencord.git phencord

# Run the plugin unit tests (fetches phencord-sdk from the branch in Cargo.toml)
cargo test

# Build the WebAssembly component and plugins-manifest.json into dist/
cd phencord
cargo run --release -p phencord-wasm-build -- \
  --plugin channel-list-collapse \
  --manifest-path ../phencord-channel-list-collapse/Cargo.toml \
  --out ../phencord-channel-list-collapse/dist
```

After the upstream pull request is merged, point the `phencord-sdk` dependency
in `Cargo.toml` at the upstream `main` branch and use an upstream Phencord
checkout for the build.

## Tests and live check

- `cargo test`: 12 plugin tests passed.
- `python scripts/check_plugin_docs.py` in Phencord: 142 built-in plugins listed.
- Plugin table and inventory checks in Phencord: passed.
- Live check on Windows x86_64 with Phencord 0.3.15 beta (`da574f5`) and Discord
  Phoenix 2.0.102170: shortcut and header button toggle the sidebar, and the
  collapsed chat spans from the server rail to the right edge with no empty
  strip or blank area; expanding restores the previous layout.
- An earlier host build (0.3.13) was also checked with an active stream and
  call panel: collapsing kept the chat readable with no blank or transparent
  window. On 0.3.14 the call panel could not be reopened because no stream was
  active; the voice-connected view was checked without the picture-in-picture
  panel.
- Screenshots from the live check are kept outside this public repository
  because they show private Discord chat content.

## Layout

- `src/lib.rs` - plugin logic, settings and manifest.
- `src/tests.rs` - unit tests using the Phencord SDK test harness.
- `dist/` - built `channel-list-collapse.wasm` and `plugins-manifest.json`.
- `LICENSE` - MIT license.
