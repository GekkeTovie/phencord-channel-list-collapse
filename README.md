# Phencord ChannelListCollapse

A plugin for [Phencord](https://github.com/aerosstube/phencord), the native Rust
client mod for Discord Phoenix. It collapses the channel list of a server, the
message input and user profile popouts to give the chat more room.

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
- **User profile button** in the channel header: "Hide user profile" / "Show
  user profile". While collapsed, user profile popouts stay hidden when opened.
- **User profile shortcut**: Off by default; `F8` to `F12`.
- **Global panel memory**: message input and user profile state is stored as
  `collapsed_panels` (validated whitelist, at most 16).
- **Settings**: `Toggle Button`, `What to Collapse` (`Whole channel list
  column` or `Channel list only`), `Toggle Shortcut`, `Message Input Button`,
  `Message Input Shortcut`, `User Profile Button` and `User Profile Shortcut`.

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
- **User profile**: `UiOp::Hide` on `profile-popout`; the floating profile
  popout disappears and the chat underneath stays usable.

The other eight panels from BetterDiscord CollapsibleUI (server list, members
list, window bar, call window, user area, search panel, forum popout, activity
panel) are marked **host needed**. A second live round tested `UiOp::Hide`,
`UiOp::RemoveChild` and `UiTarget::ParentOf` depth 1-4 on the current nodes and
took snapshots in server, DM, search and profile contexts. Hiding the current
nodes removes the panel content but leaves its column or strip in place, or
`ParentOf` blanks large parts of the app; the call, forum and activity views
have no stable container id. The full matrix, tried approaches and proposed
host hooks are in the plan document. `DynamicTheme` is granted and registry CSS
is generated with `clear_css()` on disable, but Phencord 0.3.16 only compiles
semantic color tokens and ignores plugin element rules, so CSS does not hide
panels on that version.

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

Click a member to open a profile, then click the user button in the header to
hide profile popouts. Opening another profile keeps it hidden; click the button
again and open a profile to see it. A click on the header button also closes a
profile that is open at that moment, so turn the state off first, then open the
profile again.

## Limitations

- The full sidebar collapse needs the host support added in Phencord 0.3.16.
  Without it the plugin hides only the inner channel list.
- The sidebar layout hooks are checked for Discord Phoenix on Windows x86_64 and
  macOS. On Windows x86_64 the whole column collapses; on macOS and where the
  layout hooks are not available, the plugin falls back to hiding the channel
  list only, or does nothing where `UiTapLayout` is unavailable.
- Hiding the message input and the profile popout uses `UiOp::Hide`; both work
  on the tested Windows Phoenix build.
- The profile header button flips the hide state; it cannot reopen a popout that
  the same click dismissed. There is no separate open-profile command in the API.
- Eight panels stay **host needed** (see the matrix). No hacks are used for
  them.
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

- `cargo test`: 28 plugin tests passed (registry, targets, state parse/save,
  toggles, keybind mapping and limit of 8, settings defaults, CSS generation and
  fallback, disable clear, channel-list and profile regression).
- `cargo clippy --all-targets -- -D warnings` and `cargo +nightly fmt -- --check`
  in this repository: passed.
- Phencord checks on `0.3.16` (`0fc7405`): plugin crate `cargo test -p
  phencord-plugin-channel-list-collapse` (28 passed), `cargo clippy -p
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
  - User profile: after opening a profile the user button appeared in the
    header. Clicking it closed the open profile and stored
    `collapsed_panels: "profile"`. Clicking the same member again kept the
    popout hidden. Clicking the button off stored `collapsed_panels: ""`, and
    the next profile opened visibly again. The hidden popout did not stop a
    channel click from switching channels.
  - Disable/enable: turning the plugin off restored the composer; turning it on
    collapsed it again from the stored state.
  - Narrow window: both earlier header buttons stayed visible and usable at the
    smallest width the window allows (1096 px); the user profile button sits at
    the far right of the header row and was usable at full size (narrow width
    was not re-measured with three buttons this round).
  - Probe: `set_css` returned `Ok(())` for element rules on member list,
    composer, rail and title bar, and none of them hid (CSS ineffective on
    0.3.16). `Hide`, `RemoveChild` and `ParentOf` tests are recorded in the plan
    document; no `ParentOf` targets are used in the plugin.
  - Logs: no plugin errors during the final live run after the probe was
    disabled.
- The rebuilt `dist/channel-list-collapse.wasm` (size 254572 bytes, sha256
  `b27a4eb52ecf4ae285df5b16c823647bf5180c2142d770a8101eaba15e60208c`) was built
  with path remapping and contains no local build paths or user name.
- Screenshots from the live checks are kept outside this public repository
  because they show private Discord chat content.
- Not tested: Linux and macOS hosts.

## Layout

- `src/lib.rs` - plugin logic, settings and manifest.
- `src/registry.rs` - panel registry, targets, store parsing, keybinds and CSS.
- `src/settings.rs` - settings struct and new panel options.
- `src/tests.rs` - unit tests using the Phencord SDK test harness.
- `docs/COLLAPSIBLE-UI-PLAN.md` - live findings, 11-panel matrix and proposed
  host hooks.
- `dist/` - built `channel-list-collapse.wasm` and `plugins-manifest.json`.
- `LICENSE` - MIT license.
