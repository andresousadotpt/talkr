# Lay out talkr as a Cargo workspace with one crate per seam

Each seam from ADR 0002 gets its own crate, so its boundary is a crate boundary the compiler enforces, separate agents can build separate crates in parallel, and incremental builds stay fast.

| Crate | Owns | Depends on |
|---|---|---|
| `talkr-dictation` | Dictation typestate, Commands, Transcript Fold steps, the seam traits | nothing OS-specific, Runtime-specific, Tokio or Tauri: plain `std` threads and channels, so it's tested with fakes and no async runtime |
| `talkr-transcribe` | `Transcriber` implementations, one module per **Runtime** | `talkr-dictation` |
| `talkr-audio` | `ChannelSource` implementations | `talkr-dictation` |
| `talkr-hotkey` | `HotkeyListener` implementations | `talkr-dictation` |
| `talkr-insert` | `TextInserter` implementations | `talkr-dictation` |
| `talkr-app` | Tauri shell, Overlay, settings, wiring concrete implementations into the core | all of the above |

Dependencies point inward: only `talkr-app` sees every crate, and `talkr-dictation` sees none.

## Considered Options

- **Single crate with a module per area:** simpler setup, but the boundaries are only enforced by `pub` visibility, and any agent can reach across them.

## Consequences

- The seam traits live in `talkr-dictation`, so the implementing crates never depend on each other.
- Lints are configured once under `[workspace.lints]` and inherited by every crate.
- A crate that grows a second responsibility gets split, not left to drift.
