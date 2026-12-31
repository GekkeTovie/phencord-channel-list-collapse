# CollapsibleUI plan and panel matrix

This document records the panel matrix for extending ChannelListCollapse
toward BetterDiscord's CollapsibleUI. The work targets Phencord 0.3.16
(Phoenix 2.0.102204). Round 4 used only ABI v2; round 5 adds the host call
`set-server-list-collapsed(collapsed: bool)` in `host-ui-tap` (grant
`ui-tap-layout`) together with the matching SDK, wasm-host and plugin changes
in this branch. That host change is local and not posted upstream.

## What the live tests proved

Round 1 (phase 0-2) and round 2 (retry of the host-needed panels) used a
temporary probe plugin on the Windows Phencord 0.3.16 build. The probe logged
real `UiNodeSnapshot` rows, tested every layout `UiOp` in the SDK, and took
screenshots with the probe disabled, with single targets hidden, with ancestors
hidden at depth 1-4, and with children removed.

SDK layout surface in 0.3.16 (`UiLeafTarget`, `UiTarget`, `UiOp`):

- Targets: `Id`, `IdPrefix`, `Automation`, `AutomationPrefix`,
  `IdOrAutomation`, `IdOrAutomationPrefix`, `Label`, `ParentOf(child, depth
  1..4)`, `Within(leaf)`. At most 32 targets per plugin.
- Ops: `Hide`, `RemoveChild(u32)`, `PushElement`, `InsertElement`,
  `AttachClick`, `AttachMouseDown`, `AttachRightClick`.
- Round 4 had `set-sidebar-collapsed(collapsed: bool)` as the only host call
  that changes layout geometry. Round 5 adds `set-server-list-collapsed` in
  `host-ui-tap` for the server list.

Findings:

- **`UiOp::Hide` hides a node, but only collapses layout when the node owns
  in-flow size.** Hiding `composer-area` lets the message list grow to the
  bottom. Hiding `profile-popout` removes the whole floating overlay and the
  chat underneath stays usable. Hiding side panels (`member-list-aside`,
  `rail-nav`, `user-panels-host`, `search-results-panel`) removes their content
  but the parent keeps the same width: an empty strip stays and the chat does
  not grow (measured on screenshots: composer right edge and welcome card stay
  in place when the member list is hidden). Hiding `title-bar` showed no
  visible change on the live build.
- **`RemoveChild` does not reclaim space.** Sending `RemoveChild(0)` up to
  `child_count` times on `rail-nav`, `title-bar` and `user-panels-host` showed
  no visible layout change. On `member-list-aside` it emptied a few rows, but
  the strip stayed.
- **`UiTarget::ParentOf` is unsafe for these panels.** Depth 1 to 4 on
  `rail-nav`, `title-bar` and `member-list-aside` matched broad anonymous
  ancestors (`rail-list`, `app-title`, `workspace`, `root`, `chat-typing-guild`
  and unnamed wrappers). Hiding depth 1 on `rail-nav` blanked the whole app
  content under the title bar; depth 1 and 2 on `member-list-aside` blanked the
  main area and the sidebar; depth 2 and 3 on `title-bar` blanked the whole
  app. Depth 3/4 or `root` sometimes had no effect. Parent matching is throttled
  and learns keys from other nodes, so it can hit unrelated containers. Not
  used.
- **`DynamicTheme` / `set_css` accepts CSS but does not apply element rules on
  0.3.16.** A probe with the `DynamicTheme` grant called `set_css` on
  `#member-list-aside`, `#composer-area`, `#rail-nav` and `#title-bar`; the host
  logged `Ok(())` and nothing hid. The 0.3.16 theme parser only compiles
  semantic color tokens, not element rules. The plugin still adds the grant and
  generates registry CSS with `clear_css()` on disable, but this is not a
  working hide mechanism on 0.3.16.
- **Snapshots in all reached contexts.** Server view (members visible,
  `#announcements`, `#do-not-type`), DM view, search filter popup, search
  results panel, profile popout (loading and loaded), voice/user footer, title
  bar and server rail were inspected. Prefix dumps in `UiTarget::IdPrefix` did
  not report the channel-view nodes (only rail/title/footer nodes); explicit
  `Id` watch targets did match them. Search results: `search-results-panel`
  (label `Zoekresultaten`, 5 children) with inner `search-results` (2
  children). Profile popout: `profile-popout` (loading and loaded), inner
  `profile`, `profile-loading`, ancestors `overlay#0 > overlay-dialog#0`.
  Voice footer: `user-panels-host` > `user-panels` > `account-row` >
  `account-output-pair` > ... and `vu-row#<user>` / `voice-user-name-leaf`
  inside the active call panel.
- **`RemoveChild` index removal is visible but not a layout control.** Only
  `member-list-aside` showed removed rows; no panel moved or grew.
- **Presence tracking must be permanent for the session.** Frame-based expiry
  dropped static panels and popouts; once a tapped target is seen it stays
  known for the session.
- **The channel list keeps its host column collapse.** `set_sidebar_collapsed`
  on 0.3.16 shrinks the whole sidebar column on Windows; `channel-list-box`
  and `user-panels-host` remain observe/hide targets for `Channel list only`.
  The channel list and `channel-header` stay observable.
- **User profile popout now works as an overlay panel.** `Hide` on
  `profile-popout` removes the entire popout with no blank strip. A click
  outside (for example on a channel) still reached the chat view; the hidden
  popout did not block the next channel switch. When a profile was opened while
  the stored state held `profile`, the popout stayed hidden; toggling the header
  button off and opening a profile showed it again. Clicking the header button
  while a popout is open counts as an outside click and dismisses that popout;
  the button flips the setting for the next profile open rather than reopening
  the dismissed popout.

## Panel matrix

| # | BetterDiscord panel | Phencord status | Live ids / ancestors seen | Mechanism | Risk | In this round |
|---|---|---|---|---|---|---|
| 1 | Server List | **works** (local host hook) | `rail-nav` (9 children, nearest `app-body`), `rail`, favorites/home/udm/guild rows under `rail-list` | Host `set_server_list_collapsed` (`set-server-list-collapsed` WIT): hooks `rail()` to width 0 and subtracts the rail from the sidebar width; falls back to `UiOp::Hide` on `rail-nav` when unavailable (`Hide` alone leaves an empty strip). Live verified round 5: button and `Ctrl+Shift+F8` hide/restore the rail and store `server-list` | Low on Windows 0.3.16 with the host hook; fallback keeps a strip | Yes, round 5 |
| 2 | Channel List | **works** | `channel-header`, `channel-list-box`, `channel-sidebar-resize`, `user-panels-host`; guards `dm-list-box`, `favorites-list-box`, `discover-nav` | Host `set_sidebar_collapsed` (whole column) or `Hide` on `channel-list-box` (list only) | Low on Windows 0.3.16; existing fallback | Yes, regression kept |
| 3 | Members List | host needed | `member-list-aside` (2 children, label `Ledenlijst voor ...`, nearest `app-body`, ancestors `_ > _`) | `Hide` removes list content, chat keeps narrow width and ~250 px blank strip stays; `RemoveChild` empties a few rows, strip stays; `ParentOf` depth 1 blanked main area, depth 2 blanked almost whole app, depth 3/4 no effect | Medium: needs member pane width hook | No |
| 4 | User Profile | **works** | `profile-popout` (label `Profiel van ...`, 5-6 children, ancestors `overlay#0 > overlay-dialog#0`), inner `profile`, `profile-loading#<user>` | `UiOp::Hide` on `profile-popout` removes the whole overlay; no strip; clicks pass to the chat; header button, show setting, shortcut setting, active state and `collapsed_panels` entry verified live | Low for hiding; button click dismisses an open popout by design of outside-click | Yes |
| 5 | Message Input | **works** | `composer-area` matched; hide removes input and message list expands to bottom | `UiOp::Hide` | Low: verified live via button and `F9` | Yes |
| 6 | Window Bar | host needed | `title-bar` (5 children, nearest `app-title`), `app-title`, `window-controls` (root child) | `Hide` no visible change on live build; `RemoveChild` on title-bar children no visible change; `ParentOf` depth 1 (`app-title`) no effect, depth 2 blanked whole app content, depth 3 (`workspace`) blanked app, depth 4 (`root`) no effect; hiding window controls loses minimize/close and the strip stays | High: window controls and drag region | No |
| 7 | Call Window | host needed | No stable own container found. Active call panel shows `vu-row#<user>`, `voice-user-name-leaf`; round 1 tried `voice-bar` / `call-view`, no match | `Hide` and `RemoveChild` need a stable node; opening the call view was not done again while a call was active | Medium: needs stable id or host hook | No |
| 8 | User Area | host needed | `user-panels-host` (1 child, nearest `app-body`), `user-panels`, `account-row`, `account-output-pair` | `Hide` removes voice/user controls but the sidebar footer strip stays; `RemoveChild` on the single child no visible change; `ParentOf` not used (too broad in round 1) | Medium: same footer strip | No |
| 9 | Search Panel | host needed | `search-results-panel` (5 children, label `Zoekresultaten`, nearest `app-body`), inner `search-results` (2 children); Ctrl+F opens a filter popup, Enter opens results | `Hide` on `search-results-panel` removes results but chat keeps its narrow width and ~427 px blank right strip stays | Medium: needs search pane width hook | No |
| 10 | Forum Popout | host needed | Round 1 tested forum view: `forum-body` / `forum-page` did not match; no forum channel opened in round 2 | No stable own container found; `Hide`/`RemoveChild` have no target | Medium: needs stable id | No |
| 11 | Activity Panel | host needed | No stable own container found; activity content only seen inside `profile-popout` | No stable own container found; `Hide`/`RemoveChild` have no target | Medium: needs stable id or host hook | No |

## Host hooks proposed upstream

Each hook should be a host call that removes the panel's layout size, or a
stable documented node whose width/height the host owns. Names are proposals,
not existing API.

| Panel | Proposed host hook | What it must do |
|---|---|---|
| Server List | **Implemented locally in round 5:** `set_server_list_collapsed(collapsed: bool)` / WIT `set-server-list-collapsed` in `host-ui-tap` (the proposal name `set_rail_collapsed` is kept as an internal helper) | Hooks `rail()` to return width 0 and corrects the sidebar width function so the channel list moves left; releases on disable and falls back to `Hide` when the hook is unavailable. |
| Members List | `set_member_list_collapsed(collapsed: bool)` | Collapse the member pane column so the chat container widens by that width. |
| Window Bar | `set_window_bar_collapsed(collapsed: bool)` | Give the title bar zero height, keep the drag region and the minimize/maximize/close controls reachable (or provide a separate controls-only strip). |
| Call Window | Stable id (for example `call-window`) on the call view root, or `set_call_window_collapsed(collapsed: bool)` | Let a plugin match the call view and give it zero size in the voice layout. |
| User Area | `set_user_area_collapsed(collapsed: bool)` | Collapse the sidebar footer height so the channel list grows down to the bottom. |
| Search Panel | `set_search_panel_collapsed(collapsed: bool)` | Collapse the search results pane column so the chat widens. |
| Forum Popout | Stable id (for example `forum-popout`) on the forum popout root, or `set_forum_popout_collapsed(collapsed: bool)` | Give the forum popout a stable match target and a way to remove its pane width. |
| Activity Panel | Stable id (for example `activity-panel`) on the activity panel root, or `set_activity_panel_collapsed(collapsed: bool)` | Give the activity panel a stable match target and a way to remove its layout size. |

A generic alternative for all eight: a host layout call such as
`set_panel_collapsed(panel: UiPanel, collapsed: bool)` where the host maps each
`UiPanel` to the layout container that owns its width or height. That avoids
one hook per panel and keeps the width logic inside the host, next to the
existing sidebar collapse.

## Round 5 implementation

Round 5 moves the **Server List** into the working set. The host side lives in
the existing `sidebar_collapse` module: `Target::Rail`, `set_rail_collapsed`,
a `RAIL` trampoline and a `RAIL_HIDDEN` atomic; the width function subtracts
the real rail width and the sidebar-only case returns 0 when both are hidden.
The WIT call `set-server-list-collapsed` is wired through `wasm_v2_io`,
`wasm_bridge`, `phencord-wasm-host` (grant check and cleanup on disable/trap),
the SDK (`UiTapHandle::set_server_list_collapsed`) and the test mocks. The
plugin adds `showServerListButton` and `shortcutServerList` (default
`Ctrl+Shift+F8`), shows a `GlobeEarth` button, stores `server-list` in
`collapsed_panels`, and falls back to `UiOp::Hide` on `rail-nav` if the host
returns `Unavailable`.

Live check round 5 (Windows x64, Phencord 0.3.16 with the local host DLL; see
README evidence): the header globe button hides the rail, moves the channel
sidebar to the left edge, stores `server-list`, and restores it on a second
click; `Ctrl+Shift+F8` toggled the same state; the config modal shows the
`▤ Server list` switch and the `⌨ Server list` dropdown at `Ctrl+Shift+F8`.
The profile header button now swaps `User` to `EyeSlash` while hiding is on,
so clicking it always gives visible feedback before and after opening a
profile. Plugin unit tests: 30 passed.

## Round 3 and 4 upstream proposal

The full host-hook proposal is in
[UPSTREAM-PANEL-COLLAPSE-PROPOSAL.md](UPSTREAM-PANEL-COLLAPSE-PROPOSAL.md).
It contains the round 4 panel/function matrix, the `Ctrl+Shift` hotkey family,
the migrated old values, and the missing-items list split into plugin-only and
host-needed. The post-ready issue text (title, body, label suggestion; not
posted) is in
[upstream-issue-panel-collapse.md](upstream-issue-panel-collapse.md).

- **Locally ready:** four panels work (Channel List via `set_sidebar_collapsed`/
  `Hide`, Server List via the new local `set-server-list-collapsed`/`Hide`,
  Message Input via `Hide` on `composer-area`, User Profile via `Hide` on
  `profile-popout` with header button, shortcut and `collapsed_panels:
  "profile"`). Settings, keybinds, store and the 30 tests are complete;
  nothing pushes or posts upstream.
- **Waiting on host:** the seven host-needed panels (Members List, Window Bar,
  Call Window, User Area, Search Panel, Forum Popout, Activity Panel) and
  phase 3 (hover-expand/auto-collapse), eight items in total. They need either
  the generic `set-panel-collapsed(panel-kind, bool)` call in `host-ui-tap`,
  stable IDs for the three panels without a container, or CSS/layout-size
  support for phase 3.

## Implemented design

- **Registry** (`src/registry.rs`): one record per panel with id, name, action
  id, icon, tested hide id, scope (`PerServer` / `Global`), default state and
  `supported`. Unsupported panels stay in the table as the "host needed" list
  and are excluded from targets, buttons, store whitelist and CSS.
- **Supported panels**: `channel-list` (per server, existing store key
  `collapsed_guilds`, host column collapse unchanged), `server-list`,
  `message-input` and `profile` (global, store key `collapsed_panels`,
  whitelist + bound of 16).
- **Settings** (round 5): the round 4 keys keep their values and the new
  `showServerListButton` and `shortcutServerList` keys are added. Labels are
  short with one icon glyph (`▾ Channel list`, `▤ Server list`, `✎ Message
  input`, `◉ Profile popout`, `⌨ ...`, `◧ Collapse target`) and short helper
  lines. The shortcut selects show readable names such as
  `Ctrl+Shift+Backspace`.
- **Keybind family** (round 5): every shortcut starts with `Ctrl+Shift`. Shared
  choices are Off, `Ctrl+Shift+Backspace`, `Ctrl+Shift+Delete`,
  `Ctrl+Shift+Enter`, `Ctrl+Shift+Tab`, and `Ctrl+Shift+F8` to `Ctrl+Shift+F12`.
  Defaults are `Ctrl+Shift+Backspace` (channel list), `Ctrl+Shift+F8` (server
  list), `Ctrl+Shift+F9` (message input) and `Ctrl+Shift+F10` (profile
  popout). Old values `f8` to `f12` map to `Ctrl+Shift+F8` to
  `Ctrl+Shift+F12`, `ctrl-alt-backspace` maps to `Ctrl+Shift+Backspace`, and
  `off` stays off.
- **Header buttons**: channel list chevron, server list globe (`GlobeEarth`),
  user profile person (`User`, or `EyeSlash` while collapsed) and message input
  (`PencilSparkle`) with "Hide ..." / "Show ..." tooltip text with the active
  shortcut in parentheses, and active state. The host does not show these
  tooltips on hover in 0.3.16 (see round 4 live check). Only targets seen this
  session get a button.
- **Shortcuts**: channel-list chord first, then supported global panels in
  registry order (server list, profile, message input); chords are
  de-duplicated and capped at 8 by `collect_keybinds` / `set_keybinds`.
- **Dynamic CSS**: generated from the registry for collapsed supported panels
  (`#channel-list-box`, `#rail-nav`, `#composer-area`, `#profile-popout`),
  `clear_css()` on disable, at most one warning line if the host refuses it. On
  0.3.16 the rules are accepted but ignored by the host parser; hiding works
  through `UiOp::Hide` and host collapse.
- **Disable**: clears CSS, releases host sidebar and rail collapse, empties UI
  targets and keybinds.

## Phase 3 and 4 candidates

- Hover-expand with `:hover` cannot be validated on 0.3.16 while element CSS
  rules are ignored; it waits on host CSS support.
- Auto-collapse by window size, per-panel resize, floating panels, conditional
  collapse and transitions need window/layout or drag information the plugin
  API does not expose. They need host work.
- The seven remaining "host needed" panels need either stable layout containers
  that reclaim space when hidden or the native host hooks listed above. Those
  hooks belong in a separate upstream PR with the host; the server-list hook
  (`set-server-list-collapsed`) was added locally in round 5 together with the
  host, SDK, wasm-host and plugin changes.

Screenshots from the live checks are kept outside this repository (they show
private Discord content), in the system temp folder on the test machine:
round 1 `ui5`, `ui8`, `ui9`, `ui18`/`ui19`, `ui22`, `ui25`, `ui26`/`ui27`,
`ui_css_probe`, `final1`-`final10`, `final_narrow`; round 2 probe snapshots
(`v_none`, `v_member-list-aside`, `v_channel-list-box`, `v_user-panels-host`,
`s_hide_panel`, `p_rail-nav_*`, `pm_*`, `rc_*`, `p_hide`, `ph3`) and final
live checks (`live3`-`live7`, `head3r`, `head6`).

Round 4 live check with the final build on 2026-12-30 (Phencord 0.3.16):
config modal labels and shortcut dropdown were viewed; selecting
`Ctrl+Shift+Delete` persisted to `config.json` and toggled the sidebar;
`Ctrl+Shift+Backspace`, `Ctrl+Shift+F9` and `Ctrl+Shift+F10` toggled their
panels; header buttons toggled all three; `collapsed_guilds` and
`collapsed_panels` changed as expected; config and store were restored from the
pre-test backup. Round 4 screenshots: `r4_config_modal`, `r4_shortcut_dropdown`,
`r4_channel_*`, `r4_message_*`, `r4_profile_*` in the temp `probe_tools`
folder. The native hover tooltip was tested live on 2026-12-31: each of the
three header buttons highlighted on hover, but no tooltip appeared. A vanilla
header bell tooltip (`Meldinginstellingen`) worked with the same hover script.
Evidence: `r4_tooltip_live_{channel,profile,message}.png` and `_crop.jpg`, and
control `r4_tooltip_control_bell.png` / `_crop.jpg` in the temp `probe_tools`
folder. The tooltip text itself is covered by the unit tests.

Round 5 live check with the final build on 2026-12-31 (Phencord 0.3.16,
Windows x64, custom host DLL with `set-server-list-collapsed`, override wasm):
the header globe button hid and restored the server rail, moving the channel
sidebar to the left edge while collapsed; `Ctrl+Shift+F8` did the same; the
store changed to `collapsed_panels: "server-list"` and back to empty; the
config modal showed the Server list switch and its shortcut dropdown at
`Ctrl+Shift+F8`; the profile header button swapped `User` to `EyeSlash` and
back while toggling `collapsed_panels: "profile"`, also via `Ctrl+Shift+F10`.
Evidence: `r5_guild.png`, `r5_rail_collapsed.png`, `r5_rail_open_again.png`,
`r5_hotkey_collapsed.png`, `r5_config_modal.png`, `r5_profile_open.png`,
`r5_profile_icon_clicked_hdr.jpg`, `r5_profile_hidden_opened_preview.jpg`,
`r5_profile_hidden_click1_hdr.jpg`, `r5_profile_open_then_icon_hdr.jpg`,
`r5_profile_hotkey_hdr.jpg` in the temp `probe_tools` folder. The hover
highlight on the server-list button was seen; as before, no native tooltip
appeared on injected buttons.
