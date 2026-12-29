# CollapsibleUI plan and panel matrix

This document records the phase 0 spike and the panel matrix for extending
ChannelListCollapse toward BetterDiscord's CollapsibleUI. The work targets
Phencord 0.3.16 (Phoenix 2.0.102204) with the existing ABI v2 plugin APIs.
No new host imports or host changes were added.

## What the live spike proved

- **`UiOp::Hide` hides a node but does not always reclaim its layout.** Hiding
  `composer-area` removes the message input and lets the message list expand to
  the bottom. Hiding side panels (`member-list-aside`, `rail-nav`,
  `user-panels-host`, `search-results-panel`) leaves an empty strip where the
  panel was. Hiding `title-bar` leaves the bar height.
- **`DynamicTheme` / `set_css` accepts CSS but does not apply element rules on
  0.3.16.** A probe plugin with the `DynamicTheme` grant called
  `set_css("#member-list-aside { display: none; } ...")`; the host logged
  `result=Ok(())` and the panels stayed visible. The 0.3.16 theme parser only
  compiles semantic color tokens, not element rules. The plugin still adds the
  grant and generates registry CSS with `clear_css()` on disable, but this is
  not a working hide mechanism on 0.3.16.
- **`UiTarget::ParentOf` is unsafe for these panels.** Depth 1 matched broad
  anonymous ancestors (for example `rail-list`, `chat-typing-guild`) and hid
  the whole app body. It was reverted and is not used.
- **Presence tracking must be permanent for the session.** Frame-based expiry
  dropped static panels and popouts; once a tapped target is seen it stays
  known for the session.
- **The channel list keeps its host column collapse.** `set_sidebar_collapsed`
  on 0.3.16 shrinks the whole sidebar column on Windows; `channel-list-box`
  and `user-panels-host` remain observe/hide targets for `Channel list only`.
  The channel list and `channel-header` stay observable.

## Panel matrix

| # | BetterDiscord panel | Phencord status | Live ids / ancestors seen | Mechanism | Risk | In this round |
|---|---|---|---|---|---|---|
| 1 | Server List | host needed | `rail-nav` matched; hide left ~75 px empty left strip. `ParentOf` hit app root and blanked the app. | `Hide` only; no column reclaim | High: parent is app body | No |
| 2 | Channel List | **works** | `channel-header`, `channel-list-box`, `channel-sidebar-resize`, `user-panels-host`; guards `dm-list-box`, `favorites-list-box`, `discover-nav` | Host `set_sidebar_collapsed` (whole column) or `Hide` on `channel-list-box` (list only) | Low on Windows 0.3.16; existing fallback | Yes, regression kept |
| 3 | Members List | host needed | `member-list-aside` matched; hide leaves ~250 px blank right strip | `Hide` only | Medium: needs member pane width hook | No |
| 4 | User Profile | host needed | `profile-popout` matched; hide removes popout visually, but header button click counts as outside-click and dismisses it; reopen unreliable | `Hide`, no stable toggle while popout open | High: button dismisses target | No |
| 5 | Message Input | **works** | `composer-area` matched; hide removes input and message list expands to bottom | `UiOp::Hide` | Low: verified live via button and `F9` | Yes |
| 6 | Window Bar | host needed | `title-bar` matched; hide removes title text but bar height stays. Adding `window-controls` still leaves top strip/height and would hide window controls. | `Hide` only | High: window controls; no reclaim | No |
| 7 | Call Window | host needed | Voice view tested; `voice-bar` / `call-view` did not match a stable own container | None found | Medium: needs id or host hook | No |
| 8 | User Area | host needed | `user-panels-host` matched; hide removes content but sidebar footer space stays | `Hide` only | Medium: same footer strip | No |
| 9 | Search Panel | host needed | `search-results-panel` matched; hide removes results but leaves ~427 px blank right strip | `Hide` only | Medium: needs search pane width hook | No |
| 10 | Forum Popout | host needed | Forum channel tested; `forum-body` / `forum-page` did not match | None found | Medium: needs stable id | No |
| 11 | Activity Panel | host needed | No stable own container found in the live probe | None found | Medium: needs stable id | No |

Screenshots from the spike are kept outside this repository (they show private
Discord content), in `%LOCALAPPDATA%`'s temp folder on the test machine:
`ui5` (members strip), `ui8` (rail strip), `ui9` (user area footer), `ui18` /
`ui19` (profile popout), `ui22` (search strip), `ui25` (message input reclaim),
`ui26` / `ui27` (window bar), `ui_css_probe` (`set_css` ignored),
`final1`-`final10` and `final_narrow` (final build live checks).

## Implemented design

- **Registry** (`src/registry.rs`): one record per panel with id, name, action
  id, icon, tested hide id, scope (`PerServer` / `Global`), default state and
  `supported`. Unsupported panels stay in the table as the "host needed" list
  and are excluded from targets, buttons, store whitelist and CSS.
- **Supported panels this round**: `channel-list` (per server, existing store
  key `collapsed_guilds`, host column collapse unchanged) and `message-input`
  (global, new store key `collapsed_panels`, whitelist + bound of 16).
- **Settings**: the three original channel-list settings keep their keys,
  labels and values. New: `showMessageInputButton` (default on) and
  `shortcutMessageInput` (off / F9 / F10 / F11 / F12, default off).
- **Header buttons**: channel list chevron and message input button
  (`PencilSparkle`) with "Hide ..." / "Show ..." tooltips and active state.
  Only targets seen this session get a button. The header stays usable at the
  smallest window width tested.
- **Shortcuts**: existing channel-list chord first, then message input; chords
  are de-duplicated and capped at 8 by `collect_keybinds` / `set_keybinds`.
- **Dynamic CSS**: generated from the registry for collapsed supported panels,
  `clear_css()` on disable, at most one warning line if the host refuses it.
  On 0.3.16 the rules are accepted but ignored by the host parser; hiding still
  works through `UiOp::Hide` for the message input and host collapse for the
  channel list.
- **Disable**: clears CSS, releases host sidebar collapse, empties UI targets
  and keybinds.

## Phase 3 and 4 candidates

- Hover-expand with `:hover` cannot be validated on 0.3.16 while element CSS
  rules are ignored; it waits on host CSS support.
- Auto-collapse by window size, per-panel resize, floating panels, conditional
  collapse and transitions need window/layout or drag information the plugin
  API does not expose. They need host work.
- The nine "host needed" panels need either stable layout containers that
  reclaim space when hidden or native host hooks (width/collapse for members,
  rail, user area, search results; a safe window-bar and profile popout toggle;
  call, forum and activity containers). Those hooks belong in a separate
  upstream PR with the host, not in this plugin-only round.
