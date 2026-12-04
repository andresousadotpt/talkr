# Keep History's text and audio, encrypted with a Keychain key the user never sees

**History** keeps each **Dictation**'s text and, unless "Keep audio" is off, the audio the **Model** heard (Opus, 24 kbps), so the user can replay it. Because recorded speech is more sensitive than text, History is encrypted at rest: on first launch talkr generates a random key and stores it in the macOS Keychain, SQLCipher encrypts the whole SQLite database (so full-text search keeps working), and each audio file is encrypted with the same key. The user never types, sees or approves anything. If the key is lost (Keychain reset, new Mac), the unreadable History is moved aside and a fresh one starts: there is no recovery, and the user documentation says so.

## Considered Options

- **Never store audio** (the original charting decision): dropped because replaying a Dictation was worth more to the user than a "text only" promise, and the promise survives as the "Keep audio" switch.
- **Plaintext with owner-only permissions, relying on FileVault:** the simplest option, rejected once audio was stored. Encryption costs the user nothing as long as the key lives in the Keychain.
- **Key in a file under `~/.talkr/`:** no friction but no protection, since anything that can read History can read the key.
- **A recovery passphrase:** rejected; it adds friction to protect a 90-day history.

## Consequences

- The Keychain ties the key to talkr's code signature. With one stable signing certificate, rebuilds keep access silently; if the certificate changes, macOS asks once and "Always Allow" fixes it.
- Keychain access is macOS-specific, so it needs a platform interface (ADR 0002) before Windows and Linux ports.
- SQLCipher brings cryptography dependencies into the workspace.
