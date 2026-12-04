# talkr

A private, offline speech-to-text app for the desktop. Speech never leaves the user's machine.

## Language

**Dictation**:
Speaking so that the transcribed text is typed into whatever app currently has focus, at its cursor.
_Avoid_: Voice typing, speech input

**Recording**:
A capture of one or more **Channels** over time that is transcribed into a **Transcript**, either live or after the capture ends.
_Avoid_: Session, meeting

**Channel**:
One audio source in a **Recording**: either the microphone or the system's audio output.
_Avoid_: Track, stream, input

**Transcript**:
The text produced from a **Recording**, attributed to the **Channel** each part came from.
_Avoid_: Notes, output

**Model**:
A speech-to-text model that runs entirely on the user's machine; downloading it is the only time talkr touches the network.
_Avoid_: Engine, AI

**Runtime**:
The on-device inference library a **Model** runs on (e.g. whisper.cpp). Each **Model** in the **Catalog** names the one **Runtime** it needs.
_Avoid_: Engine, backend

**Active Model**:
The one **Model**, chosen by the user, that transcribes every **Dictation**.
_Avoid_: Current model, selected model, default model

**Catalog**:
The curated list of **Models** talkr offers to download, each labelled with the languages it handles.
_Avoid_: Store, marketplace, registry

### Dictation

**Hotkey**:
The one key or key combination, chosen by the user, that starts and ends a **Dictation**. How long it is held decides between **Hold mode** and **Toggle mode**.
_Avoid_: Shortcut, keybind, trigger

**Hold mode**:
A way of driving **Dictation** where holding the **Hotkey** down starts it and releasing the **Hotkey** ends it.
_Avoid_: Push-to-talk, PTT

**Toggle mode**:
A way of driving **Dictation** where a quick tap of the **Hotkey** starts it and the next tap ends it.
_Avoid_: Latch, hands-free

**Overlay**:
The small indicator at the bottom of the screen that is visible only while a **Dictation** is active, and offers to cancel or finish it.
_Avoid_: HUD, popup, pill

**Dictionary**:
The user's own list of words and replacements applied to what a **Model** transcribes.
_Avoid_: Vocabulary, glossary

**History**:
The locally kept text of past **Dictations**. It never includes audio.
_Avoid_: Log, archive

### Code

**Seam**:
"A place where you can alter behavior in your program without editing in that place." Michael Feathers, _Working Effectively with Legacy Code_ (2004); see also Martin Fowler, [Legacy Seam](https://martinfowler.com/bliki/LegacySeam.html).
In talkr: a trait at a planned place where talkr swaps one implementation for another, one per OS or per **Runtime** (e.g. `Transcriber`, `TextInserter`). The full list is in `docs/adr/0002-seams.md`, and the crate each one lives in is in `docs/adr/0003-workspace-crate-per-seam.md`.
Put simply: the core calls a trait (an interface, in other languages) and doesn't know which implementation it gets. Startup code picks one (macOS, Windows, a test fake), so behavior changes without editing the core. A `match` on a value inside the core is not a seam. Examples of both are in `docs/examples/seam.rs`.
_Avoid_: Variation point, extension point, port, plugin
