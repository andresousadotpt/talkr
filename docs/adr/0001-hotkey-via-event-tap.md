# Catch the Hotkey with a keyboard event tap, not Tauri's global-shortcut plugin

The default **Hotkey** is Right ⌘ on its own, with a quick tap for **Toggle mode** and a hold for **Hold mode** (the Superwhisper feel). `tauri-plugin-global-shortcut` sits on Carbon `RegisterEventHotKey`, which only registers a non-modifier key plus modifiers and cannot tell left from right ⌘, so it cannot catch a lone modifier at all. talkr therefore watches raw key events with a single `CGEventTap` for every binding (lone modifiers, Fn/🌐 and ordinary combos alike), running under the Accessibility grant that pasting already needs.

## Considered Options

- **Global-shortcut plugin with a combo default (e.g. ⌃Space):** no Accessibility dependency for the hotkey, keeps working under Secure Event Input, reports conflicts with other apps (`AlreadyRegistered`). Rejected: loses Right ⌘ and Fn/🌐, which is the experience we want.
- **Both backends** (event tap for lone modifiers, plugin for combos): rejected as two hotkey paths that must behave identically, for a case few users pick.

## Consequences

- The Hotkey only works once Accessibility is granted; onboarding must get it before the first Dictation.
- The tap goes blind while any app has Secure Event Input on, so talkr shows a "Hotkey paused" state in the menu bar instead of silently failing.
- Taps can't see other apps' shortcuts, so conflict checking is limited to a static deny-list of macOS shortcuts in the Settings recorder.
