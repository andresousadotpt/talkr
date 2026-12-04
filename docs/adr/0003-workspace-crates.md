# Lay out talkr as a Cargo workspace with a crate per enforced boundary

talkr is one Cargo **Workspace**. A **Crate** exists where a boundary has to be *enforced*, by the compiler or by `cargo-deny`, not one per **Platform interface**: the OS platform interfaces are small and never call each other, so separate crates for them would add bookkeeping and enforce nothing.

| Crate | Owns | Depends on |
|---|---|---|
| `talkr-core` | the **Dictation core**: lifecycle typestate and Commands, the Fold of text steps (**Dictionary** **Replacements**), and the traits of the platform interfaces it calls (**Transcriber**, **Hotkey listener**, **Text inserter**, **Channel source**, **Media controller**) | nothing OS-specific, Runtime-specific, Tokio or Tauri: plain `std` threads and channels, so it's tested with fakes and no async runtime |
| `talkr-platform` | the OS implementations of `talkr-core`'s platform interfaces, one `#[cfg(target_os)]` module per OS | `talkr-core` |
| `talkr-transcribe` | the **Worker transcriber**, the **Worker** program (a `[[bin]]` target) and the Runtime plug point with one module per **Runtime** (`transcribe-cpp` today) | `talkr-core` |
| `talkr-download` | the only networked code: stream one HTTPS URL to a temp file, SHA-256 while streaming, the Hugging Face `X-Linked-ETag` lookup, HTTPS-only redirects | none of talkr's |
| `talkr-models` | the compiled-in **Catalog**, the **Model store** under `~/.talkr/`, imports, the format check, the **Active Model** | `talkr-download` |
| `talkr-history` | **History** and the Dictionary in one SQLCipher database, Opus audio encrypted per file, the **Key store** platform interface with its OS implementations in `#[cfg(target_os)]` modules | none of talkr's |
| `talkr-app` | Tauri shell, **Overlay**, windows, tray, the **Permissions** platform interface with its OS implementations, and wiring every concrete implementation together | all of the above |
| `talkr-bench` | developer tool that measures Models; `publish = false`, never bundled | `talkr-transcribe` |

## Rules

- **A platform interface lives in the crate that calls it.** Its OS implementations sit next to it in `#[cfg(target_os)]` modules, except for `talkr-core`'s platform interfaces, whose implementations live in `talkr-platform` because the core must stay OS-free. (Putting Key store's or Permissions' macOS code in `talkr-platform` would create a dependency cycle, which Cargo forbids.)
- **Dependencies point inward.** Only `talkr-app` sees every crate. The Dictation core reports states and finished Dictations; `talkr-app` updates the Overlay and saves History.
- **Only `talkr-download` may depend on HTTP crates**, enforced by `cargo-deny` `[bans]` (see the network decision).
- **History's dependencies** (checked 2026-12-04, none pulls in networking code on any OS): `rusqlite` with `bundled-sqlcipher` (CommonCrypto on macOS, no OpenSSL; CI must not set `OPENSSL_DIR`), `opus` (libopus; needs `cmake` at build time), `chacha20poly1305` (`XChaCha20Poly1305`, random nonce per file), `security-framework` for the Keychain (`keyring` deferred to the port: its Linux backend pulls in zbus).

## Considered Options

- **One crate per platform interface** (the first draft, ~13 crates): boundaries between OS platform interfaces that never call each other enforce nothing, and each crate costs a `Cargo.toml` and dependency bookkeeping.
- **Single crate with a module per area:** boundaries only by `pub` visibility; can't confine HTTP to one place for `cargo-deny`, and the core couldn't be guaranteed free of OS, Tokio and Tauri.
- **Download code inside `talkr-models`:** one fewer crate, but the whole Model code would become the crate allowed to network, so the privacy audit gets bigger.

## Consequences

- Lints are configured once under `[workspace.lints]` and inherited by every crate.
- A crate that grows a second responsibility gets split, not left to drift.
- A Windows or Linux port adds `#[cfg(target_os)]` modules in `talkr-platform`, `talkr-history` and `talkr-app`, and no new crate.
