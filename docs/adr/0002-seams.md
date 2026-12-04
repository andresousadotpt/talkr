# Put a seam at every planned point of variation, and keep the code behind it simple

talkr ships on macOS first but plans for Windows and Linux, and its **Catalog** will hold **Models** that run on more than one **Runtime**. These variations are known, not speculative, so each gets a seam now, with its pattern fixed here. Everywhere else, a pattern needs a second real case before it's introduced.

| Seam | Pattern | Varies by |
|---|---|---|
| `Transcriber`: audio in, **Transcript** out | Strategy | **Runtime**, one implementation each |
| `HotkeyListener`: raw key events in, Hotkey down/up out | Strategy | OS (macOS: `CGEventTap`, ADR 0001) |
| `ChannelSource`: one **Channel**'s audio frames | Strategy | OS × microphone / system audio |
| `TextInserter`: types text at the focused app's cursor | Strategy | OS |
| **Dictation** lifecycle (idle → capturing → transcribing → inserting) | Typestate, driven by Commands (`Start`, `Finish`, `Cancel`) | (none; one state machine, fed by Hotkey and **Overlay**) |
| **Transcript** post-processing (**Dictionary**, then any later steps) | Fold: an ordered list of `Transcript → Transcript` steps | Steps added over time |

The Dictation core depends only on these traits. The Tauri app picks the concrete implementations at startup (dependency inversion), so the core runs in tests against fakes, with no OS and no Model.

## Considered Options

- **KISS everywhere, extract traits when a second case arrives:** cheapest today. Rejected because the second OS and second Runtime are already planned, and extracting a trait after macOS code has spread through the Dictation logic is the expensive refactor this decision avoids.
- **Patterns proactively everywhere:** rejected. Every layer of indirection is paid for by every agent that reads the code later, and a wrong abstraction is harder to remove than a missing one is to add.

## Consequences

- Each seam's trait has one implementation today. That is deliberate, not speculative generality, and reviewers shouldn't flag it.
- New OS-specific or Runtime-specific code goes behind an existing seam. A new seam needs a new row in this table first.
- Platform implementations sit in `#[cfg(target_os = "...")]` modules inside the seam's crate (see ADR 0003); `unsafe` FFI stays in those modules.
