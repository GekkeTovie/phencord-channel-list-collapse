# Phencord ChannelListCollapse

A plugin for [Phencord](https://github.com/aerosstube/phencord), the native Rust
client mod for Discord Phoenix. It collapses the channel list of a server and
the message input to give the chat more room.

ChannelListCollapse is included in Phencord 0.3.16 and later. This repository
keeps the plugin source and a prebuilt copy of its WebAssembly file.

## What it does

- **Channel list button** in the channel header: "Hide channel list" / "Show
  channel list". It only shows while a server is open.
- **Channel list shortcut** for the current server. The default is
  `Ctrl+Shift+Backspace`; the settings also offer `Ctrl+Alt+Backspace`, `F8`
  and Off.
- **Per-server memory**: each server remembers whether its channel list is
  collapsed, stored as `collapsed_guilds` (comma-separated server ids, at most
  512).
- **Message input button** in the channel header: "Hide message input" / "Show
  message input", with an option to turn the button off.
- **Message input shortcut**: Off by default; `F9`, `F10`, `F11` or `F12`.
  Collapsing the input lets the message list use the full height.
- **Global panel memory**: the message input state is stored as
  `collapsed_panels` (validated whitelist, at most 16).
- **Settings**: `Toggle Button`, `What to Collapse` (`Whole channel list
  column` or `Channel list only`), `Toggle Shortcut`, `Message Input Button`
  and `Message Input Shortcut`.

Direct messages, Favorites and Discover are never changed. The plugin uses no
network access and asks for these permissions: `LocalStore`, `UiSurface`,
`DynamicTheme`, `UiTapLayout` and `Keybind`.

## Host support and panel status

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

The CollapsibleUI panel matrix is in
[`docs/COLLAPSIBLE-UI-PLAN.md`](docs/COLLAPSIBLE-UI-PLAN.md). On Phencord
0.3.16 the supported panels are:

- **Channel list**: host column collapse (whole sidebar) or `UiOp::Hide` on
  `channel-list-box` (channel list only).
- **Message input**: `UiOp::Hide` on `composer-area`; the chat expands into the
  freed space.

The other nine panels from BetterDiscord CollapsibleUI (server list, members
list, user profile, window bar, call window, user area, search panel, forum
popout, activity panel) are marked **host needed**. Hiding their current nodes
leaves an empty column or strip, or in the case of the profile popout dismisses
the panel; the full matrix with live ids and evidence is in the plan document.
`DynamicTheme` is granted and registry CSS is generated with `clear_css()` on
disable, but Phencord 0.3.16 only compiles semantic color tokens and ignores
plugin element rules, so CSS does not hide panels on that version.

## Install

Use Phencord 0.3.16 or newer. ChannelListCollapse is bundled, so no file copy is
needed. Restart Phencord, then turn **ChannelListCollapse** on under **User
Settings > Phencord Settings > Plugins**.

The prebuilt files in `dist/` (`channel-list-collapse.wasm` and
`plugins-manifest.json`) are a clean build of this source. They can replace the
bundled plugin file for testing. On Windows the plugin folder is
`%LOCALAPPDATA%\Phencord\plugins`.

## Use

Open a server and click the chevron button in the channel header, or press
`Ctrl+Shift+Backspace`. The chat takes the freed width. Press the shortcut or
button again to restore the sidebar. Choose **Channel list only** in the plugin
settings if you want to keep the outer sidebar and user panel.

Click the message input button in the header, or enable a message input shortcut
and press it, to hide the input and give the message list the full height. Click
or press again to bring the input back.

## Limitations

- The full sidebar collapse needs the host support added in Phencord 0.3.16.
  Without it the plugin hides only the inner channel list.
- The sidebar layout hooks are checked for Discord Phoenix on Windows x86_64 and
  macOS. On Windows x86_64 the whole column collapses; on macOS and where the
  layout hooks are not available, the plugin falls back to hiding the channel
  list only, or does nothing where `UiTapLayout` is unavailable.
- Hiding the message input uses `UiOp::Hide`; it works on the tested Windows
  Phoenix build.
- Nine panels stay **host needed** (see the matrix). No hacks are used for them.
- Plugin CSS element rules are ignored by Phencord 0.3.16, so hover-expand and
  CSS-based collapse wait on host CSS support; width/height and resize options
  need host layout information.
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

For a public artifact, build with `RUSTFLAGS` path remapping
(`--remap-path-prefix=<user dir>=/home/builder` and
`--remap-path-prefix=<user dir>\.cargo=/cargo`) and check that the wasm has no
local paths or user name.

## Tests and live check

- `cargo test`: 27 plugin tests passed (registry, targets, state parse/save,
  toggles, keybind mapping and limit of 8, settings defaults, CSS generation and
  fallback, disable clear, channel-list regression).
- `cargo clippy --all-targets -- -D warnings` and `cargo +nightly fmt -- --check`
  in this repository: passed.
- Phencord checks on `0.3.16` (`0fc7405`): plugin crate `cargo test -p
  phencord-plugin-channel-list-collapse` (27 passed), `cargo clippy -p
  phencord-plugin-channel-list-collapse --all-targets -- -D warnings`, `cargo
  +nightly fmt -p phencord-plugin-channel-list-collapse -- --check`, `bash
  scripts/check-file-lines.sh` and `python scripts/check_plugin_docs.py` passed;
  `python scripts/test_site_docs.py` passed (4 tests). Full `cargo test
  --workspace` did not finish within the 5 minute command limit on this Windows
  machine, and `cargo +nightly fmt --all -- --check` reports CRLF newline style
  in untouched workspace files (Windows checkout); workspace clippy was not
  run.
- Live check on Windows x86_64 with Phencord 0.3.16 (`0fc7405`, Phoenix
  2.0.102204):
  - Channel list: header chevron and `set_sidebar_collapsed` collapse the whole
    sidebar; the chat spans from the rail to the right edge. Per-server store
    worked (the checked server id was added/removed in `collapsed_guilds`).
  - Message input: header button hid the composer and the message list expanded
    to the bottom; `F9` (configured through `shortcutMessageInput`) hid and
    reopened it; the state was saved in `collapsed_panels`.
  - Disable/enable: turning the plugin off restored the composer; turning it on
    collapsed it again from the stored state.
  - Narrow window: both header buttons stayed visible and usable at the
    smallest width the window allows (1096 px).
  - Probe: `set_css` returned `Ok(())` for element rules on member list,
    composer, rail and title bar, and none of them hid (CSS ineffective on
    0.3.16). No `ParentOf` targets are used.
  - Logs: no plugin errors during the final live run; the only warnings were the
    existing host `actions: missing 6 scan field(s)` notices.
- The rebuilt `dist/channel-list-collapse.wasm` (size 251040 bytes, sha256
  `e93b2e22874005ba6c4bcca859bef869e9851b39d4015dbecb8c6fedf4bc5976`) was built
  with path remapping and contains no local build paths or user name.
- Screenshots from the live checks are kept outside this public repository
  because they show private Discord chat content.
- Not tested: Linux and macOS hosts.

## Layout

- `src/lib.rs` - plugin logic, settings and manifest.
- `src/registry.rs` - panel registry, targets, store parsing, keybinds and CSS.
- `src/settings.rs` - settings struct and new panel options.
- `src/tests.rs` - unit tests using the Phencord SDK test harness.
- `docs/COLLAPSIBLE-UI-PLAN.md` - spike results and 11-panel matrix.
- `dist/` - built `channel-list-collapse.wasm` and `plugins-manifest.json`.
- `LICENSE` - MIT license.
