# Phencord ChannelListCollapse

A plugin for [Phencord](https://github.com/aerosstube/phencord), the native Rust
client mod for Discord Phoenix. It collapses the channel list of a server, the
server list (guild rail), the message input and user profile popouts to give
the chat more room.

ChannelListCollapse is included in Phencord 0.3.16 and later. This repository
keeps the plugin source and a prebuilt copy of its WebAssembly file.

## What it does

- **Channel list button** in the channel header: "Hide channel list" / "Show
  channel list". It only shows while a server is open.
- **Channel list shortcut** for the current server. The default is
  `Ctrl+Shift+Backspace`; all shortcuts use the shared `Ctrl+Shift` family
  (`Backspace`, `Delete`, `Enter`, `Tab`, `F8` to `F12`) or Off.
- **Per-server memory**: each server remembers whether its channel list is
  collapsed, stored as `collapsed_guilds` (comma-separated server ids, at most
  512).
- **Message input button** in the channel header: "Hide message input" / "Show
  message input", with an option to turn the button off.
- **Message input shortcut**: `Ctrl+Shift+F9` by default; the same shared
  `Ctrl+Shift` list or Off. Collapsing the input lets the message list use the
  full height.
- **Server list button** in the channel header: "Hide server list" / "Show
  server list". Uses the host rail collapse (`set_server_list_collapsed`) and
  falls back to `UiOp::Hide` plus CSS on `rail-nav` when the host hook is not
  available.
- **Server list shortcut**: `Ctrl+Shift+F8` by default; the same shared
  `Ctrl+Shift` list or Off. Old values keep working.
- **User profile button** in the channel header: "Hide user profile" / "Show
  user profile". While collapsed, user profile popouts stay hidden when opened
  and the header icon changes from the person (`User`) to a crossed-out eye
  (`EyeSlash`), so the toggle always has visible feedback.
- **User profile shortcut**: `Ctrl+Shift+F10` by default; the same shared
  `Ctrl+Shift` list or Off. Old values `f8` to `f12` and
  `ctrl-alt-backspace` keep working and map into the family.
- **Global panel memory**: server list, message input and user profile state
  is stored as `collapsed_panels` (validated whitelist, at most 16).
- **Settings**: short rows with one icon glyph and a helper line: `▾ Channel
  list`, `◧ Collapse target` (`Whole sidebar` or `List only`), `⌨ Channel
  list`, `▤ Server list`, `⌨ Server list`, `✎ Message input`, `⌨ Message
  input`, `◉ Profile popout`, `⌨ Profile popout`. The plugin emits header
  tooltip text with the active shortcut, but a live hover test on Phencord
  0.3.16 showed no native tooltip (see the live check below).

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

The server list needs the same kind of host support. The local upstream branch
adds `set-server-list-collapsed(collapsed: bool)` to `host-ui-tap` (same
grant). The host reuses the `sidebar_collapse` locator and hooks `rail()` to
return width 0 while collapsed; the sidebar width function subtracts the rail
width so the channel list moves left into the freed space. Release restores
the original rail width. Plugins hold the rail by owner id, clean up on
disable/trap, and get `Unavailable` when the hook is not active, in which case
the plugin falls back to `UiOp::Hide` on `rail-nav` (with CSS on 0.3.16 the
strip will stay). This host call is not in the upstream 0.3.16 release yet; the
built wasm in `dist/` must be used with a host from the same branch. Do not
load this build on a stock 0.3.16 host.

The host support and this plugin were added upstream in
[aerosstube/phencord#79](https://github.com/aerosstube/phencord/pull/79) and
released in Phencord 0.3.16.

The CollapsibleUI panel matrix is in
[`docs/COLLAPSIBLE-UI-PLAN.md`](docs/COLLAPSIBLE-UI-PLAN.md). On Phencord
0.3.16 plus the local host branch the supported panels are:

- **Channel list**: host column collapse (whole sidebar) or `UiOp::Hide` on
  `channel-list-box` (channel list only).
- **Server list**: host rail collapse (`set_server_list_collapsed`) or
  `UiOp::Hide`/CSS on `rail-nav` as fallback.
- **Message input**: `UiOp::Hide` on `composer-area`; the chat expands into the
  freed space.
- **User profile**: `UiOp::Hide` on `profile-popout`; the floating profile
  popout disappears and the chat underneath stays usable.

The other seven panels from BetterDiscord CollapsibleUI (members list, window
bar, call window, user area, search panel, forum popout, activity panel) are
marked **host needed**. A second live round tested `UiOp::Hide`,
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

Use Phencord 0.3.16 with the local host branch (`upstream`) or a newer release
that includes `set-server-list-collapsed` and `set-header-row-native`. Restart
Phencord, then turn **ChannelListCollapse** on under **User Settings > Phencord
Settings > Plugins**. On stock Phencord 0.3.16 the bundled plugin still works
for the channel list, message input and profile popout; the wasm from this
branch needs the matching host DLL because it imports the new host calls.
Without that DLL the branch wasm cannot load on stock 0.3.16. On a host that
has the interface but refuses `set-header-row-native`, the plugin leaves the
native profile button in place and the rest keeps working.

The prebuilt files in `dist/` (`channel-list-collapse.wasm` and
`plugins-manifest.json`) are a clean build of this source. They can replace the
bundled plugin file for testing. On Windows the plugin folder is
`%LOCALAPPDATA%\Phencord\plugins`.

## Use

Open a server and click the chevron button in the channel header, or press
`Ctrl+Shift+Backspace`. The chat takes the freed width. Press the shortcut or
button again to restore the sidebar. Choose **Channel list only** in the plugin
settings if you want to keep the outer sidebar and user panel.

Click the globe button in the header, or press `Ctrl+Shift+F8`, to hide the
server list on the left. The channel list moves left and the chat takes the
freed width. Click or press again to bring the server list back.

Click the message input button in the header, or press its shortcut
(`Ctrl+Shift+F9` by default), to hide the input and give the message list the
full height. Click or press again to bring the input back.

In a direct message the native two-people profile button is moved into the
plugin header row: `[globe] [two people] [wand]`. In a server Discord has no
native profile button in the channel header, so the row is
`[chevron] [globe] [wand]`. Click the native two-people button to open the
profile. Press `Ctrl+Shift+F10` to hide or show the profile panel; the plugin
also adds `#dm-profile-aside` to its hide rule for Discord's docked DM profile.

## Limitations

- The full sidebar collapse needs the host support added in Phencord 0.3.16.
  Without it the plugin hides only the inner channel list.
- The sidebar layout hooks are checked for Discord Phoenix on Windows x86_64 and
  macOS. On Windows x86_64 the whole column collapses; on macOS and where the
  layout hooks are not available, the plugin falls back to hiding the channel
  list only, or does nothing where `UiTapLayout` is unavailable.
- Hiding the message input and the profile popout uses `UiOp::Hide` plus the
dynamic hide rule for `dm-profile-aside`; both work on the tested Windows
Phoenix build.
- The plugin adds no profile button of its own. It moves Discord's native
  `tb-members` profile button into its header row in direct messages (the same
  automation id is the member-list button in a server and stays there). The
  move needs the `set-header-row-native` host call from the local host branch.
- The server list rail collapse needs the local `set-server-list-collapsed`
  host call. On a host without that hook the plugin hides only the rail node
  and an empty strip can stay.
- Seven panels stay **host needed** (see the matrix). No hacks are used for
  them.
- Plugin CSS element rules are ignored by Phencord 0.3.16, so hover-expand and
  CSS-based collapse wait on host CSS support; width/height and resize options
  need host layout information.
- If a future Phoenix build changes the checked byte signatures, the host
  disables the layout hooks without touching the binary; the plugin then only
  hides the inner nodes.

## Build

Requirements: Rust with the `wasm32-unknown-unknown` target and the local
upstream Phencord checkout (`../upstream`) with the server-list host hook.
`Cargo.toml` points at `../upstream/crates/phencord-sdk` for that reason; switch
it back to the git tag when the host change lands upstream.

```sh
rustup target add wasm32-unknown-unknown

# Run the plugin unit tests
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

- `cargo test`: 30 plugin tests passed (registry, targets, state parse/save,
  toggles, shared `Ctrl+Shift` family, legacy value mapping, readable labels,
  tooltips with shortcut, keybind limit of 8, CSS generation and fallback,
  disable clear, channel-list, server-list, message-input and profile
  regression, including server-list host call and `Hide` fallback).
- `cargo clippy --all-targets -- -D warnings` and `cargo +nightly fmt -- --check`
  in this repository: passed.
- Phencord checks on `0.3.16` (`0fc7405`) plus the local host branch: plugin
  crate `cargo test -p phencord-plugin-channel-list-collapse` (30 passed),
  `cargo test -p phencord-host --lib sidebar_collapse`, `cargo clippy -p
  phencord-plugin-channel-list-collapse --all-targets -- -D warnings`, `cargo
  +nightly fmt -p phencord-plugin-channel-list-collapse -- --check`, `bash
  scripts/check-file-lines.sh`, `python scripts/check_plugin_docs.py` and
  `python scripts/test_site_docs.py` passed. Full `cargo test --workspace` did
  not finish within the 5 minute command limit on this Windows machine, and
  `cargo +nightly fmt --all -- --check` reports CRLF newline style in untouched
  workspace files (Windows checkout); workspace clippy was not run.
- Round 4 live check on Windows x86_64 with Phencord 0.3.16 (`0fc7405`, Phoenix
  2.0.102204), with the plugin loaded as an override from
  `%LOCALAPPDATA%\Phencord\plugins\channel-list-collapse.wasm`:
  - Settings modal: the ChannelListCollapse plugin card opened the config modal.
    The rows showed the short icon labels (`▾ Channel list`, `◧ Collapse
    target`, `⌨ Channel list`, `✎ Message input`, `⌨ Message input`, `◉ Profile
    popout`, `⌨ Profile popout`). The shortcut dropdown listed `Off` and the
    `Ctrl+Shift+...` choices. Selecting `Ctrl+Shift+Delete` wrote
    `plugin_settings.channelListCollapse.shortcut: "ctrl-shift-delete"` to
    `config.json`; pressing `Ctrl+Shift+Delete` then collapsed and reopened the
    sidebar. After restoring the backup config, the default
    `Ctrl+Shift+Backspace` also collapsed and reopened it.
  - Channel list: header chevron collapsed the whole sidebar (chat spans from
    the rail to the right edge) and opened it again. Both the default shortcut
    and the changed shortcut added/removed the current server id in
    `collapsed_guilds`.
  - Message input: header button and `Ctrl+Shift+F9` both hid the composer and
    let the message list fill the height; both again restored the composer.
    Each change wrote `collapsed_panels: "message-input"` and then emptied it.
  - User profile: opening a member profile showed the user button in the header.
    `Ctrl+Shift+F10` hid the open popout (`collapsed_panels: "profile"`) and
    showed it again on the next press (empty). The header button also hid it and
    stored `profile`; pressing the button off cleared the store, and clicking
    the member again opened the popout visibly. This matches the documented
    button behaviour (the same click that turns hiding off cannot reopen a
    popout it dismissed).
  - Logs: hot reload synced with `active=4`, `rejected=0`, and no plugin errors.
  - Tooltips: the shortcut text is covered by unit tests (`Hide channel list
    (Ctrl+Shift+Backspace)`, `Hide message input (Ctrl+Shift+F9)`, `Hide user
    profile (Ctrl+Shift+F10)`). Live check on 2026-12-31 in Phencord 0.3.16:
    hovering each of the three header buttons for 5 s with the real mouse
    highlighted the icon, but no native tooltip appeared. A vanilla header bell
    showed its tooltip (`Meldinginstellingen`) with the same hover script, so
    the hover input worked. The host does not wrap the injected buttons in the
    native `mana-tooltip-hover` element. Evidence: `r4_tooltip_live_channel*`,
    `r4_tooltip_live_profile*`, `r4_tooltip_live_message*` and control
    `r4_tooltip_control_bell*` in the temp `probe_tools` folder.
  - Config and store were restored to the pre-test backup afterwards.
- Round 5 live check on 2026-12-31 (Phencord 0.3.16, Phoenix
  `2.0.102204`, Windows x64; custom host `phencord.dll` sha256
  `58477af75a736167d0555564972aaa764295b834bdcb38dc021d310cbd0f3e58`, override
  plugin in `%LOCALAPPDATA%\Phencord\plugins`; window 1568x1080 at -8,0):
  - Log showed `sidebar_collapse: hooks active` after enable, with no plugin
    errors.
  - Server list: header globe button at about (1507, 106) hid the rail
    completely and shifted the channel sidebar to x=0; store changed to
    `collapsed_panels: "server-list"`. A second click restored the rail and
    emptied the store. `Ctrl+Shift+F8` from the running app did the same:
    collapsed (store `server-list`), pressed again restored it (empty). The
    config modal showed the `▤ Server list` toggle on and the `⌨ Server list`
    dropdown at `Ctrl+Shift+F8`. The server-list button highlighted on hover;
    as with the other injected buttons, no native tooltip appeared.
  - Profile icon: after opening a member profile the person button appeared in
    the header. Clicking it with no popup open set `collapsed_panels: "profile"`
    and swapped the icon from `User` to `EyeSlash`; opening a member profile
    then kept the popout hidden. Clicking the crossed-eye icon turned hiding
    off (`collapsed_panels: ""`) and swapped back to `User`. With a profile
    open, clicking the person icon closed the popout, stored `profile` and
    swapped to `EyeSlash`. `Ctrl+Shift+F10` toggled the same state and icon.
  - Config was unchanged and the store was restored from the pre-test backup
    afterwards (the plugin had left it empty after the last hotkey toggle).
  - Evidence screenshots in the temp `probe_tools` folder: `r5_guild.png`,
    `r5_rail_collapsed.png`, `r5_rail_open_again.png`,
    `r5_hotkey_collapsed.png`, `r5_config_modal.png`, `r5_profile_open.png`,
    `r5_profile_icon_clicked_hdr.jpg`, `r5_profile_hidden_opened_preview.jpg`,
    `r5_profile_hidden_click1_hdr.jpg`, `r5_profile_open_then_icon_hdr.jpg`,
    `r5_profile_hotkey_hdr.jpg`.
- The rebuilt `dist/channel-list-collapse.wasm` (size 265153 bytes, sha256
  `3c5059668ea38d59fe707804d44c5bf8759717f58060db851d3972b4df52f5c4`) was
  built with path remapping and contains no local build paths or user name
  (0 matches for `TovieIT`, `Users`, `Projects` or `.cargo`).
- Screenshots from the live checks are kept outside this public repository
  because they show private Discord chat content (round 4 files `r4_*`, round 5
  files `r5_*` in the system temp `probe_tools` folder).
- Not tested: Linux and macOS hosts; and the seven host-needed panels (no host
  support yet). Native tooltips for the plugin header buttons do not show on
  Phencord 0.3.16; this needs host work.

## Layout

- `src/lib.rs` - plugin logic, settings and manifest.
- `src/registry.rs` - panel registry, targets, store parsing, keybinds and CSS.
- `src/settings.rs` - settings struct and new panel options.
- `src/tests.rs` - unit tests using the Phencord SDK test harness.
- `docs/COLLAPSIBLE-UI-PLAN.md` - live findings, 11-panel matrix and proposed
  host hooks.
- `dist/` - built `channel-list-collapse.wasm` and `plugins-manifest.json`.
- `LICENSE` - MIT license.
