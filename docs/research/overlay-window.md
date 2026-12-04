# Research: a non-focus-stealing Overlay above full-screen apps (Tauri v2, macOS)

Ticket: [#5](https://github.com/andresousadotpt/talkr/issues/5). Researched 2026-12-04 against
Tauri 2.13.0, tao `06fac6c`, wry `58793d6`, tauri-nspanel 2.1.1 (`v2.1` @ `3ffa93e`), and Apple's AppKit docs.

## Question

How does a Tauri v2 app on macOS show the **Overlay**: a small borderless window at the bottom centre of
the active screen that:

- never takes focus from the app the user is dictating into,
- floats above everything, including full-screen apps and all Spaces,
- still takes clicks on its cancel and finish buttons, and
- draws a live waveform from mic levels at a smooth frame rate?

## Answer in one paragraph

Plain Tauri windows can't do this. Use **`tauri-nspanel`**, which changes the Overlay's Tauri
`NSWindow` into an `NSPanel` subclass. Give the panel these settings:

- `can_become_key_window: false`
- a **non-activating** style mask, added on top of the existing mask
- collection behaviour **`can_join_all_spaces | full_screen_auxiliary`**
- a raised window level
- `hides_on_deactivate(false)`
- `accept_first_mouse(true)` on the webview

Create it **once at startup, hidden**. Show it with `orderFrontRegardless` (`panel.show()`) and hide it
with `orderOut` (`panel.hide()`), both on the main thread. Never close, maximise or full-screen it. Before
each Dictation, place it on the target screen's `visibleFrame` with logical coordinates. Send mic levels
to its webview at about 30 Hz with `emit_to` or a `Channel`, and draw the waveform in
`requestAnimationFrame`. [Handy](https://github.com/cjpais/Handy) is an offline speech-to-text Tauri app
whose recording Overlay has a cancel button. It ships exactly this recipe and is the reference
implementation (source cited below).

## Why plain Tauri isn't enough

| Need | Plain Tauri `WebviewWindow` | Why it falls short |
|---|---|---|
| Shown without taking focus | `focusable(false)` makes tao's `canBecomeKeyWindow` return `false` ([tao window.rs L71-79](https://github.com/tauri-apps/tao/blob/06fac6cc5d00b4fa75f0a11856338318be1c4385/src/platform_impl/macos/window.rs#L71-L79)). But `show()` calls `makeKeyAndOrderFront` ([tao window_delegate.rs L601-605](https://github.com/tauri-apps/tao/blob/06fac6cc5d00b4fa75f0a11856338318be1c4385/src/platform_impl/macos/window_delegate.rs#L601-L605)), and the `focused(false)` builder option is broken on macOS ([tauri#9065](https://github.com/tauri-apps/tauri/issues/9065), open). | Showing still tries to make the window key. |
| Clicking a button doesn't activate talkr | Not possible. Only a panel can stop a click from activating the app: the non-activating style is defined for "a panel or a subclass of NSPanel" ([Apple: `nonactivatingPanel`](https://developer.apple.com/documentation/appkit/nswindow/stylemask-swift.struct/nonactivatingpanel)). | A click on cancel or finish would activate talkr and pull focus away from the app being dictated into. |
| Above full-screen apps | `alwaysOnTop` + `visibleOnAllWorkspaces` don't reach other apps' full-screen Spaces ([tauri#11488](https://github.com/tauri-apps/tauri/issues/11488), [tauri#5566](https://github.com/tauri-apps/tauri/issues/5566), [tauri#9556](https://github.com/tauri-apps/tauri/issues/9556)). The workarounds in those threads either convert the window to an `NSPanel` or hide the Dock icon with `Accessory`/`LSUIElement`, which changes the app's whole activation model. | Doesn't work reliably. |
| Native panel window type | Requested in [tauri#13034](https://github.com/tauri-apps/tauri/issues/13034) (open). | Not in Tauri core. |

The non-activating style is what settles it: an `NSWindow` cannot take a click without activating its
app, so the Overlay must be an `NSPanel`.

## Recommended approach

### 1. Dependency and plugin

```toml
[target.'cfg(target_os = "macos")'.dependencies]
tauri-nspanel = "2.1"   # 2.1.1 on crates.io; the v2.1 branch is the maintained line
```

Register it with `.plugin(tauri_nspanel::init())`. The crate enables Tauri's `macos-private-api` feature
([Cargo.toml](https://github.com/ahkohd/tauri-nspanel/blob/3ffa93ed14e0f8e857e43619b4157f2a685d35a4/Cargo.toml)).
The matching `app.macOSPrivateApi` config flag "is a no-op in Tauri 2.12.1+ because the APIs are always
enabled now"
([tauri-utils config.rs](https://github.com/tauri-apps/tauri/blob/dev/crates/tauri-utils/src/config.rs)). Using
private APIs only blocks the Mac App Store, and talkr is built from source.

### 2. Panel class and builder

This follows Handy's
[`overlay.rs`](https://github.com/cjpais/Handy/blob/7f9626b329e1f63fdca451a9bc82f0b74b217cc7/src-tauri/src/overlay.rs)
(L27-34 and L489-524) and tauri-nspanel's
[fullscreen example](https://github.com/ahkohd/tauri-nspanel/blob/3ffa93ed14e0f8e857e43619b4157f2a685d35a4/examples/fullscreen/src-tauri/src/main.rs),
adjusted for the pitfalls below:

```rust
tauri_panel! {
    panel!(OverlayPanel {
        config: {
            can_become_key_window: false,   // never takes keyboard focus
            can_become_main_window: false,
            is_floating_panel: true,
            hides_on_deactivate: false      // NSPanel defaults to true
        }
    })
}

let panel = PanelBuilder::<_, OverlayPanel>::new(app, "overlay")
    .url(WebviewUrl::App("overlay.html".into()))
    .size(Size::Logical(LogicalSize::new(W, H)))
    .position(/* computed, see section 4 */)
    .level(PanelLevel::Status)              // or Floating; see Open questions
    .transparent(true)
    .has_shadow(false)
    .no_activate(true)                      // don't activate talkr while the window is created
    .add_style_mask(StyleMask::empty().nonactivating_panel())   // ADD, don't replace
    .collection_behavior(CollectionBehavior::new()
        .can_join_all_spaces()
        .full_screen_auxiliary()
        .ignores_cycle())
    .with_window(|w| w
        .decorations(false)
        .transparent(true)
        .focusable(false)
        .accept_first_mouse(true)           // first click on a button reaches the webview
        .visible(false))
    .build()?;
panel.hide();
```

What each setting does, from Apple's docs:

- **`nonactivatingPanel`**: the panel "does not activate the owning app"
  ([Apple](https://developer.apple.com/documentation/appkit/nswindow/stylemask-swift.struct/nonactivatingpanel)).
- **`fullScreenAuxiliary`**: the window "displays on the same space as the full screen window"
  ([Apple](https://developer.apple.com/documentation/appkit/nswindow/collectionbehavior-swift.struct/fullscreenauxiliary)).
- **`canJoinAllSpaces`**: the window "can appear in all spaces"
  ([Apple](https://developer.apple.com/documentation/appkit/nswindow/collectionbehavior-swift.struct/canjoinallspaces)).
- **`ignoresCycle`**: the panel stays out of the window cycle (Cmd-\`)
  ([Apple](https://developer.apple.com/documentation/appkit/nswindow/collectionbehavior-swift.struct/ignorescycle)).
- **`hidesOnDeactivate`**: "The default value for NSWindow is false; the default value for NSPanel is
  true" ([Apple](https://developer.apple.com/documentation/appkit/nswindow/hidesondeactivate)). Set it to
  `false` so that opening and leaving talkr's settings window doesn't hide the Overlay in the middle of a
  Dictation.
- **`can_become_key_window: false`**: `canBecomeKey` is `false` here, so "attempts to make the window the
  key window are abandoned"
  ([Apple](https://developer.apple.com/documentation/appkit/nswindow/canbecomekey)). Keystrokes keep going
  to the app being dictated into.
- **`no_activate(true)`**: while Tauri creates the native window, the builder temporarily sets the app's
  activation policy to `Prohibited`, then restores it
  ([builder.rs L981-1011](https://github.com/ahkohd/tauri-nspanel/blob/3ffa93ed14e0f8e857e43619b4157f2a685d35a4/src/builder.rs#L981-L1011)).
- **`accept_first_mouse(true)`**: wry's `WKWebView` subclass returns this flag from `acceptsFirstMouse:`.
  The flag defaults to `false` and controls "whether clicking an inactive window also clicks through to
  the webview"
  ([wry lib.rs L727-732](https://github.com/tauri-apps/wry/blob/58793d6e882a848145e34e2c5612950f4c9de6c6/src/lib.rs#L727-L732),
  [wry_web_view.rs L59-61](https://github.com/tauri-apps/wry/blob/58793d6e882a848145e34e2c5612950f4c9de6c6/src/wkwebview/class/wry_web_view.rs#L59-L61);
  [Apple: `acceptsFirstMouse(for:)`](https://developer.apple.com/documentation/appkit/nsview/acceptsfirstmouse(for:))).
  The Overlay is never key, so without this flag the first click on cancel or finish may be swallowed.
  Handy doesn't set the flag and its cancel button works, so treat it as cheap insurance and confirm it
  in the prototype.

**The panel works without hiding the Dock icon.** Handy runs with the `Regular` activation policy while
its settings window is open and switches to `Accessory` only when it lives in the tray
([Handy lib.rs L123-128, L169-172](https://github.com/cjpais/Handy/blob/7f9626b329e1f63fdca451a9bc82f0b74b217cc7/src-tauri/src/lib.rs#L123-L172)).
Its Overlay works either way, so talkr's choice of activation policy, Dock icon and tray is independent
of the Overlay.

### 3. Showing and hiding

- **Show:** use `panel.show()`, which sends `orderFrontRegardless`
  ([panel.rs L347-351](https://github.com/ahkohd/tauri-nspanel/blob/3ffa93ed14e0f8e857e43619b4157f2a685d35a4/src/panel.rs#L347-L351)).
  Apple documents it as moving the window to the front of its level "even if its application isn't
  active, without changing either the key window or the main window"
  ([Apple](https://developer.apple.com/documentation/appkit/nswindow/orderfrontregardless())). Prefer it to
  Tauri's `WebviewWindow::show()`, which calls `makeKeyAndOrderFront`. Handy uses `show()` and gets away
  with it because the panel can't become key.
- **Hide:** use `panel.hide()`, which sends `orderOut:`.
- **Main thread:** every panel call must run on the main thread. The crate does no dispatching:
  "`Send`/`Sync` ... is an interoperability boundary, not permission"
  ([thread-safety.md](https://github.com/ahkohd/tauri-nspanel/blob/3ffa93ed14e0f8e857e43619b4157f2a685d35a4/docs/thread-safety.md)).
  The hotkey and audio code run on other threads, so wrap these calls in `AppHandle::run_on_main_thread`,
  as Handy does (overlay.rs L536-547).
- **Delayed hides:** if a hide is scheduled with a delay, for example after a "pasted" animation, tag it
  with a generation counter so a stale hide can't remove the Overlay of the next Dictation. Handy uses
  `OVERLAY_SHOW_GENERATION` for this (overlay.rs L553-556, L781-801).

### 4. Position and multiple monitors

- **Choosing the screen:** pick it at the moment the Overlay is shown.
  - Handy uses the screen under the mouse cursor: `AppHandle::cursor_position()` checked against
    `available_monitors()`, falling back to `primary_monitor()` (overlay.rs L200-232). Tauri also offers
    `monitor_from_point`
    ([tauri app.rs](https://github.com/tauri-apps/tauri/blob/dev/crates/tauri/src/app.rs)).
  - The alternative is the screen with the keyboard focus: `NSScreen.main` "refers to the screen
    containing the window that is currently receiving keyboard events"
    ([Apple](https://developer.apple.com/documentation/appkit/nsscreen/main)). For Dictation, that is the
    screen with the text cursor.
- **Bottom centre:** compute `x = screen.x + (screen.w - W) / 2` and
  `y = workArea.bottom - H - margin`, using `monitor.work_area()`. That is `visibleFrame`, which
  "does not include the area currently occupied by the dock and menu bar" and shouldn't be cached
  ([Apple](https://developer.apple.com/documentation/appkit/nsscreen/visibleframe)). Tauri fixed a wrong
  `work_area.position.y` on macOS in
  [tauri#14655](https://github.com/tauri-apps/tauri/pull/14655) (merged 2026-04-30, Tauri ≥ 2.11), so
  require at least that version.
- **Logical coordinates:** position with `LogicalPosition`. Tauri converts a `PhysicalPosition` using the
  scale factor of the monitor the window is currently on, so moves between screens with different DPI
  land in the wrong place (Handy overlay.rs L255-267).
- **When to reposition:** on every show, not only at creation. Monitors and the Dock change between
  Dictations.

### 5. Live waveform

- **Sending levels:** send one small payload per frame, for example 8–16 bar levels as `f32`, at about
  30 Hz, to the Overlay only:
  - `app.emit_to("overlay", "mic-level", levels)`, as Handy does (overlay.rs L824-858), or
  - a `tauri::ipc::Channel` handed over by the Overlay when it loads. Tauri's docs say "the event system
    is not designed for low latency or high throughput situations" and point to Channels for streaming
    ([Calling the frontend](https://v2.tauri.app/develop/calling-frontend/)).
- **Throttling:** throttle at the source. Don't emit from every audio callback, and don't emit while the
  Overlay is hidden. Every emit runs `eval_script` in the webview, and Handy traced unbounded
  WebKit memory growth to this path
  ([Handy#1279](https://github.com/cjpais/Handy/issues/1279), upstream
  [wry#1489](https://github.com/tauri-apps/wry/issues/1489), still open).
- **Drawing:** draw in `requestAnimationFrame` on a `<canvas>`, or animate CSS transforms. Interpolate
  between the ~30 Hz samples so the waveform moves smoothly at the display's refresh rate.

## Pitfalls

1. **Replacing the style mask aborts the process.** `style_mask(...)` or `set_style_mask(...)` throws an
   Objective-C exception that Rust can't unwind
   ([nspanel#120](https://github.com/ahkohd/tauri-nspanel/issues/120)). The maintainer's guidance is to
   use **`add_style_mask`** so Tauri's structural flags survive
   ([nspanel#123](https://github.com/ahkohd/tauri-nspanel/issues/123)). Handy still calls `style_mask`;
   don't copy that line.
2. **Never `maximize()`, `set_fullscreen()` or double-click-to-zoom a panel**: it crashes. Leave out
   drag regions, and if one is added, deny `core:window:internal-toggle-maximize`
   ([fullscreen example README](https://github.com/ahkohd/tauri-nspanel/blob/3ffa93ed14e0f8e857e43619b4157f2a685d35a4/examples/fullscreen/README.md);
   [nspanel#37](https://github.com/ahkohd/tauri-nspanel/issues/37)). A title bar also lets the user
   activate the app, so keep `decorations(false)`.
3. **Don't close the panel; reuse it.** Closing panels has caused AppKit panics and leaked webviews
   ([nspanel#93](https://github.com/ahkohd/tauri-nspanel/issues/93),
   [nspanel#119](https://github.com/ahkohd/tauri-nspanel/issues/119)). Creating a panel also costs a
   webview start-up. Create it once, then `show`/`hide` it.
4. **Calling AppKit from a non-main thread** is undefined behaviour, even though the panel handle
   compiles as `Send + Sync` (see section 3).
5. **A Tauri `show()`, `set_focus()` or a `focused(true)` window activates talkr.** `set_focus` calls
   `activateIgnoringOtherApps(true)`
   ([tao window_delegate.rs L610-621](https://github.com/tauri-apps/tao/blob/06fac6cc5d00b4fa75f0a11856338318be1c4385/src/platform_impl/macos/window_delegate.rs#L610-L621)).
   Nothing in the Dictation path may call these, or open/focus the settings window.
6. **The Overlay gets no keystrokes.** Because it is never key, an Esc-to-cancel shortcut (asked about
   in [#11](https://github.com/andresousadotpt/talkr/issues/11)) can't be handled inside the Overlay. It
   would need a global shortcut registered only while a Dictation is active, and that shortcut would
   swallow Esc from the app being dictated into.
7. **High window levels and input methods.** Above level 20, IME candidate windows could appear behind
   the panel ([nspanel#104](https://github.com/ahkohd/tauri-nspanel/issues/104)). This was fixed in
   2.1.x by [nspanel#132](https://github.com/ahkohd/tauri-nspanel/pull/132), so use ≥ 2.1.1.
8. **Intermittent cases.** A panel on all Spaces sometimes stops following Space changes until restart
   ([nspanel#76](https://github.com/ahkohd/tauri-nspanel/issues/76), no reproduction). Hiding a panel
   over a full-screen app sometimes jumps back to the desktop
   ([nspanel#68](https://github.com/ahkohd/tauri-nspanel/issues/68)). Neither has a known fix; test both
   while dogfooding.
9. **New macOS versions can change behaviour.** One user saw the panel act like a normal window on
   macOS 27 ([nspanel#123](https://github.com/ahkohd/tauri-nspanel/issues/123)); the maintainer traced
   it to a replaced style mask. Pin the crate version and re-test focus behaviour after each macOS
   upgrade.
10. **Single-maintainer crate.** tauri-nspanel is a community plugin, not part of Tauri. The risk is
    moderate: it is used by Handy, Cap, screenpipe, Vibe and others, and has 111k downloads. Keep all
    panel code behind a macOS-only `overlay` seam so a Tauri-native panel
    ([tauri#13034](https://github.com/tauri-apps/tauri/issues/13034)), or a few hundred lines of `objc2`
    copied from the crate, can replace it.

## Open questions for a decision ticket

- **Which screen:** the one under the mouse cursor (Handy's choice, simple and cross-platform) or the
  one with the keyboard focus (`NSScreen.main`, follows the text cursor, macOS-only)? These differ when
  the user types on one monitor while the mouse sits on another.
- **Window level:** `Status` (25, above the Dock; Handy's choice) or `Floating` (4, the nspanel
  fullscreen example's choice)? If the Overlay sits in `visibleFrame` above the Dock, both work. `Status`
  also covers an auto-hidden Dock that pops up.
- **Esc-to-cancel:** cancel by clicking only, or also with a global shortcut held only during a
  Dictation (pitfall 6)? This belongs to [#11](https://github.com/andresousadotpt/talkr/issues/11).
- **Prototype checks** that no source settles:
  - With `accept_first_mouse`, does the first click on cancel/finish register while another app is
    active?
  - Does `requestAnimationFrame` run at full rate in a non-key panel of an inactive app?
  - Does the Overlay appear over a full-screen app on a second monitor?

## Sources

Primary:
- Apple AppKit docs:
  - [`nonactivatingPanel`](https://developer.apple.com/documentation/appkit/nswindow/stylemask-swift.struct/nonactivatingpanel)
  - [`fullScreenAuxiliary`](https://developer.apple.com/documentation/appkit/nswindow/collectionbehavior-swift.struct/fullscreenauxiliary)
  - [`canJoinAllSpaces`](https://developer.apple.com/documentation/appkit/nswindow/collectionbehavior-swift.struct/canjoinallspaces)
  - [`ignoresCycle`](https://developer.apple.com/documentation/appkit/nswindow/collectionbehavior-swift.struct/ignorescycle)
  - [`hidesOnDeactivate`](https://developer.apple.com/documentation/appkit/nswindow/hidesondeactivate)
  - [`canBecomeKey`](https://developer.apple.com/documentation/appkit/nswindow/canbecomekey)
  - [`orderFrontRegardless`](https://developer.apple.com/documentation/appkit/nswindow/orderfrontregardless())
  - [`becomesKeyOnlyIfNeeded`](https://developer.apple.com/documentation/appkit/nspanel/becomeskeyonlyifneeded)
  - [`acceptsFirstMouse(for:)`](https://developer.apple.com/documentation/appkit/nsview/acceptsfirstmouse(for:))
  - [`NSScreen.main`](https://developer.apple.com/documentation/appkit/nsscreen/main)
  - [`visibleFrame`](https://developer.apple.com/documentation/appkit/nsscreen/visibleframe)
- tauri-nspanel source and docs @ [`3ffa93e`](https://github.com/ahkohd/tauri-nspanel/tree/3ffa93ed14e0f8e857e43619b4157f2a685d35a4):
  `src/builder.rs`, `src/panel.rs`, `docs/thread-safety.md`, `examples/fullscreen/`
- tao @ [`06fac6c`](https://github.com/tauri-apps/tao/tree/06fac6cc5d00b4fa75f0a11856338318be1c4385): `src/platform_impl/macos/{window.rs,window_delegate.rs}`
- wry @ [`58793d6`](https://github.com/tauri-apps/wry/tree/58793d6e882a848145e34e2c5612950f4c9de6c6): `src/lib.rs`, `src/wkwebview/class/wry_web_view.rs`
- Tauri: [`crates/tauri-utils/src/config.rs`](https://github.com/tauri-apps/tauri/blob/dev/crates/tauri-utils/src/config.rs), [`crates/tauri/src/app.rs`](https://github.com/tauri-apps/tauri/blob/dev/crates/tauri/src/app.rs), [Calling the frontend](https://v2.tauri.app/develop/calling-frontend/)

Reference implementation:
- Handy @ [`7f9626b`](https://github.com/cjpais/Handy/tree/7f9626b329e1f63fdca451a9bc82f0b74b217cc7): `src-tauri/src/overlay.rs`, `src-tauri/src/lib.rs`

Issue trackers:
- Tauri: [#13034](https://github.com/tauri-apps/tauri/issues/13034), [#11488](https://github.com/tauri-apps/tauri/issues/11488), [#9556](https://github.com/tauri-apps/tauri/issues/9556), [#9065](https://github.com/tauri-apps/tauri/issues/9065), [#5566](https://github.com/tauri-apps/tauri/issues/5566), [#14655](https://github.com/tauri-apps/tauri/pull/14655)
- wry: [#1489](https://github.com/tauri-apps/wry/issues/1489)
- tauri-nspanel: [#37](https://github.com/ahkohd/tauri-nspanel/issues/37), [#68](https://github.com/ahkohd/tauri-nspanel/issues/68), [#76](https://github.com/ahkohd/tauri-nspanel/issues/76), [#93](https://github.com/ahkohd/tauri-nspanel/issues/93), [#104](https://github.com/ahkohd/tauri-nspanel/issues/104), [#119](https://github.com/ahkohd/tauri-nspanel/issues/119), [#120](https://github.com/ahkohd/tauri-nspanel/issues/120), [#123](https://github.com/ahkohd/tauri-nspanel/issues/123), [#132](https://github.com/ahkohd/tauri-nspanel/pull/132)
- Handy: [#1279](https://github.com/cjpais/Handy/issues/1279)
