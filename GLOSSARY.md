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
One audio source talkr captures: the microphone or the system's audio output. A **Dictation** always uses the microphone **Channel**; a **Recording** may use both.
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

**Model store**:
The folder on the user's machine holding every **Model** they have downloaded or imported, from which the **Active Model** is chosen.
_Avoid_: Model cache, library, models folder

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
The user's own list of **Words** and **Replacements**, which shapes what a **Dictation** produces. It starts empty: only the user adds entries.
_Avoid_: Vocabulary, glossary

**Word**:
A **Dictionary** entry that is only a spelling (a name, a term) the **Model** is nudged towards writing when it hears something like it.
_Avoid_: Term, hotword, custom word

**Replacement**:
A **Dictionary** entry that rewrites what was heard into what the user wants written, after the **Model** has transcribed it. Writing nothing removes what was heard.
_Avoid_: Rule, substitution, alias

**History**:
The locally kept record of past **Dictations**: their text and, unless turned off, their audio. It never leaves the machine.
_Avoid_: Log, archive

### Code

**Seam**:
"A place where you can alter behavior in your program without editing in that place." Michael Feathers, _Working Effectively with Legacy Code_ (2004); see also Martin Fowler, [Legacy Seam](https://martinfowler.com/bliki/LegacySeam.html).
In talkr: a trait at a planned place where talkr swaps one implementation for another, one per OS or per **Runtime** (e.g. **Transcriber**, **Text inserter**). There is a Seam only where another OS or **Runtime** does the same thing with different code; something only macOS has gets none. The full list is in `docs/adr/0002-seams.md`, and the crate each one lives in is in `docs/adr/0003-workspace-crates.md`.
Put simply: the core calls a trait (an interface, in other languages) and doesn't know which implementation it gets. Startup code picks one (macOS, Windows, a test fake), so behavior changes without editing the core. A `match` on a value inside the core is not a seam. Examples of both are in `docs/examples/seam.rs`.
_Avoid_: Variation point, extension point, port, plugin

**Dictation core**:
The part of talkr that runs a **Dictation** from start to paste. It only calls **Seams**, so it never knows the OS, the UI or the **Runtime**, and runs in tests against fakes.
_Avoid_: Engine, backend, brain

**Transcriber**:
The **Seam** the **Dictation core** calls to turn a **Dictation**'s audio into text. It hides which **Runtime** and **Model** do the work.
_Avoid_: Engine, speech service

**Worker**:
A background program talkr starts to load the **Active Model** and run its **Runtime**, apart from the app, so a crash in it never takes talkr down and stopping it frees the **Model**'s memory.
_Avoid_: Daemon, server, sidecar

**Worker transcriber**:
The **Transcriber** talkr ships: it sends a **Dictation**'s audio to the **Worker** and waits for the text.
_Avoid_: Remote transcriber, client

**Hotkey listener**:
The **Seam** that watches the keyboard and reports when the **Hotkey** goes down and up.
_Avoid_: Shortcut handler, key hook

**Text inserter**:
The **Seam** that puts a **Dictation**'s text at the cursor of the app the user is typing in, and names that app.
_Avoid_: Paster, typer, output

**Channel source**:
The **Seam** that captures one **Channel**'s audio.
_Avoid_: Audio input, recorder

**Media controller**:
The **Seam** that pauses whatever is playing when a **Dictation** starts and resumes it afterwards.
_Avoid_: Player control, now-playing

**Key store**:
The **Seam** that keeps the secret key **History** is encrypted with, in the OS's own secret storage.
_Avoid_: Vault, secrets manager

**Permissions**:
The **Seam** that reports whether talkr may use the microphone and opens the OS settings to grant it.
_Avoid_: Privacy check, consent

**Crate**:
Rust's unit of compiled code, roughly a Go package; a crate can only use another crate it lists as a dependency, so a crate boundary is one the compiler enforces. See [The Rust Book: Packages and Crates](https://doc.rust-lang.org/book/ch07-01-packages-and-crates.html). talkr's crates are listed in `docs/adr/0003-workspace-crates.md`.
_Avoid_: Package, module, library

**Workspace**:
The set of **Crates** in the talkr repo, built together with one lock file, roughly a Go module holding several packages. See [The Cargo Book: Workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html).
_Avoid_: Monorepo, project

### Tooling

**Clippy**:
Rust's official linter; talkr's lint set is in `docs/adr/0004-lint-baseline.md`. See [Clippy](https://doc.rust-lang.org/clippy/).
_Avoid_: Linter (alone)

**cargo-deny**:
A tool that checks every **Crate** talkr depends on against rules: which may use HTTP, allowed licences, known security holes, allowed sources. See [cargo-deny](https://embarkstudios.github.io/cargo-deny/).
_Avoid_: Dependency checker

**Biome**:
The one tool that lints and formats talkr's TypeScript. See [Biome](https://biomejs.dev/).
_Avoid_: ESLint, Prettier

**Nursery rule**:
A **Biome** rule still marked experimental, which may change in any release; why talkr pins **Biome** exactly. See [Biome rule groups](https://biomejs.dev/linter/#rule-groups).
_Avoid_: Beta rule

**pnpm**:
The package manager that installs talkr's JavaScript dependencies, chosen for its supply-chain defences. See [pnpm](https://pnpm.io/).
_Avoid_: npm, yarn (as names for talkr's tool)

**prek**:
The program that runs talkr's pre-commit hook from `.pre-commit-config.yaml`, using only local hooks. See [prek](https://github.com/j178/prek).
_Avoid_: pre-commit framework, husky

**tauri-specta**:
The library that generates the **Bindings** from talkr's Rust code. See [tauri-specta](https://github.com/specta-rs/tauri-specta).
_Avoid_: Type generator, codegen

**Bindings**:
The generated TypeScript file holding the types of every call between the UI and Rust (commands, events, errors). Never edited by hand.
_Avoid_: API types, IPC types

**zizmor**:
A tool that scans GitHub Actions workflow files for security mistakes. See [zizmor](https://docs.zizmor.sh/).
_Avoid_: Workflow linter

**actionlint**:
A tool that catches syntax and type errors in GitHub Actions workflow files. See [actionlint](https://github.com/rhysd/actionlint).
_Avoid_: Workflow validator

**betterleaks**:
A tool that scans changes for secrets (keys, tokens) before they are committed. See [betterleaks](https://github.com/betterleaks/betterleaks).
_Avoid_: gitleaks, secret scanner (alone)

**Dependabot**:
GitHub's built-in service that opens pull requests to update talkr's dependencies. See [Dependabot](https://docs.github.com/en/code-security/dependabot).
_Avoid_: Renovate, update bot

**OpenSSF Scorecard**:
A tool that grades a repository's security practices; talkr runs it weekly for information only. See [Scorecard](https://github.com/ossf/scorecard).
_Avoid_: Security score

**Unsafe**:
A Rust block where the programmer, not the compiler, promises memory safety, needed to call C code directly. Denied in talkr unless a **Crate** opts in by ADR. See [The Rust Book: Unsafe Rust](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html).
_Avoid_: FFI code, native code
