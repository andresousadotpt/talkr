# Coding Standards

Rules the reviewer applies to Rust and TypeScript diffs. Each is a judgement call: flag it with the rule name, quote the hunk, and name the fix. Rules marked _hard violation_ block the change. Anything Clippy, `rustfmt`, `tsc` or Biome enforces belongs to them, not here: the lint set is in `docs/adr/0004-lint-baseline.md`.

Sources: [Rust Design Patterns](https://rust-unofficial.github.io/patterns/) and the principles in `docs/research/coding-principles.md` (SOLID, YAGNI, DRY, Demeter, Ousterhout, Rust API Guidelines, real-time audio), filtered to what a privacy-first desktop app that calls into C needs. Use domain names from `GLOSSARY.md` for types and modules (`Recording`, `Channel`, `Transcript`, `Hotkey`), never their _Avoid_ synonyms.

## Architecture

Platform interfaces are planned strategically; the code behind each one stays simple. The platform interfaces and their patterns are listed in `docs/adr/0002-platform-interfaces.md`, the crate layout in `docs/adr/0003-workspace-crates.md`. Read both before reviewing a diff that touches more than one crate.

**Stay behind the platform interface.** OS-specific or Runtime-specific code lives behind its platform interface's trait, inside that crate's `#[cfg(target_os)]` or per-Runtime module. A `cfg(target_os)`, macOS API, or Runtime type appearing in `talkr-core`, or in any crate other than the one that owns it, is a _hard violation_.

**Point inward.** `talkr-core` depends on nothing OS-specific, Runtime-specific, Tokio or Tauri; implementing crates never depend on each other; only `talkr-app` wires concrete types into the core. A new dependency edge that breaks this is a _hard violation_.

**Use the assigned pattern.** At a platform interface, use the pattern ADR 0002 assigns: Strategy traits for platforms and Runtimes, typestate plus Commands for the Dictation lifecycle, a Fold of steps for Transcript post-processing. Branching on `Runtime` or on Dictation state with `if`/`match` outside the platform interface is the defect the pattern exists to prevent.

**Deep platform interfaces.** Each platform interface is a small trait hiding one decision likely to change (Parnas). A method that leaks OS or Runtime detail, exists for one caller outside the core, or only forwards a call is a finding.

**Honour the contract.** Every implementation of a platform interface, fakes included, meets the trait's documented errors, panics and timing: no stronger preconditions, no weaker results (Liskov). A fake that never fails where the real one can hides bugs.

**A fake for every platform interface.** Each platform interface has a fake used by `talkr-core`'s tests, so Dictation behaviour is tested with no OS, no audio device and no Model.

### When to abstract

Three different counts, for three different things:

| What repeats | Act at | Rule |
|---|---|---|
| A fact (sample rate, Model metadata, default Hotkey, a permission check) | 1st occurrence | **One home for each fact.** Define it once, in the crate that owns it. |
| Behaviour that varies (needs Strategy, Command, Visitor, generics) | 2nd real case | **Earn the pattern elsewhere.** Outside ADR 0002's platform interfaces, plain functions, enums and closures come first. A new platform interface is an ADR row first, then code. |
| The same code shape | 3rd copy | Two similar blocks may stay duplicated; extract on the third. |

**Strategic closure only.** Open/Closed applies where ADR 0002 chose to close the code against change, and nowhere else. "This should be extensible" outside that table is not a finding.

**No presumptive features.** No stub OS or Runtime implementations, settings, flags, `Option` fields or `pub` items for features the current issue doesn't ask for (YAGNI). One-implementation platform interfaces are exempt: they're in ADR 0002 on purpose.

**Inline the wrong abstraction.** A shared function or generic that grows `bool` or `Option` parameters, or branches on which caller it serves, is inlined back into its callers and re-extracted only if a true common shape appears (Metz).

**Hide the structure.** Fields are private and items `pub(crate)` unless another crate needs them. Callers ask an object for what they need rather than walking its internals (`app.audio.stream.device.name()`); builder and iterator chains are fine.

## Comments

**Comments explain why, not what.** Code reads on its own through names and small functions. A comment that restates what the code does is a finding; the fix is a better name or a smaller function, not a better comment. Comments are for what code can't say: why it's done this way, a workaround and its link, a non-obvious constraint. Doc comments on public items state a contract (errors, panics, timing), never repeat the name. Required by lint and exempt: `// SAFETY:` on `unsafe` blocks and the `reason` on every suppression. Applies to Rust and TypeScript alike.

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

**Typed errors at crate boundaries.** `talkr-core` and the crates implementing platform interfaces return `thiserror` enums that are `Send + Sync`, with lowercase messages and variants the caller can match on (e.g. "permission denied" vs "device disconnected", because onboarding must react differently). `anyhow` with `.context()` is used only inside `talkr-app`. Tauri commands return a small `Serialize` error enum.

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

talkr calls macOS C APIs (`CGEventTap`, CoreAudio, Accessibility). `unsafe` is denied workspace-wide, and a crate opts in only by ADR (ADR 0004, "Unsafe"). Lints already require a `// SAFETY:` comment per block, one unsafe operation per block, and `# Safety` docs on `unsafe fn`; these rules cover the rest.

**Safe wrapper first.** Before writing `unsafe`, look for a maintained crate that wraps the call safely (`objc2-*`, `security-framework`, `tauri-nspanel`), within **Justify every crate**. Our own `unsafe` is the last resort.

**`unsafe` is a human decision.** A diff adding an `unsafe` block is a _hard violation_ unless its PR has a "Why unsafe" note: what it does, the safe alternative and why it wasn't used, the advantage, and the risk if the `// SAFETY:` promise is wrong. The owner approves it; an agent never merges it alone.

**Unsafe in small modules.** Put every `unsafe` block in the smallest module that can uphold its invariants, and give that module a safe public interface. Conversion and logic stay outside the `unsafe` block. A diff that spreads `unsafe` into feature code is a finding even when each block is correct.

**Borrow foreign strings.** Read C strings with `CStr::from_ptr(..).to_str()` (borrowed, zero-copy), not by copying bytes by hand. Pass strings out with a `CString` bound to a named variable that outlives the call. `CString::new(s)?.as_ptr()` inline is a dangling pointer.

**Callbacks own nothing they don't control.** A pointer handed to a C callback (the event tap's `user_info`) points at data whose lifetime a guard owns. Writing down who frees it, and when, is part of the rule.

## Privacy

**No speech in logs.** Transcript text, audio and Dictionary entries never reach logs, `Debug` output, panic messages or error messages. Types that hold speech implement `Debug` by hand and redact the content (e.g. `Transcript { len: 42 }`).

**Justify every crate.** Speech never leaves the machine, so each new dependency is part of the privacy boundary. A new crate is small, single-purpose, maintained, and does no networking. Downloading a `Model` is the only network path. Prefer `std` or an existing dependency when the gain is a few lines.

## TypeScript

Rules for all TypeScript in the repo (the UI, the Overlay, scripts). Sources: `docs/research/typescript-principles.md`.

**Rust owns the state.** Business logic and state that matters beyond the screen (Dictation state, settings, History, the Active Model) live in Rust. The UI displays them and sends Commands; it never keeps its own copy that can drift.

**No network from TypeScript.** The UI makes no network calls, not even to start a Model download; Rust does that. The CSP blocks it anyway; a `fetch` or remote URL in a diff is a finding before it ever reaches the CSP.

**Generated types are the contract.** Command, event and error types come only from the Bindings file `tauri-specta` generates. Never hand-write, widen or cast them, and never edit the generated file.

**Validate where data enters.** Data from outside the program (clipboard, browser storage, `JSON.parse`, a caught error) arrives typed `unknown` and is parsed and validated once, where it enters; from then on it has a real type. Labelling it with the type you hope it has (`JSON.parse(x) as Settings`) is the defect. Add a validation library only when a real case needs one.

**Avoid `as`.** Use an annotation, `satisfies` or a type guard instead. When `as` or `!` is truly unavoidable, it carries a comment saying why, and lives inside one small, well-typed function, never at call sites. Biome can't ban `as`, so this is the reviewer's.

**Unions model state.** State with several phases (the Overlay's Listening → Transcribing → done/message) is a discriminated union on `kind`, matched exhaustively with an `assertNever` default. No boolean flags whose valid combinations live in someone's head.

**Expected failures are data.** The UI branches on the generated error type. `throw` is for bugs, always an `Error` (with `cause` when wrapping). Prefer `try`/`await` over `.catch(cb)`, because only `catch` gives `unknown`.

**No fire-and-forget async.** Async work started from an event handler goes through a named function that handles its own failure, called as `void start()`. No inline `async` arrows in JSX props: Biome misses them.

**Derive, don't sync.** A value computable from props or state is computed during render, not copied into state by an Effect. Effects exist only to synchronise with something outside React (Tauri events, the Overlay window) and clean up after themselves.

**Immutable by default.** Props, IPC types and shared state are `readonly`; updates copy (`{ ...s }`, `toSorted`). Mutation stays in locals that never escape.

**Absence is `undefined`.** Use `undefined` for "not there" and `null` only where an API dictates it. Don't mix the two.

**Domain names in TypeScript too.** Types, components and files use `GLOSSARY.md` terms, never their _Avoid_ synonyms.

## Anti-patterns

The Rust Design Patterns book's three anti-patterns, for quick reference; the first two are covered by rules above.

- **Clone to satisfy the borrow checker** → **Deliberate clone**.
- **Deref polymorphism** → **`Deref` is for pointers**.
- **`#![deny(warnings)]` in source.** Warnings are denied in CI (`-D warnings`), never in code, so a new compiler release adds warnings instead of breaking the build. Lints that must be hard errors locally are denied by name in ADR 0004.
