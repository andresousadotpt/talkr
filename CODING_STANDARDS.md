# Coding Standards

Rules the reviewer applies to Rust diffs. Each is a judgement call: flag it with the rule name, quote the hunk, and name the fix. Rules marked _hard violation_ block the change. Anything Clippy or `rustfmt` enforces belongs to them, not here: the lint set is in `docs/adr/0004-lint-baseline.md`.

Sources: [Rust Design Patterns](https://rust-unofficial.github.io/patterns/) and the principles in `docs/research/coding-principles.md` (SOLID, YAGNI, DRY, Demeter, Ousterhout, Rust API Guidelines, real-time audio), filtered to what a privacy-first desktop app that calls into C needs. Use domain names from `GLOSSARY.md` for types and modules (`Recording`, `Channel`, `Transcript`, `Hotkey`), never their _Avoid_ synonyms.

## Architecture

Seams are planned strategically; the code behind each one stays simple. The seams and their patterns are listed in `docs/adr/0002-seams.md`, the crate layout in `docs/adr/0003-workspace-crate-per-seam.md`. Read both before reviewing a diff that touches more than one crate.

**Stay behind the seam.** OS-specific or Runtime-specific code lives behind its seam's trait, inside that crate's `#[cfg(target_os)]` or per-Runtime module. A `cfg(target_os)`, macOS API, or Runtime type appearing in `talkr-dictation`, or in any crate other than the one that owns it, is a _hard violation_.

**Point inward.** `talkr-dictation` depends on nothing OS-specific, Runtime-specific, Tokio or Tauri; implementing crates never depend on each other; only `talkr-app` wires concrete types into the core. A new dependency edge that breaks this is a _hard violation_.

**Use the assigned pattern.** At a seam, use the pattern ADR 0002 assigns: Strategy traits for platforms and Runtimes, typestate plus Commands for the Dictation lifecycle, a Fold of steps for Transcript post-processing. Branching on `Runtime` or on Dictation state with `if`/`match` outside the seam is the defect the pattern exists to prevent.

**Deep seam traits.** Each seam's trait is a small interface hiding one decision likely to change (Parnas). A method that leaks OS or Runtime detail, exists for one caller outside the core, or only forwards a call is a finding.

**Honour the contract.** Every implementation of a seam's trait, fakes included, meets the trait's documented errors, panics and timing: no stronger preconditions, no weaker results (Liskov). A fake that never fails where the real one can hides bugs.

**A fake for every seam.** Each seam's trait has a fake used by `talkr-dictation`'s tests, so Dictation behaviour is tested with no OS, no audio device and no Model.

### When to abstract

Three different counts, for three different things:

| What repeats | Act at | Rule |
|---|---|---|
| A fact (sample rate, Model metadata, default Hotkey, a permission check) | 1st occurrence | **One home for each fact.** Define it once, in the crate that owns it. |
| Behaviour that varies (needs Strategy, Command, Visitor, generics) | 2nd real case | **Earn the pattern elsewhere.** Outside ADR 0002's seams, plain functions, enums and closures come first. A new seam is an ADR row first, then code. |
| The same code shape | 3rd copy | Two similar blocks may stay duplicated; extract on the third. |

**Strategic closure only.** Open/Closed applies where ADR 0002 chose to close the code against change, and nowhere else. "This should be extensible" outside that table is not a finding.

**No presumptive features.** No stub OS or Runtime implementations, settings, flags, `Option` fields or `pub` items for features the current issue doesn't ask for (YAGNI). One-implementation seam traits are exempt: they're in ADR 0002 on purpose.

**Inline the wrong abstraction.** A shared function or generic that grows `bool` or `Option` parameters, or branches on which caller it serves, is inlined back into its callers and re-extracted only if a true common shape appears (Metz).

**Hide the structure.** Fields are private and items `pub(crate)` unless another crate needs them. Callers ask an object for what they need rather than walking its internals (`app.audio.stream.device.name()`); builder and iterator chains are fine.

## Ownership

**Deliberate clone.** Every `.clone()` of owned data (`String`, `Vec`, structs, not `Rc`/`Arc`) has a reason the reviewer can name. A clone that exists only to make a borrow error disappear is the _clone to satisfy the borrow checker_ anti-pattern: the two copies drift apart silently. Fix by restructuring the borrow, splitting the struct (see **Split for borrowing**), or moving the value out with `mem::take`.

**Take, don't copy.** When changing an enum in place (e.g. a Dictation state machine advancing from capturing to finished), move owned fields across with `mem::take` / `mem::replace`, or `Option::take`, rather than cloning them into the new variant.

**Borrowed arguments.** Parameters that only read take the borrowed form: `&str`, `&[T]`, `&T`, `&Path`. Take ownership only when the function stores or consumes the value.

**Return what you consumed.** A fallible function that consumes a large argument (an audio buffer, a `Transcript`) returns it inside the error, so the caller can retry without cloning up front. `String::from_utf8` / `FromUtf8Error::into_bytes` is the model.

**Split for borrowing.** When one struct keeps causing whole-struct borrows (an app-state god-object holding audio, models and settings), split it into smaller structs composed into the original, so each part borrows independently. If the pieces aren't honest abstractions, the struct needs a redesign, not a split.

## Types

**Newtype the domain.** A primitive carrying domain meaning gets a tuple-struct wrapper with a validating constructor: sample rates, durations in samples vs. milliseconds, model identifiers, file paths with an invariant. A `type` alias is not a newtype; it gives no safety. Keep the inner field private.

**Name intent, not `bool`.** Arguments that select behaviour are enums or newtypes (`Mode::Hold`), never a bare `true`/`false` the call site can't explain.

**Make illegal states unrepresentable.** State that gates behaviour lives in the type, not in a runtime check every caller must remember: an enum with data per variant, or a generic marker (`Pin<Mode>`-style typestate) when different states expose different methods. If every caller of a method checks `None` "just in case", the type is too loose.

**Derive `Default` for configs.** Settings and config types derive or implement `Default`, and partial configs are filled with `..Default::default()`.

**Builder for many options.** A type with several optional construction parameters, or construction with side effects (opening an audio stream, installing an event tap), gets a builder. Prefer `&mut self` builder methods. A plain `new` with two arguments needs no builder.

**`Deref` is for pointers.** Implement `Deref` only on smart-pointer or collection types that yield a borrowed view of themselves (`Vec<T>` → `[T]`). Using `Deref` to make `Outer` borrow `Inner`'s methods is the _Deref polymorphism_ anti-pattern: write the forwarding methods or extract a trait.

**Name the bound.** When the same long trait bound (especially `Fn(..) -> Result<..>`) repeats across signatures, introduce a named trait with a blanket impl.

## Errors and panics

**Typed errors at crate boundaries.** `talkr-dictation` and the seam crates return `thiserror` enums that are `Send + Sync`, with lowercase messages and variants the caller can match on (e.g. "permission denied" vs "device disconnected", because onboarding must react differently). `anyhow` with `.context()` is used only inside `talkr-app`. Tauri commands return a small `Serialize` error enum.

**Panics are for bugs.** `panic!` and `assert!` signal a violated, documented contract. Device, permission, file and Model failures are expected at runtime and return `Result`. A panic loses the user's Dictation mid-sentence.

**`expect` says why.** `expect` is for when you know more than the compiler, and its message states the invariant with "should" (`"default config should parse"`), not the failure. A poisoned `Mutex` may be `expect`ed; recovering with `into_inner` needs a stated reason.

## Concurrency

talkr runs an OS-owned real-time audio thread, a long-lived Hotkey event tap, CPU-heavy transcription, and Tauri's main thread at once.

**Real-time callback stays real-time.** The audio callback doesn't allocate, free, lock, log, print, do I/O, call Objective-C or Core Foundation, or panic. It copies samples into a pre-allocated lock-free single-producer ring buffer, counts overruns with an atomic, and returns. Every other step runs on a consumer thread.

**Right thread for the work.** Long-lived loops (event tap, audio consumer) get a dedicated `std::thread`. Transcription runs on `spawn_blocking` or a worker thread fed by a channel. Nothing blocking runs inside an `async fn`.

**Commands over channels.** The Hotkey thread, the Overlay and the audio consumer talk to the Dictation core by sending Commands and frames over channels, not by sharing a `Mutex`-guarded state. Remaining shared state (settings, Active Model) may use `std::sync::Mutex`.

**Tauri commands don't block the main thread.** A `#[tauri::command]` that does I/O, waits, or runs inference is `async` or `#[tauri::command(async)]`, because sync commands run on the UI thread. Stream live data to the Overlay (level meter, partial Transcript) over a Tauri `Channel`, not events.

## Resources

**RAII guards.** A resource that must be released (event taps, run-loop sources, audio streams, temp files, Accessibility observers) is owned by a guard type whose `Drop` releases it. Access to the resource goes through the guard, so the borrow checker forbids use after release. Release paths written by hand on each early return are the defect.

**Quiet destructors.** `Drop` impls never panic; a panic during unwinding aborts. Log and swallow instead.

**Teardown doesn't block in `Drop`.** A guard whose release can block (joining a thread, stopping a run loop) exposes `stop()` or `close() -> Result` for callers to use; `Drop` is only the non-blocking fallback.

## Unsafe and FFI

talkr calls macOS C APIs (`CGEventTap`, CoreAudio, Accessibility). Lints already require a `// SAFETY:` comment per block, one unsafe operation per block, and `# Safety` docs on `unsafe fn`; these rules cover the rest.

**Unsafe in small modules.** Put every `unsafe` block in the smallest module that can uphold its invariants, and give that module a safe public interface. Conversion and logic stay outside the `unsafe` block. A diff that spreads `unsafe` into feature code is a finding even when each block is correct.

**Borrow foreign strings.** Read C strings with `CStr::from_ptr(..).to_str()` (borrowed, zero-copy), not by copying bytes by hand. Pass strings out with a `CString` bound to a named variable that outlives the call. `CString::new(s)?.as_ptr()` inline is a dangling pointer.

**Callbacks own nothing they don't control.** A pointer handed to a C callback (the event tap's `user_info`) points at data whose lifetime a guard owns. Writing down who frees it, and when, is part of the rule.

## Privacy

**No speech in logs.** Transcript text, audio and Dictionary entries never reach logs, `Debug` output, panic messages or error messages. Types that hold speech implement `Debug` by hand and redact the content (e.g. `Transcript { len: 42 }`).

**Justify every crate.** Speech never leaves the machine, so each new dependency is part of the privacy boundary. A new crate is small, single-purpose, maintained, and does no networking. Downloading a `Model` is the only network path. Prefer `std` or an existing dependency when the gain is a few lines.

## Anti-patterns

The Rust Design Patterns book's three anti-patterns, for quick reference; the first two are covered by rules above.

- **Clone to satisfy the borrow checker** → **Deliberate clone**.
- **Deref polymorphism** → **`Deref` is for pointers**.
- **`#![deny(warnings)]` in source.** Warnings are denied in CI (`-D warnings`), never in code, so a new compiler release adds warnings instead of breaking the build. Lints that must be hard errors locally are denied by name in ADR 0004.
