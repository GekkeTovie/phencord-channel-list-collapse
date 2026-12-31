# Upstream proposal: panel collapse host hooks for CollapsibleUI

Status: proposal for `aerosstube/phencord`, updated after round 5 of the local
ChannelListCollapse work. This document is not posted. Round 5 implements the
first server-list hook locally in the same branch (`set-server-list-collapsed`
in `host-ui-tap`, host + SDK + wasm-host + plugin); the rest stays a proposal.
It uses the same shape as the `sidebar_collapse` host hook from PR #79.

Related files:

- `docs/COLLAPSIBLE-UI-PLAN.md` - round 1 and round 2 measurements and the full
  panel matrix.
- `docs/upstream-issue-panel-collapse.md` - the post-ready issue text (title,
  body and label suggestion).

Target: Phencord 0.3.16, Discord Phoenix Stable `2.0.102204` on Windows x64
(measured live) and the pinned Stable builds in `.github/phoenix-pins.json`.
The local plugin uses ABI v2 and the `grant-v2::ui-tap-layout` grant.

## 1. Summary

Four CollapsibleUI panels work on Windows x64 with Phencord 0.3.16 and the
local round 5 host branch:

| Panel | Working local method | Verified on |
|---|---|---|
| Channel List | Host `set_sidebar_collapsed(bool)`, or `UiOp::Hide` on `channel-list-box` | Windows x64 0.3.16, Phoenix 2.0.102204 |
| Server List | Host `set-server-list-collapsed(bool)` (hooks `rail()` to 0 and corrects sidebar width); fallback `UiOp::Hide` on `rail-nav` | Windows x64 0.3.16, Phoenix 2.0.102204 (round 5 live) |
| User Profile | `UiOp::Hide` on `profile-popout` plus header button and `collapsed_panels: "profile"` | Windows x64 0.3.16, Phoenix 2.0.102204 |
| Message Input | `UiOp::Hide` on `composer-area`; the message list grows to the bottom | Windows x64 0.3.16, Phoenix 2.0.102204 |

The remaining seven panels cannot reclaim their layout size through the
existing UI taps, and phase 3 (hover-expand and auto-collapse) has no host
support at all. That is **eight host-dependent items**: seven panels plus
phase 3. Each one needs either a collapse hook that sets the panel's width or
height to zero, or a stable documented node ID plus a layout hook when hiding
the node still leaves an empty strip.

This proposal adds one generic WIT call, `set-panel-collapsed`, with a
`panel-kind` enum. The host maps every kind to the function that owns that
panel's width or height. The function names used in the plugin API stay the
concrete names from the round 2 matrix (`set_rail_collapsed`,
`set_member_list_collapsed`, and so on) as SDK convenience wrappers.

Round 5 took the first concrete step: `set-server-list-collapsed(collapsed:
bool)` was implemented directly in `host-ui-tap` (grant `ui-tap-layout`) inside
the existing `sidebar_collapse` module. It is the model for the other hooks;
the generic enum can wrap these concrete calls later.

## 2. Measured problem (round 2)

The probe plugin used the real `UiNodeSnapshot` rows and every layout `UiOp`
in the 0.3.16 SDK: `Hide`, `RemoveChild(n)`, and `ParentOf(child, depth 1..4)`.

| # | Panel | Current state | What the probe showed | Needed from host |
|---|---|---|---|---|
| 1 | Channel List | **works** | `Hide` on `channel-list-box` removes the list without a strip; `set_sidebar_collapsed` collapses the whole column | Nothing new; keep the existing call |
| 2 | Server List | **works in round 5** | Round 2: `Hide` and `RemoveChild` leave the rail strip; `ParentOf` depth 1 blanks the app. Round 5 host hook `set-server-list-collapsed` empties the rail and shifts the sidebar left | Done locally (`set_rail_collapsed` internally, `set-server-list-collapsed` WIT); generic panel collapse can wrap it later |
| 3 | Members List | host needed | `Hide` leaves an empty right strip of about 250 px; chat does not grow; `ParentOf` depth 1 blanks the main area | `set_member_list_collapsed(bool)` |
| 4 | User Profile | **works** | `Hide` on `profile-popout` removes the whole overlay; no strip; header button and shortcut verified live | Nothing new |
| 5 | Message Input | **works** | `Hide` on `composer-area` removes input and the message list expands | Nothing new |
| 6 | Window Bar | host needed | `Hide` gives no visible change; `ParentOf` depth 2/3 blanks the app; hiding `window-controls` loses minimize/close | `set_window_bar_collapsed(bool)` that keeps window controls reachable |
| 7 | Call Window | host needed | No stable own container ID: `voice-bar` and `call-view` do not match; only `vu-row#...` and `voice-user-name-leaf` match | Stable ID (`call-window`) or `set_call_window_collapsed(bool)` |
| 8 | User Area | host needed | `Hide` removes footer content but the sidebar footer strip stays | `set_user_area_collapsed(bool)` |
| 9 | Search Panel | host needed | `Hide` on `search-results-panel` leaves an empty right strip of about 427 px | `set_search_panel_collapsed(bool)` |
| 10 | Forum Popout | host needed | No stable own container found: `forum-body` and `forum-page` do not match | Stable ID (`forum-popout`) or `set_forum_popout_collapsed(bool)` |
| 11 | Activity Panel | host needed | No stable own container found; activity content appears only inside `profile-popout` | Stable ID (`activity-panel`) or `set_activity_panel_collapsed(bool)` |
| - | Phase 3 | not possible on 0.3.16 | Element CSS rules are accepted but ignored; no window or layout size is exposed | CSS/layout support plus a layout-size readout (separate from panel collapse) |

Evidence: round 2 probe screenshots in the temporary `probe_tools` folder on
the test machine. The server list is covered by `p_rail-nav_*` and `t_rail`;
members by `v_member-list-aside`, `pm_*` and `s_hide_panel`; the window bar by
`t_title-bar`; the user area by `v_user-panels-host`; the search panel by
`rc_*` and `ph3`; the working three by `v_channel-list-box`, `p_hide`, `prof3`,
`p_click` and live captures `live3`-`live7`, `head3r`, `head6`. The screenshots
contain private Discord content, so they stay out of both repositories. Round 2
also logged the node trees, labels, ancestor chains and measured shifts behind
every row above.

The core finding: `UiOp::Hide` only frees layout space when the hidden node owns
in-flow size. For side columns and the sidebar footer, the parent keeps its
width or height, so hiding the content creates a blank strip instead of
reclaiming the space. A plugin cannot change a parent's width or height.

## 3. Proposed API

### 3.1 WIT change in `wit/v3/host-ui-tap.wit`

Add to the existing `host-ui-tap` interface, next to `set-sidebar-collapsed`:

```wit
/// A panel whose in-flow width or height the host owns.
variant panel-kind {
    server-list,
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

Notes:

- The call stays in the UI-tap interface and uses the existing
  `grant-v2::ui-tap-layout` grant. No new grant is needed because the host is
  still changing only layout, not reading text or input.
- `set-sidebar-collapsed` stays unchanged for compatibility. Internally the
  sidebar and the panel collapse state share one layout-width coordinator so
  the rail and sidebar do not read each other's hooked value (section 5.3).
- `host-error::unavailable` means "the hook is not located or not attached on
  this build". The plugin treats that as a feature probe and keeps its `Hide`
  fallback. It is not a crash and not a permanent error.
- Do not add the function to frozen older WIT worlds (`@0.1.0`, `@0.2.0`). Only
  the current v3 interface changes. Regenerate the WIT bindings and run the
  existing WIT/ABI tests.

### 3.2 SDK and host signatures

One host entry point handles ownership and maps each kind to a typed helper:

```rust
// crates/phencord-host/src/panel_collapse/mod.rs
pub(crate) enum Panel {
    ServerList,
    MembersList,
    WindowBar,
    CallWindow,
    UserArea,
    SearchPanel,
    ForumPopout,
    ActivityPanel,
}

/// Sets `panel` for `plugin_id`. Returns `true` when the panel layout is now
/// controlled by a live hook, `false` when the hook is not available.
pub(crate) fn set_panel_collapsed(plugin_id: &str, panel: Panel, collapsed: bool) -> bool;

// Per-panel typed entry points, also exported to tests:
pub(crate) fn set_rail_collapsed(plugin_id: &str, collapsed: bool) -> bool;
pub(crate) fn set_member_list_collapsed(plugin_id: &str, collapsed: bool) -> bool;
pub(crate) fn set_window_bar_collapsed(plugin_id: &str, collapsed: bool) -> bool;
pub(crate) fn set_call_window_collapsed(plugin_id: &str, collapsed: bool) -> bool;
pub(crate) fn set_user_area_collapsed(plugin_id: &str, collapsed: bool) -> bool;
pub(crate) fn set_search_panel_collapsed(plugin_id: &str, collapsed: bool) -> bool;
pub(crate) fn set_forum_popout_collapsed(plugin_id: &str, collapsed: bool) -> bool;
pub(crate) fn set_activity_panel_collapsed(plugin_id: &str, collapsed: bool) -> bool;
```

SDK convenience methods on the UI-tap context map to the one WIT call:

```rust
// phencord-sdk, ABI 0.3.x
cx.ui_tap().set_panel_collapsed(PanelKind::MembersList, collapsed)?;
cx.ui_tap().set_member_list_collapsed(collapsed)?; // calls set-panel-collapsed(members-list, ..)
```

The WIT call is the only host import. Eight separate WIT functions would
duplicate the same grant, ownership and cleanup rules.

### 3.3 Ownership and restore semantics

- Host state is a map `plugin_id -> u8 bitmask` of held panels.
- A panel is collapsed when its bit is set for at least one plugin.
- Calling `collapsed = true` twice is idempotent. Calling `false` clears only
  the calling plugin's bit. When the last bit clears, the original width or
  height is restored.
- On plugin disable, unload, trap, or host cleanup the host clears all of that
  plugin's bits. This mirrors `store_state_v2.rs` cleanup for
  `set-sidebar-collapsed`.
- The hook reads one atomic bitmask in the render path. It takes no lock there.

## 4. Host module layout

Same split and naming as `sidebar_collapse`:

```text
crates/phencord-host/src/panel_collapse/
  mod.rs      public(crate) API, init from scan report, health state, test exports
  hooks.rs    one inline hook per located function, original-call trampolines,
              all unsafe blocks with SAFETY comments, probe-room checks
  state.rs    plugin -> panel bits, atomic collapsed mask, lock order, cleanup,
              panic/drop guards, coordinator with sidebar collapse
  tests.rs    synthetic state/hook tests, lock-order test, cleanup and
              multi-plugin tests
```

Suggested additions outside that module:

| File | Change |
|---|---|
| `crates/phencord-host/src/lib.rs` | declare `mod panel_collapse;` |
| `crates/phencord-host/src/bootstrap.rs` | `panel_collapse::init(report)`; `panel_collapse_boot_state` returns `HookState::Skipped` at boot with the scan error or "hooks attach when a plugin asks for a collapse" |
| `crates/phencord-host/src/wasm_v2_io/backend.rs` | implement `set_panel_collapsed`; return `HostError::Unavailable` when a hook is not active |
| `crates/phencord-host/src/wasm_bridge/` | forward the import through the v2 host bridge like `set_sidebar_collapsed` |
| `crates/phencord-common/src/health.rs` | no new state variant; reuse `Pending`, `Active`, `Skipped`, `Failed` |
| `crates/phencord-host/src/sidebar_collapse/state.rs` | share the width coordinator, keep its public API unchanged |

If one panel grows beyond the file limit, split only the hook bodies into
`hooks/<panel>.rs`; `mod.rs`, `state.rs` and `tests.rs` keep their names so the
module still matches `sidebar_collapse`.

## 5. Anchored scanner and layout hooks

### 5.1 Locator shape

New files in `crates/phencord-sigscan/src/locate_plugins/`:

- `panel_collapse.rs` - `PanelCollapseSigs` and `locate_panel_collapse(&img)`.
- `panel_collapse_decode.rs` - decoding helpers for the layout-width functions
  and the GPUI type-name/location anchors.
- `panel_collapse_tests.rs` - synthetic x64 PE and arm64 Mach-O fixtures.

Existing integration points: `locate/mod.rs` (`ScanReport.panel_collapse`),
`locate/batch.rs` (add the anchors to the shared target set), the
`locate_all` aggregator, and the `phencord-sigscan` re-exports.

### 5.2 Anchoring and rel32 validation

No linear prologue scans. Every candidate comes from an anchored reference:

1. Find the anchor by its exact rodata string or panic-location suffix (for
   example the existing sidebar type name and `rail()` anchor pair for the
   server list, the member-list type/location pair, the title-bar type name,
   and the stable IDs after the ID patch).
2. Find code references to those anchors with `find_code_refs` and
   `index::code_refs`; follow callers with the existing `index` helper when a
   rendering helper is shared.
3. For every candidate instruction that carries a rel32 (call, jmp, RIP-relative
   LEA/MOV), validate it before accepting it:
   - instruction address and instruction end are inside an executable section
     of the image;
   - the decoded target equals the expected anchor, thunk, or helper (after
     following one outlined thunk where the existing decoder does that);
   - the target is inside a mapped executable range and not in data;
   - `.pdata` on PE and Mach-O function symbols bound the containing function;
   - there is unique match per panel and enough probe room
     (`HOOK_PROBE_BYTES`) for the inline hook.
4. Ambiguous, missing, out-of-range, or malformed candidates return
   `Err("panel_collapse: ...")` naming the panel and the missing anchor. They
   never fall back to guessing bytes near a function start.

`PanelCollapseSigs` stores one optional group per panel, so one missing panel
does not fail the others:

```rust
pub struct PanelCollapseSigs {
    pub rail:         Option<PanelHookSigs>,
    pub member_list:  Option<PanelHookSigs>,
    pub window_bar:   Option<PanelHookSigs>,
    pub user_area:    Option<PanelHookSigs>,
    pub search_panel: Option<PanelHookSigs>,
    pub call_window:  Option<PanelHookSigs>,
    pub forum_popout: Option<PanelHookSigs>,
    pub activity:     Option<PanelHookSigs>,
}
// PanelHookSigs has the width/height getter rva, the layout caller/site rva,
// and any decoded constant offsets that tests pin.
```

`locate_panel_collapse` returns `Ok(PanelCollapseSigs)` when the shared anchors
were decoded and at least the core layout sites were found; individual missing
panels remain `None` and become `Skipped`. The scan report uses the existing
`schema` bump (next version, `SCHEMA_V57`) and `check-phoenix-report.py` gains
a `validate_panel_collapse` rule. `scripts/discord_watch_issue.py` includes
`panel_collapse` in its broken-section list, and `scripts/phoenix_report_test_helpers.py`
gets a valid fixture plus a test file next to `test_phoenix_report_v56.py`.

### 5.3 Per-panel anchor targets and hooks

The exact strings and RVAs must be confirmed on each pinned build before the
hooks land. The table below fixes the target function and hook behavior so the
locator work has one contract.

| Panel | Function to hook (contract) | Anchor source (confirm on pinned builds) | Hook effect |
|---|---|---|---|
| Server List | Rail width source used by `sidebar_collapse` (`rail()`) plus the rail column layout | Reuse `sidebar_collapse` anchors: rail helper RVA and its callers/width arithmetic | Return `0.0` for rail width when collapsed; skip the rail boundary gap and resize hit area |
| Members List | Member pane column width helper called by the chat view render | Member-list type name and panic-location suffix, caller in the channel view; unique width getter | Return `0.0` for the member aside width so the chat column gets the space |
| Window Bar | Title-bar height/offset helper | `title-bar` type name, title-bar render/height caller; window controls live in the separate root child `window-controls` | Return `0.0` for the title bar height; leave `window-controls` and the frame drag region drawn by the host |
| User Area | Sidebar footer height helper | `user-panels-host`/account row type name and footer layout caller | Return `0.0` for the sidebar footer height; channel list grows to the bottom |
| Search Panel | Search results pane width helper | `search-results-panel` type name and results-pane layout caller | Return `0.0` for the results pane width; the separate Ctrl+F filter popup is untouched |
| Call Window | Call view root width/height or the stable-ID node's layout | First add stable ID `call-window`; then hook the owning voice layout column if `Hide` still leaves a strip | Remove the call pane from layout without ending the call; restore from the plugin button or shortcut |
| Forum Popout | Forum popout pane width helper | First add stable ID `forum-popout`; anchor on that ID and the popout layout caller | Zero the popout width; chat or forum list takes the space |
| Activity Panel | Activity panel width/height helper | First add stable ID `activity-panel`; the panel is inside `profile-popout` | Zero the activity section; the rest of the profile popout keeps its size |

Server list coordination: `sidebar_collapse` reads the real rail width to
compute `width_without_list`. The shared coordinator keeps the original values
separate from the hooked return values, so collapsing the rail does not change
the sidebar's baseline width, and collapsing the sidebar does not double-count
the rail. Both plugins can hold their state at the same time; releasing one
leaves the other correct.

For the three ID-less panels the first patch is intentionally small: add
`call-window`, `forum-popout` and `activity-panel` IDs to the GPUI roots and
the element-ID documentation. Measure `UiOp::Hide` with those IDs. Only where
the probe still shows an empty strip does the host width hook stay required.
This keeps the stable-ID change and the layout hook separable in review.

### 5.4 Availability matrix per build

Pinned targets are from `.github/phoenix-pins.json` (Stable channel). The live
test build is Windows x64 Phoenix `2.0.102204`.

| Target | Build | Server List | Members | Window Bar | User Area | Search | Call | Forum | Activity | Phase 3 |
|---|---|---|---|---|---|---|---|---|---|---|
| `win-x64` | 2.0.102170 pinned | Active (required) | Active (required) | Active (required) | Active (required) | Active (required) | Active after ID patch | Active after ID patch | Active after ID patch | Not in this proposal |
| `win-x64` | 2.0.102204 live | Active (measured target) | Active (measured target) | Active (measured target) | Active (measured target) | Active (measured target) | Stable ID + width hook | Stable ID + width hook | Stable ID + width hook | Not possible (measured) |
| `osx-arm64` | 2.0.102170 pinned | Active (required) | Active (required) | Active (required) | Active (required) | Active (required) | Active after ID patch | Active after ID patch | Active after ID patch | Not in this proposal |
| `win-arm64` | 2.0.102170 pinned | Skipped | Skipped | Skipped | Skipped | Skipped | Skipped | Skipped | Skipped | Not in this proposal |
| `osx-x64` | 2.0.102170 pinned | Skipped | Skipped | Skipped | Skipped | Skipped | Skipped | Skipped | Skipped | Not in this proposal |
| `linux-x64` | 2.0.102204 pinned | Skipped | Skipped | Skipped | Skipped | Skipped | Skipped | Skipped | Skipped | Not in this proposal |
| `linux-arm64` | disabled (no Stable build) | - | - | - | - | - | - | - | - | - |

Rules behind the matrix:

- `win-x64` and `osx-arm64` must resolve every hook for CI to pass. The pinned
  `win-x64` build is the release gate. If an anchor differs between the pinned
  build and a newer Stable, the locator returns `Err` for that panel and the
  panel state is `Skipped`, never `Failed`; CI's `allow_missing` entry is then
  added explicitly with a follow-up.
- `win-arm64` and `osx-x64` already mark `gpui` or `gpui.ui_tap` as
  `allow_missing` in the pins. `panel_collapse` is skipped there with the scan
  reason and the plugin keeps its `Hide` fallback.
- `linux-x64` already returns `Err` for `sidebar_collapse` because the width
  helper is inlined. New panel hooks stay `Skipped` on ELF unless a future
  Linux landing finds anchors; the report test for ELF requires an `Err`
  string, not a fabricated `Ok`.
- `linux-arm64` has no Stable build and stays disabled.

`HookState` mapping:

| Situation | `HookState` | Efficiency/plugin view |
|---|---|---|
| Boot, scan `Ok`, no plugin has asked for a collapse yet | `Skipped` | "hooks attach when a plugin asks for a collapse" |
| Scan `Err`, unsupported platform/arch, anchor missing, or no probe room | `Skipped` | limitation note for that panel; plugin keeps fallback |
| Plugin asks, hooks attach successfully | `Active` | panel controls its layout size |
| Scan `Ok`, hook site exists, but inline attach fails (for example no trampoline memory) | `Failed` | backend returns `Unavailable`; retry on the next request, no crash |

`ScanAvailability` gains a `panel_collapse` flag (and per-panel bits if the
plugin availability table wants panel-level notes). Existing table tests must
cover: plugin works with fallback when the scan section is missing; no plugin
claims a host-needed panel as native without `panel_collapse`; the server list
does not duplicate the sidebar limitation sentence.

## 6. SAFETY, lock order and fallback

### 6.1 SAFETY comments

Every unsafe operation in `hooks.rs` and `state.rs` gets a `SAFETY:` comment
that states the invariant, matching `sidebar_collapse`:

- install of each inline hook after the anchored locator proved the function
  start and probe room;
- trampoline call to the saved original function, valid only while the hook is
  active and the module is loaded;
- raw pointer to the function's typed signature, valid while Phoenix keeps the
  image mapped and the locator matched the pinned build;
- atomic reads/writes in the render path (no lock, no allocation, no panic);
- `transmute` of the original function pointer, guarded by the hook signature
  and the active-state check.

Hooks check "state initialized and panel active" before touching layout. If
they are not active they call the original immediately. No unwind crosses the
hook boundary: hook bodies are `extern "C"`-style or use the same
`catch_unwind` guard as `sidebar_collapse`.

### 6.2 Fixed lock order

One order, documented in `state.rs` and tested:

```text
panel_collapse::STATE
  -> sidebar_collapse::STATE
    -> wasm_v2_io state / plugin store
```

No path takes these in reverse. The render hook only reads atomics, so it
never takes any of these locks. `set_panel_collapsed` takes
`panel_collapse::STATE` first; when it must update sidebar collapse state (shared
rail/sidebar width), it follows the order above. Host cleanup from
`store_state_v2` releases panel collapse before or without holding a lock that
the hook path could wait for. State is restored from a `Drop` guard so a panic
or early return releases the plugin's bits, same pattern as the existing
`Saving` guard in `sidebar_collapse`.

### 6.3 Fallback when a hook is not found

- `init(report)` never panics. A missing section leaves all panel hooks
  inactive.
- `set_panel_collapsed` returns `false` when the panel's hook is not active;
  the wasm host maps this to `host-error::unavailable`.
- The plugin receives `unavailable`, keeps its current `Hide`/CSS behaviour,
  and may retry once per later user action. It does not reinstall or scan.
- At boot the health state is `Skipped` with the scan error or the lazy-attach
  sentence. No `Failed` for an unsupported or missing hook.
- A disabled plugin holds no bits, attaches no hooks, and costs zero work. On
  disable/trap the host releases all bits and clears the layout override.
- No hook is removed while Phoenix runs; cleanup only clears state and restores
  original widths/heights. This matches how `sidebar_collapse` avoids
  unpatching live code.

## 7. WIT, SDK, wasm-host and test checklist

### 7.1 WIT and generated bindings

- `wit/v3/host-ui-tap.wit`: add `panel-kind` and `set-panel-collapsed`.
- Regenerate bindings in `crates/phencord-wasm-host` / SDK WIT ABI files
  (`wit_abi_v2/host_api_v2.rs` and the corresponding generated imports).
- Keep `set-sidebar-collapsed` unchanged; both calls use
  `grant-v2::ui-tap-layout`.

### 7.2 wasm-host and SDK mocks

Mirror every point that `set-sidebar-collapsed` uses:

| Layer | File | Add |
|---|---|---|
| Host trait | `crates/phencord-wasm-host/src/backend.rs` | `set_panel_collapsed(&self, plugin_id, panel, collapsed) -> Result<(), HostError>` |
| WIT import | `crates/phencord-wasm-host/src/imports_v2_urls_ui.rs` | `panel_kind_from_wit`, grant check `UiTapLayout`, call backend, set `owned_v2` flag when `collapsed` |
| Owned state | `store_state_v2.rs` | track all held panels; `has_panel_collapse` in dirty check; on `cleanup`, call `set_panel_collapsed(..., false)` for each held panel |
| Mock backend | `mock_backend_impl.rs` / `mock_backend_impl_v2.rs` | record `(plugin, panel, collapsed)` calls and collapsed map; validate the enum |
| SDK error/context | `phencord-sdk/src/context_v2.rs`, `plugin_v2.rs` | `PanelKind` enum and `set_panel_collapsed`, plus the eight convenience methods |
| SDK mock | `testing/mock_v2_api.rs`, `tests_v2.rs` | record calls and collapsed state; test grant refusal, cleanup, idempotence |

Mock tests must cover: grant `UiTapLayout` missing gives the same permission
error as `set-sidebar-collapsed`; disabling a plugin clears its panels; two
plugins holding one panel keep it collapsed until both release; a failing or
unavailable backend returns `Unavailable` and does not mark state owned.

### 7.3 Synthetic sigscan tests and fixtures

Add fixture builders in `panel_collapse_tests.rs` for x64 PE and arm64 Mach-O,
matching the `sidebar_collapse_tests.rs` style (no Discord binaries in the
repo). Cases:

- one positive fixture per panel and one combined fixture with all eight;
- each anchor missing -> that panel `None` / error text naming the panel;
- rel32 pointing outside `.text` or to the wrong anchor -> rejected;
- duplicate candidate refs -> rejected, not first-match;
- no probe room or function ending at the section boundary -> rejected;
- inlined helper -> `Err` -> `Skipped` on Linux precedent;
- truncated image and invalid section table -> `Err`, no panic;
- pinned fixture snapshots for `win-x64` and `osx-arm64` field values once
  decoded.

Host tests in `panel_collapse/tests.rs` start with no real hooks: they test
state, ownership, cleanup, lock order, `Skipped` boot state and the render
decision function with a fake width getter. Add one synthetic attach test using
the same fixture harness as `sidebar_collapse` if it supports a test hook site.

### 7.4 Plugin-side tests and fallback

In `standalone-repo` (and in the mirrored plugin under `plugins/wasm/` when the
host side lands):

- keep the existing 28 tests green;
- add tests that a panel call returning `Unavailable` falls back to `Hide`
  and does not mark the panel as host-collapsed;
- add tests for release on disable and for store persistence of each newly
  enabled panel;
- do not import the new WIT function in a build meant for 0.3.16 (section 8).

### 7.5 Docs and checks

Upstream docs and scripts to update with the implementation:

- `docs/PLUGINS.md`: update the ChannelListCollapse row description once the
  plugin uses the hook (collapses channel list, server list, member list,
  message input, profile popout and others). The row text must match the
  plugin manifest description and the check below.
- `docs/SIGSCAN_FIX_GUIDE.md`: add the `panel_collapse` locator contract,
  anchor rules, rel32 validation, allowed synthetic fixtures and the "never
  linear prologue scan" rule.
- `docs/ADVANCED.md` / WIT comments: document `set-panel-collapsed` and the
  `panel-kind` values, the `Unavailable` meaning and auto-clear.
- `scripts/check_plugin_docs.py` must pass unchanged logic: every built-in
  plugin row and the "N built-in plugins" counts stay correct. If the plugin
  description changes, update both the manifest and the docs row.
- `bash scripts/check-file-lines.sh` must pass; split hook files if a file
  crosses the limit.
- `cargo fmt --check` with the pinned nightly toolchain and
  `cargo clippy --workspace --all-targets -- -D warnings` must pass.
- `python scripts/check_plugin_docs.py` and
  `python scripts/test_site_docs.py` must pass.
- `cargo test --workspace` (or the affected crates and CI-targeted tests)
  must pass, including `check-phoenix-report.py` tests and the availability
  table tests.

## 8. Plugin co-release rule

The new host import must land **with** the host in the same Phencord release,
never plugin-only:

- A WASM component that imports a function the running host does not export
  fails at instantiation; it does not get a catchable `Unavailable`. This was
  seen in round 1 when the probe referenced `set-sidebar-collapsed` on a host
  without it.
- Therefore the ChannelListCollapse build for 0.3.16 stays on the old API
  (three working panels). The build that imports `set-panel-collapsed` is
  produced and bundled only for the host release that implements it.
- The host change and the plugin update ship in the same release (same PR or
  a linked pair merged before the release tag; the release must not publish
  the new plugin build against an older host).
- If the project prefers a separate ABI world for the new import, the host must
  support the old and new worlds side by side. The generic call in
  `host-ui-tap` keeps that simple: only a plugin that calls it needs the new
  build.
- The plugin keeps its `Hide` fallback even after the host lands, so a hook
  that is `Skipped` on an unsupported build still leaves the three working
  panels usable.

## 8a. Round 4: config UI, hotkey family and missing items

### Config UI

The plugin settings stay on the existing host schema (`Bool`, `Select`,
`String`, `Number`), so every old key and value still loads. The labels are
short with one icon glyph per row (for example `▾ Channel list`, `✎ Message
input`, `◉ Profile popout`, `⌨ Channel list`, `◧ Collapse target`) and the
description is a short helper line instead of a sentence. Every shortcut
choice has a readable label such as `Ctrl+Shift+Backspace` and its default is
named in the row description. The header icon buttons are unchanged in
behaviour; their tooltip string now includes the active shortcut, for example
`Hide channel list (Ctrl+Shift+Backspace)`. A live test on 0.3.16 showed that
the host does not display a native tooltip for injected header buttons yet;
that needs host support (wrap the button in the native `mana-tooltip-hover`
element or add a tooltip option to the UI API).

One host limit remains: the 0.3.16 plugin settings modal has no per-row icon
field, no hover tooltip field and no group heading. A real icon-driven card
with native tooltips and grouped sections needs a host-side settings schema or
card extension. Until then the plugin uses compact glyph labels and helper
text, which is plugin-only and safe for updates.

### Hotkey family

Every shortcut uses the same `Ctrl+Shift` modifier family. All three shortcut
selects offer the same choices: Off, `Ctrl+Shift+Backspace`, `Ctrl+Shift+Delete`,
`Ctrl+Shift+Enter`, `Ctrl+Shift+Tab`, and `Ctrl+Shift+F8` through
`Ctrl+Shift+F12`. Defaults:

| Panel | Default shortcut |
|---|---|
| Channel list | `Ctrl+Shift+Backspace` |
| Message input | `Ctrl+Shift+F9` |
| Profile popout | `Ctrl+Shift+F10` |

Old config values do not break: `f8` to `f12` now mean `Ctrl+Shift+F8` to
`Ctrl+Shift+F12`, `ctrl-alt-backspace` maps to `Ctrl+Shift+Backspace`, and
`off` stays off. Shortcut keys and setting keys are unchanged, so existing
settings load without a reset. The plugin cannot write the host config back
(settings are read-only in the plugin API); the mapping happens at load time.

### Panel and function matrix

All 11 CollapsibleUI panels are listed. Three work on Phencord 0.3.16 with the
existing API; eight need host work. With phase 3 that is nine host-dependent
items.

| Panel | What it does | Settings | Shortcut | Works on 0.3.16? |
|---|---|---|---|---|
| Channel List | Collapses the server's channel list; whole sidebar via host call or the list alone | `showButton`, `collapseTarget`, `shortcut` | `Ctrl+Shift+Backspace` | Yes: `set_sidebar_collapsed` / `UiOp::Hide` on `channel-list-box` |
| Message Input | Hides the composer and lets the message list fill the height | `showMessageInputButton`, `shortcutMessageInput` | `Ctrl+Shift+F9` | Yes: `UiOp::Hide` on `composer-area` |
| User Profile | Hides and shows user profile popouts | `showProfileButton`, `shortcutProfile` | `Ctrl+Shift+F10` | Yes: `UiOp::Hide` on `profile-popout` |
| Server List | Collapses the server rail | none yet | none | No: rail strip stays; needs host rail collapse |
| Members List | Collapses the member list column | none yet | none | No: right strip stays; needs host member-list collapse |
| Window Bar | Collapses the title bar and keeps window controls reachable | none yet | none | No: `Hide` has no effect; needs host window-bar hook |
| Call Window | Collapses the call view without ending the call | none yet | none | No: no stable container ID; needs ID or host hook |
| User Area | Collapses the sidebar footer so the list reaches the bottom | none yet | none | No: footer strip stays; needs host user-area collapse |
| Search Panel | Collapses search results and lets chat grow | none yet | none | No: right strip stays; needs host search-panel collapse |
| Forum Popout | Collapses the forum popout pane | none yet | none | No: no stable container ID; needs ID or host hook |
| Activity Panel | Collapses the activity section | none yet | none | No: no stable container ID; needs ID or host hook |

Phase 3 (hover-expand, auto-collapse, transitions) has no host support and is
listed separately; it needs CSS/layout support and a layout-size readout.

### What is missing, split by owner

**Plugin-only (done in round 4):** short labels with icon glyphs, readable
shortcut names, one `Ctrl+Shift` family with fixed defaults, legacy value
mapping, header tooltips that show the active shortcut, and tests for the
family and old values. The plugin also follows the PR #79 habits: it asks for
UI targets and keybinds only while enabled, clears them on disable, releases
host collapse on disable, does not hide parents of the channel list, bounds
its store, and falls back to hiding only the channel list when the host call
is unavailable.

**Plugin-only (still open, optional):** no in-app reset button for remembered
collapsed servers/panels; duplicate shortcut choices are de-duplicated with
the channel list taking priority but there is no visible warning; the config
uses the host select list, not a key-capture control. These can be added in
the plugin later without host changes.

**Host-needed:** the eight panel collapse hooks (plus stable IDs for Call
Window, Forum Popout and Activity Panel); phase 3 hover-expand/auto-collapse;
richer settings rows (icons, hover tooltips, group headings) or a generic
settings-panel snapshot card; and a way to persist a migrated plugin config
(the plugin can read old values but cannot write the host config).

## 9. Phase 3 (separate follow-up)

Hover-expand, auto-collapse and transitions are not part of this proposal.
Round 2 showed element CSS rules are accepted but ignored on 0.3.16, and the
plugin API exposes no window or layout size. That work needs:

1. host CSS support for element rules such as `:hover`/height/width, or a
   host-driven collapse state with hover/expand support; and
2. a layout readout, for example `get-panel-rect(panel: panel-kind) ->
   size` (or a window-size callback), so auto-collapse can react to the real
   window width.

Do not put these calls in `set-panel-collapsed`; keep the panel collapse hook
small and testable. Track phase 3 as a separate issue once the eight panel
hooks are usable.

## 10. Open questions for aerosstube

1. Is one generic `set-panel-collapsed(panel-kind, bool)` preferred over eight
   named WIT functions? The plugin-side names stay per panel either way.
2. For Call Window, Forum Popout and Activity Panel, is adding stable IDs
   (`call-window`, `forum-popout`, `activity-panel`) acceptable first, with a
   width hook only where `Hide` still leaves a strip?
3. Should `win-arm64` and `osx-x64` stay `Skipped` for this feature, matching
   their `allow_missing` pins, or must the first PR resolve them?
4. Is the next scan schema version `v57` with `panel_collapse` as a
   `PanelCollapseSigs` section acceptable, or is a per-panel section layout
   preferred for `check-phoenix-report.py`?
