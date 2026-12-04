# How can a Tauri app get a native macOS look?

Research for [#6](https://github.com/andresousadotpt/talkr/issues/6), part of the v1 map [#1](https://github.com/andresousadotpt/talkr/issues/1). Feeds the decision ticket [#13](https://github.com/andresousadotpt/talkr/issues/13) (frontend framework and macOS look).

Researched 2026-12-04 against Tauri **2.13.0**, `window-vibrancy` **0.8.1**, and the current Apple Human Interface Guidelines (HIG).

## Answer

There are two layers, and they need different tools:

1. **The native layer is Tauri config plus a little Rust, and it needs no frontend framework.** Tauri already exposes most of what makes a Mac window feel native: an overlay titlebar with the real traffic lights, hidden title, `NSVisualEffectView` materials (including Liquid Glass on macOS 26+), native app menus, and a menu-bar icon with a template image and a native menu.
2. **The web layer is CSS inside WKWebView.** WKWebView gives you SF via `system-ui`, light and dark mode via `prefers-color-scheme`, and Increase Contrast via `prefers-contrast`. It does **not** give you the user's accent colour (it is hard-coded to blue) or Reduce Transparency. Those two come from Rust and get pushed into CSS variables.

**Recommendation:** use native chrome through Tauri config: `titleBarStyle: "Overlay"` + `hiddenTitle`, plus a `sidebar` window effect behind a transparent sidebar column. Use a native `Menu` and a template-image tray icon that opens a menu, not a popover. Build the content with **Puppertino 2** (plain CSS, MIT, macOS component set) on a small, framework-agnostic setup. Puppertino ties us to no framework, so #13 can choose freely. If #13 picks React, shadcn/ui + Tailwind restyled toward macOS also works (Handy and Spacedrive both go that way). That costs more design effort for the same result. Add a small Rust module that reads `NSColor.controlAccentColor` and Reduce Transparency and sends them to the webview. Do not hand-roll traffic lights or use `decorations: false` on macOS.

## Options and trade-offs

### 1. Native window chrome (Tauri config, any frontend)

| Knob | What it does | Source |
|---|---|---|
| `titleBarStyle: "Visible"` | Normal titlebar. Zero effort, looks like a plain window. | [config schema `TitleBarStyle`][schema] |
| `titleBarStyle: "Transparent"` | Titlebar shows the window background colour. No HTML under it, so it avoids Overlay's caveats. | [schema][schema], [window customization][wincust] |
| `titleBarStyle: "Overlay"` + `hiddenTitle: true` | Real traffic lights float over your HTML. This is the "unified toolbar/sidebar" look of modern Mac apps. | [schema][schema] |
| `trafficLightPosition` | Moves the traffic lights. "Requires titleBarStyle: Overlay and decorations: true." | [schema][schema] |
| `transparent: true` + `windowEffects` | Applies an `NSVisualEffectView` material behind the webview. Materials include `sidebar`, `windowBackground`, `hudWindow`, `menu`, `popover`, `underWindowBackground`, …, plus `liquidGlassRegular` / `liquidGlassClear` (macOS 26+). You can list one Liquid Glass style and one classic material together, and Tauri falls back to the classic one on macOS 15 and below. Optional `state` (`followsWindowActiveState`) and `radius`. | [schema `WindowEffect`, `WindowEffectsConfig`][schema] |
| `decorations: false` | Removes the native titlebar entirely. The Tauri docs warn that macOS then loses features "such as moving or aligning the window". | [window customization][wincust] |
| `macOSPrivateApi` | No longer needed: "No-op in Tauri 2.12.1+ because the APIs are always enabled now." | [schema `AppConfig`][schema] |

Notes:

- `windowEffects` is a thin wrapper over the [`window-vibrancy`][vibrancy] crate, which Tauri 2.13 depends on directly ([tauri Cargo.toml][tauri-cargo]). Use the crate directly only for things the config can't express, such as reparenting the webview into an `NSGlassEffectView`. The webview needs `html, body { background: transparent }` for the material to show through ([window-vibrancy README][vibrancy]).
- **Overlay caveats** ([schema][schema]): the titlebar height varies by OS version, so leave room for the traffic lights. You need a `data-tauri-drag-region` ([window customization][wincust]). You also can't drag the window while it's unfocused (open issue [tauri#4316][t4316]).
- The `theme` config and the JS `getCurrentWindow().theme()` / `onThemeChanged()` / `setTheme()` follow or override system appearance ([schema][schema], [window.ts][windowts]). `setEffects()` / `clearEffects()` change materials at runtime.
- Helper plugins: [`tauri-plugin-decorum`][decorum] (MIT) insets the traffic lights and handles Windows snap layouts with a custom titlebar. [`tauri-nspanel`][nspanel] (Apache-2.0) turns a window into an `NSPanel`. Handy uses it, which matters for the **Overlay** ticket rather than this one.
- **HIG fit:** the sidebar should use a material ([HIG Sidebars][hig-sidebars]). Liquid Glass belongs to the "functional layer" (sidebars, toolbars), not app content: "Don't use Liquid Glass in the content layer" ([HIG Materials][hig-materials]). So `sidebar`, or Liquid Glass behind the sidebar on macOS 26+, fits. A whole-window glass effect does not.

### 2. Native menus and the menu-bar icon (Tauri API, any frontend)

- **App menu:** `Menu` / `Submenu` / `PredefinedMenuItem` / `CheckMenuItem`, in Rust or JS. On macOS the menu lives in the system menu bar. Every top-level entry must be a submenu, and the first submenu becomes the app menu ([Tauri window menu][menu]). The HIG fixes the app-menu order: About, Settings…, app items, Services, Hide/Hide Others/Show All, Quit ([HIG The menu bar][hig-menubar]). The **Settings** window opens with ⌘, and dims its minimize/zoom buttons ([HIG Settings][hig-settings]).
- **Tray (menu bar extra):** add the `tray-icon` cargo feature and use `TrayIconBuilder` with `.menu()`, `.show_menu_on_left_click()`, `.title()` and `.icon_as_template(true)` ([Tauri system tray][tray], [tray/mod.rs][traymod]). In 2.13 the config key `iconAsTemplate` was renamed `iconIsTemplate`. A template image uses only alpha, "so the system recolors it to match the menu bar in light and dark mode" ([schema `TrayIconConfig`][schema], [NSImage.isTemplate][nsimage-template]).
- **HIG for menu bar extras** ([HIG The menu bar][hig-menubar]): use a black-and-clear symbol (the menu bar is 24 pt high). "Display a menu — not a popover." Let people, not the app, decide whether the extra is shown. Don't rely on it being visible, because the system hides extras when space is short. This argues for a native tray menu over a webview popover window.

### 3. Content styling inside the webview (choose a frontend)

| Option | Frameworks it needs | Fit | Trade-offs |
|---|---|---|---|
| **Puppertino 2** ([repo][puppertino], [docs][puppertino-docs]) | **None.** Plain CSS, with optional vanilla-JS helpers for menus, popovers, sheets and the like. Works with any framework or none. | Built from Apple's HIG. Includes a macOS desktop bundle with sidebars, toolbars, segmented controls, switches, pop-up buttons and tables, plus Liquid Glass materials. Has `p-auto-dark-mode`, and honours reduced motion, reduced transparency and increased contrast. | Released 2026-10 (v2.0.0, MIT, ~1.2k stars, effectively one maintainer). Ships the system accents as fixed colours, so to follow the user's accent you override its variables (see §4). Install from npm and bundle it, never from the CDN shown in the README: talkr only touches the network to download a Model. |
| **shadcn/ui + Tailwind, restyled toward macOS** ([shadcn/ui][shadcn]; ports: [shadcn-vue][shadcn-vue], [shadcn-svelte][shadcn-svelte]) | React, or Vue / Svelte through community ports, plus Tailwind. | This is what well-known Tauri apps actually ship: [Handy][handy] (offline speech-to-text, React + Tailwind) and [Spacedrive][spacedrive] (React 19 + Tailwind + Radix). | Accessible primitives and a big ecosystem, but it looks "web" until you restyle it, so all the macOS fidelity is our own design work. |
| **React Aria Components** ([react-spectrum][react-aria]) | React | Unstyled and accessible, with strong keyboard and focus behaviour. | Same as shadcn: all the visuals are ours. |
| **react-desktop** ([repo][react-desktop]) | React | macOS High Sierra components. | Last push 2023-07 and outdated visually. Avoid. |
| **Native AppKit/SwiftUI pieces over the webview** ([tauri-macos-native-ui][native-ui], [tauri-nspanel][nspanel]) | Any, plus Swift/objc2 | Real `NSPopover`, `NSPanel`, toasts. | macOS-only code paths, so each needs a fallback on Windows/Linux. Use sparingly. |

### 4. System font, accent colour, dark mode in WKWebView

What WKWebView gives for free (Safari support data from [MDN browser-compat-data][bcd]):

- **Font:** `font-family: system-ui` (`-apple-system`) renders SF (Safari 9+/11+). Also `ui-monospace` and `ui-rounded`. MDN notes `system-ui` is meant for UI, not long text ([MDN font-family][mdn-font]). The HIG says to use system fonts through the API and never embed SF ([HIG Typography][hig-typography]).
- **Dark mode:** `@media (prefers-color-scheme)` (Safari 12.1+) and `color-scheme: light dark` for form controls. The HIG says to follow the system setting and avoid an app-specific appearance toggle ([HIG Dark Mode][hig-dark]).
- **Increase Contrast:** `@media (prefers-contrast)` (Safari 14.1+).

What it does **not** give:

- **Accent colour.** The CSS `AccentColor` keyword is "a fixed value (blue)" in Safari ([BCD][bcd]). WebKit's own `-apple-system-control-accent` returns the real `controlAccentColor` only when the web view opts into "system appearance". Otherwise it is "Hardcoded to avoid exposing a user appearance preference to the web for fingerprinting" ([WebKit RenderThemeMac.mm][webkit]). A code search of wry (Tauri's webview layer) finds no such opt-in (`_setUseSystemAppearance`), and a request for a Tauri accent-colour API ([tauri#8590][t8590]) has been open since 2024-01. The HIG expects sidebar icons and selection highlights to follow the user's accent ([HIG Sidebars][hig-sidebars], [HIG Color][hig-color]).
  → **Workaround:** read [`NSColor.controlAccentColor`][nscolor-accent] in Rust (via `objc2-app-kit`, already in Tauri's tree). Send it to the webview as a CSS custom property, and resend it on [`NSSystemColorsDidChangeNotification`][nscolor-change]. This is a small piece of macOS-only Rust behind a seam. On Windows/Linux the property can be read from the OS or fall back to a fixed accent.
- **Reduce Transparency.** `prefers-reduced-transparency` is not supported in Safari ([BCD][bcd], [WebKit bug 175497](https://webkit.org/b/175497)). The native vibrancy layer adapts by itself, but CSS `backdrop-filter` surfaces don't. Either avoid CSS blur, or send the `NSWorkspace` accessibility flag over the same Rust bridge.

## Real Tauri apps, for reference

| App | Chrome | Frontend |
|---|---|---|
| [Spacedrive][spacedrive-conf] | `hiddenTitle`, `transparent`, `windowEffects: { effects: ["sidebar"], state: "followsWindowActiveState", radius: 9 }` | React 19, Tailwind, Radix |
| [Yaak][yaak-window] | Overlay titlebar + `hidden_title` on macOS, `decorations(false)` elsewhere (with a "use native titlebar" option). Custom traffic-light positioning in [`yaak-mac-window`][yaak-mac]. | React 19, Tailwind |
| [Handy][handy] (offline speech-to-text, the closest analogue to talkr) | Standard titlebar, `tauri-nspanel` for its floating recording indicator | React 18, Tailwind 4 |
| [Cap][cap] | Has moved its desktop app off Tauri to GPUI (`apps/desktop-gpui`). One data point that the webview look has a ceiling some teams don't accept. | n/a |

## What carries over to Windows/Linux

| Piece | Windows | Linux |
|---|---|---|
| `titleBarStyle`, `hiddenTitle`, `trafficLightPosition` | Ignored (macOS-only) | Ignored |
| `windowEffects` | Mica / Acrylic / Blur through the same `windowEffects` key | **Unsupported**: the compositor decides ([schema][schema], [window-vibrancy][vibrancy]) |
| Overlay titlebar layout | Needs `decorations(false)` + custom controls (Yaak's pattern; [decorum][decorum] keeps snap layouts) | Same, or keep native decorations |
| Native menu | Rendered inside the window, not a global menu bar ([menu docs][menu]) | Same |
| Tray | Works; template images are macOS-only | Icon and menu work, but tray click events are not emitted ([tray docs][tray]) |
| Puppertino / CSS | Renders, but looks like macOS on Windows. Fine for a Mac-first tool, or swap the theme later. | Same, on WebKitGTK |
| `system-ui`, `prefers-color-scheme` | Work (WebView2) | Work (WebKitGTK) |
| Accent-colour bridge | Needs a Windows implementation behind the same seam, or a fixed fallback | Fixed fallback |

So everything degrades gracefully if the window code branches on `cfg(target_os)` once, at window creation, and the accent and transparency bridge sits behind one platform seam.

## Open questions for #13

- **Framework:** Puppertino keeps this choice free, while shadcn/ui pushes towards React. Which framework (or none) does talkr use?
- **Puppertino vs. our own CSS:** take on a young v2 dependency (one maintainer), or hand-write a small macOS-flavoured stylesheet for four screens (settings, History, Models, Dictionary)?
- **Minimum macOS:** if v1 targets macOS 26+, use Liquid Glass behind the sidebar with `sidebar` as the fallback. Otherwise use `sidebar` alone.
- **Window shape:** one main window with a sidebar (History / Models / Dictionary / Settings), or a separate HIG-style Settings window opened with ⌘, alongside a main window?

## Sources

[schema]: https://github.com/tauri-apps/tauri/blob/tauri-v2.13.0/crates/tauri-schema-generator/schemas/config.schema.json
[wincust]: https://v2.tauri.app/learn/window-customization/
[menu]: https://v2.tauri.app/learn/window-menu/
[tray]: https://v2.tauri.app/learn/system-tray/
[traymod]: https://github.com/tauri-apps/tauri/blob/dev/crates/tauri/src/tray/mod.rs
[windowts]: https://github.com/tauri-apps/tauri/blob/dev/packages/api/src/window.ts
[tauri-cargo]: https://github.com/tauri-apps/tauri/blob/dev/crates/tauri/Cargo.toml
[t4316]: https://github.com/tauri-apps/tauri/issues/4316
[t8590]: https://github.com/tauri-apps/tauri/issues/8590
[vibrancy]: https://github.com/tauri-apps/window-vibrancy
[decorum]: https://github.com/clearlysid/tauri-plugin-decorum
[nspanel]: https://github.com/ahkohd/tauri-nspanel
[native-ui]: https://github.com/niraj-khatiwada/tauri-macos-native-ui
[puppertino]: https://github.com/codedgar/Puppertino
[puppertino-docs]: https://puppertino.com/
[shadcn]: https://github.com/shadcn-ui/ui
[shadcn-vue]: https://github.com/unovue/shadcn-vue
[shadcn-svelte]: https://github.com/huntabyte/shadcn-svelte
[react-aria]: https://github.com/adobe/react-spectrum
[react-desktop]: https://github.com/gabrielbull/react-desktop
[handy]: https://github.com/cjpais/Handy
[spacedrive]: https://github.com/spacedriveapp/spacedrive
[spacedrive-conf]: https://github.com/spacedriveapp/spacedrive/blob/main/apps/tauri/src-tauri/tauri.conf.json
[yaak-window]: https://github.com/mountain-loop/yaak/blob/main/crates-tauri/yaak-window/src/window.rs
[yaak-mac]: https://github.com/mountain-loop/yaak/blob/main/crates-tauri/yaak-mac-window/src/mac.rs
[cap]: https://github.com/CapSoftware/Cap
[bcd]: https://github.com/mdn/browser-compat-data
[mdn-font]: https://developer.mozilla.org/en-US/docs/Web/CSS/font-family
[webkit]: https://github.com/WebKit/WebKit/blob/main/Source/WebCore/rendering/mac/RenderThemeMac.mm
[nscolor-accent]: https://developer.apple.com/documentation/appkit/nscolor/controlaccentcolor
[nscolor-change]: https://developer.apple.com/documentation/appkit/nscolor/systemcolorsdidchangenotification
[nsimage-template]: https://developer.apple.com/documentation/appkit/nsimage/istemplate
[hig-menubar]: https://developer.apple.com/design/human-interface-guidelines/the-menu-bar
[hig-materials]: https://developer.apple.com/design/human-interface-guidelines/materials
[hig-sidebars]: https://developer.apple.com/design/human-interface-guidelines/sidebars
[hig-settings]: https://developer.apple.com/design/human-interface-guidelines/settings
[hig-typography]: https://developer.apple.com/design/human-interface-guidelines/typography
[hig-color]: https://developer.apple.com/design/human-interface-guidelines/color
[hig-dark]: https://developer.apple.com/design/human-interface-guidelines/dark-mode

- Tauri: [config schema (v2.13.0)][schema], [window customization][wincust], [window menu][menu], [system tray][tray], [`tray/mod.rs`][traymod], [`window.ts`][windowts], [Cargo.toml][tauri-cargo], issues [#4316][t4316] and [#8590][t8590]
- Crates and plugins: [window-vibrancy][vibrancy], [tauri-plugin-decorum][decorum], [tauri-nspanel][nspanel], [tauri-macos-native-ui][native-ui]
- CSS and component libraries: [Puppertino][puppertino] ([docs][puppertino-docs]), [shadcn/ui][shadcn], [shadcn-vue][shadcn-vue], [shadcn-svelte][shadcn-svelte], [React Aria / react-spectrum][react-aria], [react-desktop][react-desktop]
- Web platform: [MDN browser-compat-data][bcd] (`css.types.color.system-color`, `css.at-rules.media`, `css.properties.font-family`), [MDN font-family][mdn-font], [WebKit RenderThemeMac.mm][webkit]
- Apple: [`NSColor.controlAccentColor`][nscolor-accent], [`NSSystemColorsDidChangeNotification`][nscolor-change], [`NSImage.isTemplate`][nsimage-template]; HIG: [The menu bar][hig-menubar], [Materials][hig-materials], [Sidebars][hig-sidebars], [Settings][hig-settings], [Typography][hig-typography], [Color][hig-color], [Dark Mode][hig-dark]
- Apps: [Spacedrive tauri.conf.json][spacedrive-conf], [Yaak window.rs][yaak-window], [Yaak mac.rs][yaak-mac], [Handy][handy], [Cap][cap]
