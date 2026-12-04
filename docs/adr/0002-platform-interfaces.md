# Put a platform interface only where another OS or Runtime needs different code, and keep the code behind it simple

talkr ships on macOS first but plans for Windows and Linux, and its **Catalog** will hold **Models** that run on more than one **Runtime**. These variations are known, not speculative, so each gets a **Platform interface** now. The rule: a platform interface exists only where another OS (or another **Runtime**) would do the *same thing* with *different code*. Something that exists only on macOS gets no platform interface; it is macOS-only code in a `#[cfg(target_os = "macos")]` module. Everywhere else, a pattern needs a second real case before it's introduced.

| Platform interface | What it does | Varies by | Trait lives in (the crate that calls it) |
|---|---|---|---|
| **Transcriber** | a **Dictation**'s audio in, text out | **Runtime** (via the **Worker**, below) | `talkr-core` |
| **Hotkey listener** | reports **Hotkey** down/up | OS (macOS: `CGEventTap`, ADR 0001) | `talkr-core` |
| **Text inserter** | puts text at the focused app's cursor and names that app | OS | `talkr-core` |
| **Channel source** | one **Channel**'s audio frames | OS × **Channel** (v1 implements the microphone only; system audio arrives with **Recordings**) | `talkr-core` |
| **Media controller** | pauses what's playing at Dictation start, resumes only what it paused | OS (macOS: MediaRemote; Windows: GSMTC; Linux: MPRIS) | `talkr-core` |
| **Key store** | keeps **History**'s encryption key in the OS's secret storage | OS (macOS: Keychain, ADR 0005) | `talkr-history` |
| **Permissions** | microphone permission status, and opening the OS settings to grant it | OS | `talkr-app` |
| Runtime plug point, inside the **Worker** | runs a **Model** on one Runtime | **Runtime** (transcribe.cpp today) | `talkr-transcribe` |

Two patterns that are not platform interfaces stay as drafted:

| Concern | Pattern |
|---|---|
| **Dictation** lifecycle (idle → capturing → transcribing → inserting) | Typestate, driven by Commands (`Start`, `Finish`, `Cancel`) |
| Post-processing of the **Model**'s text (**Dictionary** **Replacements**, then any later steps) | Fold: an ordered list of text → text steps |

## How transcription crosses a process

The **Dictation core** calls the **Transcriber** and knows nothing more. The one Transcriber talkr ships, the **Worker transcriber**, sends the audio to the **Worker**, a background program built from `talkr-transcribe` that loads the **Active Model** and runs it behind the Runtime plug point. The process boundary is a detail of one implementation, so a test fake replaces the whole chain, and `talkr-bench` and the kill-on-connect test call the Runtime plug point directly.

## What gets no platform interface

- **Secure Input detection** ("Hotkey paused") and **Accessibility** permission: macOS-only concepts. macOS-only code inside the Hotkey listener's macOS implementation and `talkr-app`.
- **Accent colour / Reduce Transparency:** UI glue in `talkr-app`, not something the core swaps.
- **Open at login:** `tauri-plugin-autostart` already abstracts every OS.
- **Saving History, choosing the Model file:** don't vary by OS. The Dictation core reports each finished Dictation (text, audio, Model, timings, target app) with its other states; `talkr-app` saves it via `talkr-history` and tells the Transcriber which Model to use. The core never touches storage or the **Model store**.
- **Clipboard save/restore:** part of how the macOS **Text inserter** pastes. The platform interface reports Pasted, Left on clipboard, or an error.

## Considered Options

- **KISS everywhere, extract traits when a second case arrives:** cheapest today. Rejected because the second OS and second Runtime are already planned, and extracting a trait after macOS code has spread through the Dictation logic is the expensive refactor this decision avoids.
- **Patterns proactively everywhere:** rejected. Every layer of indirection is paid for by every agent that reads the code later, and a wrong abstraction is harder to remove than a missing one is to add.
- **All platform interfaces in `talkr-core`:** one rule, but it puts traits the core never calls (Key store, Permissions) in the core. Rejected: a trait lives in the crate that calls it.
- **The process boundary as the platform interface** (the core speaks the Worker protocol): rejected; it leaks a process into the core and every test.

## Consequences

- Each platform interface has one implementation today. That is deliberate, not speculative generality, and reviewers shouldn't flag it.
- New OS-specific or Runtime-specific code goes behind an existing platform interface. A new platform interface needs a new row in this table first.
- Where the OS implementations live is in ADR 0003. `unsafe` FFI stays in `#[cfg(target_os)]` modules.
