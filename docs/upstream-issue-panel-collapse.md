# `feat(host-ui-tap): add panel collapse hooks for CollapsibleUI panels`

Labels suggestion: `enhancement`, `plugins`, `core`

---

## Problem

ChannelListCollapse can collapse four panels of the Discord UI on Phencord
0.3.16 (Windows x64, Phoenix 2.0.102204): the channel list, the server list
(with the local `set-server-list-collapsed` host call), the message input and
the user profile popout. The rest of a CollapsibleUI-style panel set cannot
reclaim its layout space with the current plugin API.

`UiOp::Hide` only removes a node; it does not change the width or height of its
parent. On side panels and the sidebar footer this leaves a blank strip:

- **Members List**: `Hide` leaves an empty right strip of about 250 px; chat
  does not grow.
- **Window Bar**: `Hide` has no visible effect; `ParentOf` depth 2/3 blanks the
  app; hiding the window controls loses minimize/restore/close.
- **User Area**: `Hide` removes footer content, but the sidebar footer strip
  stays.
- **Search Panel**: `Hide` on `search-results-panel` leaves an empty right strip
  of about 427 px.
- **Call Window**: no stable own container ID (`voice-bar` and `call-view` do
  not match; only `vu-row#...` and `voice-user-name-leaf` match).
- **Forum Popout**: no stable own container (`forum-body`/`forum-page` do not
  match).
- **Activity Panel**: no stable own container; activity appears inside the
  profile popout.

Phase 3 (hover-expand and auto-collapse) also cannot work on 0.3.16: element
CSS rules are accepted but ignored, and no window/layout size is exposed.

These measurements come from a live probe plugin that logged real
`UiNodeSnapshot` trees and tried every layout operation (`Hide`,
`RemoveChild`, `ParentOf` depth 1-4) with screenshots. The probe and
screenshots stay off the repository because they show private Discord content.

## Proposal

Round 5 implemented the first concrete call, `set-server-list-collapsed(collapsed:
bool)`, directly in `host-ui-tap` inside the existing `sidebar_collapse` module
(hooks `rail()` to width 0 and corrects the sidebar width). It is the model for
the remaining panels. The generic call below adds one import to
`wit/v3/host-ui-tap.wit`, next to `set-sidebar-collapsed`, gated by the existing
`grant-v2::ui-tap-layout` grant:

```wit
/// A panel whose in-flow width or height the host owns.
variant panel-kind {
    members-list,
    window-bar,
    call-window,
    user-area,
    search-panel,
    forum-popout,
    activity-panel,
}

/// Requires grant-v2::ui-tap-layout. Collapses or restores the layout size of
/// `panel` for this plugin. A panel stays collapsed while at least one plugin
/// holds it collapsed. Auto-cleared on disable/trap. Returns host-error
/// `unavailable` when the hook for that panel is not active on this build.
set-panel-collapsed: func(panel: panel-kind, collapsed: bool) -> result<_, host-error>;
```

The SDK exposes concrete wrappers over that one import:
`set_rail_collapsed(bool)`, `set_member_list_collapsed(bool)`,
`set_window_bar_collapsed(bool)`, `set_call_window_collapsed(bool)`,
`set_user_area_collapsed(bool)`, `set_search_panel_collapsed(bool)`,
`set_forum_popout_collapsed(bool)` and `set_activity_panel_collapsed(bool)`.
Existing `set-sidebar-collapsed` stays unchanged.

For Call Window, Forum Popout and Activity Panel, the first step can be small:
add stable IDs (`call-window`, `forum-popout`, `activity-panel`) to the GPUI
roots, measure `UiOp::Hide`, and keep a width/height hook only where a blank
strip remains. Do not end a call or lose the window controls when a panel is
collapsed.

## Host implementation shape (same as `sidebar_collapse`)

- Split module `crates/phencord-host/src/panel_collapse/{mod,hooks,state,tests}.rs`.
- Anchored sigscan in
  `crates/phencord-sigscan/src/locate_plugins/panel_collapse.rs` and
  `panel_collapse_decode.rs`:
  - anchors from rodata type names, panic-location strings and the existing
    `sidebar_collapse` rail anchors; code references via `find_code_refs` and
    the existing caller index;
  - every candidate rel32 (call, jmp, RIP-relative LEA/MOV) is validated:
    instruction inside an executable section, target inside mapped executable
    memory and equal to the expected anchor/thunk/helper, function boundaries
    from `.pdata`/Mach-O, enough probe room, unique match;
  - no linear prologue scans; missing, ambiguous or out-of-range anchors
    return `Err("panel_collapse: ...")`;
  - per-panel optional struct fields so one missing panel does not fail the
    others.
- `HookState`: `Skipped` at boot and for every unsupported platform or missing
  anchor; `Skipped` with the lazy-attach reason when the scan is `Ok`;
  `Active` after a plugin requests a collapse and hooks attach; `Failed` only
  when the scan found the site but inline attach fails. Unsupported is never
  `Failed`.
- Availability matrix for the pinned targets in `.github/phoenix-pins.json`:

| Target | Build | Panel hooks |
|---|---|---|
| `win-x64` | 2.0.102170 pinned | Active, required |
| `win-x64` | 2.0.102204 live | Active, measured target |
| `osx-arm64` | 2.0.102170 pinned | Active, required |
| `win-arm64` | 2.0.102170 pinned | Skipped (`gpui` allow_missing) |
| `osx-x64` | 2.0.102170 pinned | Skipped (`gpui.ui_tap` allow_missing) |
| `linux-x64` | 2.0.102204 pinned | Skipped (layout helpers inlined, as `sidebar_collapse`) |
| `linux-arm64` | disabled | No Stable build |

- SAFETY comments on every unsafe point (hook install, original-call
  trampoline, raw typed pointer, atomic state read, pointer transmute), fixed
  lock order `panel_collapse::STATE -> sidebar_collapse::STATE ->
  wasm_v2_io state`, atomic reads in the render path, a `Drop` guard for
  cleanup, and a clean fallback: no hook means `set-panel-collapsed` returns
  `host-error::unavailable`; the plugin keeps its `Hide` fallback and retries
  nothing dangerous.
- Shared rail/sidebar width coordinator: `sidebar_collapse` keeps reading the
  real rail width so collapsing the rail does not change the sidebar baseline
  and vice versa.
- Ownership: host maps `plugin_id -> bitmask`; a panel is collapsed when any
  plugin holds it; clearing the last bit restores the original size; plugin
  disable/trap clears its bits in `store_state_v2` cleanup.

## Changes needed in the tree

- `wit/v3/host-ui-tap.wit`: `panel-kind` and `set-panel-collapsed`; regenerate
  bindings.
- `crates/phencord-host/src/panel_collapse/*`; `bootstrap.rs` init and boot
  state; `lib.rs`; `wasm_v2_io/backend.rs`; `wasm_bridge` glue;
  `sidebar_collapse/state.rs` shared width coordinator.
- `crates/phencord-wasm-host`: `backend.rs`, `imports_v2_urls_ui.rs`,
  `store_state_v2.rs` dirty/cleanup, `mock_backend_impl.rs`,
  `mock_backend_impl_v2.rs`.
- `phencord-sdk`: `context_v2.rs`, `plugin_v2.rs`, WIT ABI glue,
  `testing/mock_v2_api.rs`, `tests_v2.rs`.
- `crates/phencord-sigscan`: `locate_plugins/panel_collapse{,_decode,_tests}.rs`,
  `locate/mod.rs`, `locate/batch.rs`, re-exports.
- `crates/phencord-host/src/plugins/{availability,tests_availability}.rs` and
  `plugins/table/tests.rs`: `panel_collapse` scan bit and fallback tests.
- `scripts/check-phoenix-report.py` (next schema version,
  `validate_panel_collapse`), `scripts/discord_watch_issue.py`,
  `scripts/phoenix_report_test_helpers.py`, new report test; update
  `.github/phoenix-pins.json` expectations/`allow_missing` as needed.
- `docs/PLUGINS.md` row update for ChannelListCollapse (same sentence as the
  plugin manifest description) and `docs/SIGSCAN_FIX_GUIDE.md` locator notes.
- Tests: synthetic x64 PE + arm64 Mach-O fixtures for positive cases, missing
  anchors, invalid/out-of-range rel32, duplicate candidates, no probe room,
  inlined helper; host state/ownership/cleanup/lock-order/Skipped tests;
  wasm-host grant, mock, cleanup-on-disable/trap; SDK mock tests.

Checks: `cargo test` for the affected crates, strict clippy, nightly fmt,
`bash scripts/check-file-lines.sh`, `python scripts/check_plugin_docs.py`,
`python scripts/test_site_docs.py`, and the Phoenix report tests.

## Release order

The new host import must land with the host in the same Phencord release,
never plugin-only. A WASM component that imports a function an older host does
not export fails at instantiation, so the ChannelListCollapse build for 0.3.16
stays on the old API (three working panels). The build that imports
`set-panel-collapsed` ships only with the release that contains this host
change. The plugin keeps its `Hide` fallback for builds where a hook is
`Skipped`.

## Config UI and hotkey family (round 4)

The plugin keeps the 0.3.16 settings schema, so old config keys and values
still load. Rows now use short labels with one icon glyph (`▾ Channel list`,
`✎ Message input`, `◉ Profile popout`, `⌨ ...`, `◧ Collapse target`) and a
short helper line. Each shortcut shows a readable name such as
`Ctrl+Shift+Backspace`. The header button tooltip text includes the active
shortcut; in 0.3.16 the host does not show a native tooltip for the injected
header buttons on hover yet (tested live), so that part needs host work.

All shortcuts share one `Ctrl+Shift` modifier family. Every shortcut select
offers: Off, `Ctrl+Shift+Backspace`, `Ctrl+Shift+Delete`, `Ctrl+Shift+Enter`,
`Ctrl+Shift+Tab`, and `Ctrl+Shift+F8` through `Ctrl+Shift+F12`. Defaults are
`Ctrl+Shift+Backspace` for the channel list, `Ctrl+Shift+F8` for the server
list, `Ctrl+Shift+F9` for the message input and `Ctrl+Shift+F10` for the
profile popout. Legacy values `f8` to `f12`
map to `Ctrl+Shift+F8` to `Ctrl+Shift+F12`, `ctrl-alt-backspace` maps to
`Ctrl+Shift+Backspace`, and `off` stays off. Settings are read-only to the
plugin, so the mapping happens at load time.

### Panel matrix

There are 11 panels in the CollapsibleUI list: 4 work on 0.3.16 (with the
local round 5 host branch for the server list) and 7 need host support. Phase
3 is an eighth host-dependent item.

| Panel | What it does | Settings | Shortcut | Status |
|---|---|---|---|---|
| Channel List | Collapses the server channel list (whole sidebar or list only) | `showButton`, `collapseTarget`, `shortcut` | `Ctrl+Shift+Backspace` | Works |
| Message Input | Hides the composer; messages fill the height | `showMessageInputButton`, `shortcutMessageInput` | `Ctrl+Shift+F9` | Works |
| User Profile | Hides and shows profile popouts | `showProfileButton`, `shortcutProfile` | `Ctrl+Shift+F10` | Works |
| Server List | Collapses the server rail | `showServerListButton`, `shortcutServerList` | `Ctrl+Shift+F8` | Works (local host hook) |
| Members List | Collapses the member column | — | — | Host needed |
| Window Bar | Collapses the title bar, keeps window controls | — | — | Host needed |
| Call Window | Collapses the call view without ending the call | — | — | Host needed: stable ID or hook |
| User Area | Collapses the sidebar footer | — | — | Host needed |
| Search Panel | Collapses the search results pane | — | — | Host needed |
| Forum Popout | Collapses the forum popout pane | — | — | Host needed: stable ID or hook |
| Activity Panel | Collapses the activity section | — | — | Host needed: stable ID or hook |

### Missing items by owner

- **Plugin-only, done:** concise labels with icon glyphs, readable shortcut
  names and defaults, one `Ctrl+Shift` family, legacy value mapping, header
  tooltips with the shortcut, and the PR #79 habits already followed (UI
  targets and keybinds only while enabled, cleanup on disable, bounded store,
  hide only the list when the host collapse call is unavailable).
- **Plugin-only, still open:** a reset action for remembered collapsed
  servers/panels; a visible warning when two panels pick the same shortcut
  (the channel list wins after de-duplication); a key-capture control instead
  of the preset select.
- **Host-needed:** the seven remaining panel collapse hooks and stable IDs;
  phase 3 hover-expand/auto-collapse; richer settings rows (icons, hover
  tooltips, group headings) or a generic settings-panel card; and a way to
  persist a migrated plugin config.

## What already works locally

ChannelListCollapse uses the existing `set-sidebar-collapsed` call, the round 5
local `set-server-list-collapsed` call and `UiOp::Hide` on `channel-list-box`,
`rail-nav`, `composer-area` and `profile-popout`. It has header buttons,
shortcuts and persisted state for channel list, server list, message input and
profile, with 30 tests passing. The remaining seven panels and phase 3 wait on
the host work above.
