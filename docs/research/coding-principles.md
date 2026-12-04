# Coding principles and Rust standards for talkr

Research for `CODING_STANDARDS.md`: which general software-engineering principles and Rust-specific standards to adopt beyond the Rust Design Patterns material already there. Researched 2026-12-04.

**Scope and stance.** "Platform interface" is used as `GLOSSARY.md` defines it (a trait where talkr swaps one implementation for another, per OS or per Runtime). talkr's decided stance is *strategic platform interfaces, simple insides*: a trait at each planned place listed in `docs/adr/0002-platform-interfaces.md`, and plain code everywhere else. `CODING_STANDARDS.md` is read only by a code-review agent, so it should hold judgement calls; anything a tool can check belongs in `[workspace.lints]` or CI.

**Method.** Each principle was traced to its original author's text or the official docs. PDFs that WebFetch couldn't read (Martin 1996/2000, Parnas 1972, Lieberherr/Holland/Riel 1988) were downloaded and text-extracted with `pdftotext`, then quoted from the extracted text. Clippy lint names, groups and default levels were read from the rendered lint list at <https://rust-lang.github.io/rust-clippy/master/index.html> (859 lints), and the proposed TOML block was run through `cargo clippy` 0.1.99 / rustc 1.99.0 on a throwaway edition-2024 workspace: no unknown-lint warnings, and the lints fired as expected.

**Unverified items** are marked **[unverified]** inline. They are: the primary source for KISS (Lockheed's page returned 403), the primary source for the rule of three (Fowler's *Refactoring* is not online), Liskov's own 1987 wording (cited only through Martin), and three Rust inferences noted where they appear.

Each section gives: (1) the principle as its source states it, (2) how it applies to Rust and talkr, (3) the classification: **Judgement** (CODING_STANDARDS.md), **Mechanical** (lint/CI) or **Don't adopt**, and (4) any conflict or overlap with the current standards or ADR 0002.

---

## 1. KISS

1. **Source.** The acronym is attributed to Kelly Johnson of Lockheed's Skunk Works. Lockheed's history page calls it his "favorite maxim? KISS—Keep It Simple, Stupid." (<https://lockheedmartin.com/en-us/news/features/history/johnson.html>). **[unverified]**: the page returned HTTP 403, so this wording comes from a search-engine snippet only. Neither the search results nor anything else reached pinned down a documented first use.
2. **Rust/talkr.** KISS has no testable content of its own. talkr already puts it into practice through the ADR 0002 stance ("keep the code behind it simple") and **Earn the pattern elsewhere** ("Plain functions, enums and closures come first"). The ADR's considered options record "KISS everywhere" as the rejected alternative *for the platform interfaces only*.
3. **Classification.** **Don't adopt** as a standalone rule. A reviewer can't apply "keep it simple" consistently; the concrete rules below (YAGNI, deep modules, rule of three) are the testable forms of it.
4. **Conflict/overlap.** Already covered by **Earn the pattern elsewhere** and ADR 0002. No conflict.

## 2. SOLID

Sources: Martin's 2000 paper *Design Principles and Design Patterns* (copy hosted by a university course: <https://eli.sdsu.edu/courses/fall19/cs635/Principles_and_Patterns.pdf>), his 1996 *C++ Report* column on OCP (copy hosted at UT Austin: <https://www.cs.utexas.edu/~downing/papers/OCP-1996.pdf>), and his blog posts. The PDFs are course mirrors of Martin's papers; objectmentor.com is gone and web.archive.org was unreachable from this environment.

### 2.1 Single Responsibility (SRP)

1. **Source.** "each software module should have one and only one reason to change", and "*This principle is about people.*" "It is *people* who request changes." (<https://blog.cleancoder.com/uncle-bob/2014/05/08/SingleReponsibilityPrinciple.html>). In 2020 Martin restated it as "Gather together the things that change for the same reasons. Separate things that change for different reasons." (<https://blog.cleancoder.com/uncle-bob/2020/10/18/Solid-Relevance.html>). At package level the same idea is the Common Closure Principle: "Classes that change together, belong together." (Martin 2000, <https://eli.sdsu.edu/courses/fall19/cs635/Principles_and_Patterns.pdf>).
2. **Rust/talkr.** In Rust the "module" can be a function, a `mod`, or a crate. talkr already applies SRP at crate level: ADR 0003 gives each platform interface its own crate and says "A crate that grows a second responsibility gets split." *Below* crate level, SRP is easy to over-apply. Ousterhout argues that "As methods get smaller and smaller there is less and less benefit to further subdivision" and that Clean Code "encourages programmers to create teeny-tiny methods that suffer from both shallow interfaces and entanglement" (<https://github.com/johnousterhout/aposd-vs-clean-code/blob/main/README.md>). Read SRP as "one *reason to change* (one actor: macOS, a Runtime, the Dictation lifecycle)", not "one thing per function".
3. **Classification.** **Judgement**, but mostly covered already. The useful reviewer check is: does this diff mix changes driven by two different reasons (e.g. a Runtime detail and a Dictation lifecycle rule in one function)? That check is the same as **Stay behind the platform interface**. **Don't adopt** a separate SRP rule; it would invite splitting functions into shallow pieces.
4. **Conflict/overlap.** Overlaps ADR 0003's "crate that grows a second responsibility gets split" and **Split for borrowing**. Possible conflict with deep modules (§7) if SRP is read as "small functions"; the actor reading avoids that conflict.

### 2.2 Open/Closed (OCP)

1. **Source.** "A module should be open for extension but closed for modification." (Martin 2000). In the 1996 column Martin, paraphrasing Meyer, writes: "It should be clear that no significant program can be 100% closed." "Since closure cannot be complete, it must be strategic. That is, the designer must choose the kinds of changes against which to close his design." "He then makes sure that the open-closed principle is invoked for the most probable changes." (<https://www.cs.utexas.edu/~downing/papers/OCP-1996.pdf>).
2. **Rust/talkr.** Rust has two extension mechanisms that are closed in opposite directions. A **trait** is open to new types (a new Runtime is a new `impl Transcriber`, with no edit to `talkr-dictation`) but adding a method touches every impl. An **enum** is open to new operations (a new `match` anywhere) but adding a variant touches every `match`. Picking trait or enum *is* the OCP decision. ADR 0002 makes it explicitly: traits where the set of implementations grows (OS, Runtime), a closed typestate for the Dictation lifecycle, and a Fold list for post-processing steps.
3. **Classification.** **Judgement**, already covered. **Use the assigned pattern** and **Earn the pattern elsewhere** are Martin's "strategic closure" written down for talkr. **Don't adopt** a separate OCP rule.
4. **Conflict/overlap.** On the surface, OCP ("design modules that never change") conflicts with **Earn the pattern elsewhere** (no abstraction without a second case). Martin's own text removes the conflict: closure "must be strategic" and applied "for the most probable changes". ADR 0002's table is the list of most-probable changes. Worth one sentence in the standards so a reviewer doesn't cite OCP to demand abstraction outside the table.

### 2.3 Liskov Substitution (LSP)

1. **Source.** "Subclasses should be substitutable for their base classes", "a user of a base class should continue to function properly if a derivative of that base class is passed to it." In contract terms, a derived method's "preconditions are no stronger than the base class method" and its "postconditions are no weaker", or "derived methods should expect no more and provide no less." (Martin 2000, <https://eli.sdsu.edu/courses/fall19/cs635/Principles_and_Patterns.pdf>). 2020 restatement: "A program that uses an interface must not be confused by an implementation of that interface." (<https://blog.cleancoder.com/uncle-bob/2020/10/18/Solid-Relevance.html>). Liskov's own 1987 paper was not fetched **[unverified at source; cited via Martin]**.
2. **Rust/talkr.** Rust has no subclassing, but every trait implementation is a substitute for the trait. LSP maps directly onto the platform interfaces. `talkr-dictation` must behave the same with the macOS `ChannelSource`, a future Windows one, and the test **fake**. Rust-specific ways to break it:
   - An impl panics, blocks, or returns `Ok` with empty data where the trait implies an `Err` (a stronger precondition or weaker postcondition).
   - An impl silently changes units (sample rate, sample format, channel count) that the trait's contract fixes.
   - A fake that's *more forgiving* than real impls (e.g. never errors, returns instantly), so tests pass against behaviour no real impl has.
   - An impl that isn't `Send` when the core moves it to another thread. Rust catches this at compile time if the trait declares the bound.
   Martin notes "Those of us who are not using Eiffel, have to make do with simple assertions and comments". In Rust that means documenting the contract on the trait method (the API Guidelines' C-FAILURE `# Errors`/`# Panics` sections, <https://rust-lang.github.io/api-guidelines/documentation.html>) and encoding what you can in types.
3. **Classification.** **Judgement**, adopt as a new rule (**Honour the contract**, see Recommendations). Not mechanical.
4. **Conflict/overlap.** Strengthens **A fake for every platform interface**: a fake must honour the same contract, including error and timing behaviour the core relies on. No conflict.

### 2.4 Interface Segregation (ISP)

1. **Source.** "Many client specific interfaces are better than one general purpose interface." Martin also warns: "As with all principles, care must be taken not to overdo it. The specter of a class with hundreds of different interfaces, some segregated by client and other segregated by version, would be frightening indeed." (Martin 2000). 2020: "Keep interfaces small so that users don't end up depending on things they don't need." He notes the issue "is especially acute in statically typed languages" (<https://blog.cleancoder.com/uncle-bob/2020/10/18/Solid-Relevance.html>).
2. **Rust/talkr.** Traits are Rust's interfaces, and a type can implement several. ISP applies to the platform interfaces in `talkr-dictation`: each should carry only what the Dictation core calls. Device enumeration, permission prompts and settings UI needs belong to `talkr-app`'s own use of the implementing crate, not to `ChannelSource`. Otherwise every fake has to implement methods the core never calls. ISP and Ousterhout's deep modules (§7) pull the same way here: small interface, lots behind it.
3. **Classification.** **Judgement**, folded into **Deep platform interfaces** (Recommendations). Don't adopt a standalone ISP rule; Martin's own warning against overdoing it argues against splitting traits per method.
4. **Conflict/overlap.** No conflict. ADR 0002 already describes each trait by one in/out sentence ("audio in, **Transcript** out"); the rule keeps them that way.

### 2.5 Dependency Inversion (DIP)

1. **Source.** "Depend upon Abstractions. Do not depend upon concretions." "If the OCP states the goal of OO architecture, the DIP states the primary mechanism." Under *Mitigating Forces* Martin adds: "The DIP makes the assumption that anything concrete is volatile." "if you have tried and true modules that are concrete, but not volatile, depending upon them is not so bad." (Martin 2000). 2020: "Depend in the direction of abstraction. High level modules should not depend upon low level details." (<https://blog.cleancoder.com/uncle-bob/2020/10/18/Solid-Relevance.html>). The package-level companions are the Acyclic Dependencies Principle ("The dependencies betwen packages must not form cycles") and the Stable Dependencies Principle ("Depend in the direction of stability") (Martin 2000).
2. **Rust/talkr.** This is exactly ADR 0002/0003. The traits live in `talkr-dictation` (high level), implementing crates depend on it, and only `talkr-app` wires concrete types ("dependency inversion" is named in ADR 0002). Cargo forbids dependency cycles between crates, so the Acyclic Dependencies Principle is enforced by the compiler. Martin's "mitigating forces" are also the justification for **not** abstracting over `std`, `serde` or other stable concrete dependencies.
3. **Classification.** **Mechanical** for the crate graph: Cargo enforces acyclicity, and the "no OS/Runtime crate in `talkr-dictation`" edge could be enforced with a CI check on `cargo metadata` (e.g. a script asserting `talkr-dictation`'s dependency list). **Judgement** is already **Point inward**. Don't adopt a separate DIP rule.
4. **Conflict/overlap.** Fully overlaps **Point inward**. No conflict.

## 3. YAGNI

1. **Source.** Ron Jeffries: "Always implement things when you actually need them, never when you just foresee that you need them." (<https://ronjeffries.com/xprog/articles/practices/pracnotneed/>). Fowler traces the phrase to "an early conversation between Kent Beck and Chet Hendrickson on the C3 project". He defines a "presumptive feature" as "any code that supports a feature that isn't yet being made available for use" and lists four costs: build, delay, carry and repair. Crucially: "Yagni only applies to capabilities built into the software to support a presumptive feature", "it does not apply to effort to make the software easier to modify", and "expending effort on refactoring isn't a violation of yagni because refactoring makes the code more malleable." (<https://martinfowler.com/bliki/Yagni.html>).
2. **Rust/talkr.** Fowler's carve-out is what reconciles YAGNI with ADR 0002. A trait with one implementation is effort "to make the software easier to modify", not a presumptive feature. A *second* implementation (a Windows `HotkeyListener` stub, a second Runtime nobody can select yet) *is* a presumptive feature. So are unused settings, feature flags, `Option` fields "for later", `pub` items no other crate uses, and generic parameters with one instantiation outside the platform interfaces.
3. **Classification.** **Judgement**: adopt **No presumptive features**. Partly **mechanical**: rustc's `dead_code` (warn by default) catches unused private items, and `unreachable_pub` (rustc, allow-by-default; confirmed with `rustc -W help`) catches `pub` that should be `pub(crate)`.
4. **Conflict/overlap.** ADR 0002's "Each platform interface has one implementation today. That is deliberate, not speculative generality" is consistent with Fowler's definition. The new rule should say explicitly that one-implementation platform interfaces are exempt, and stub implementations for planned OSes are not.

## 4. DRY, the rule of three, and the wrong abstraction

1. **Source.**
   - Hunt & Thomas, Tip 15: "Every piece of knowledge must have a single, unambiguous, authoritative representation within a system." (<https://pragprog.com/tips/>). Dave Thomas: "Most people take DRY to mean you shouldn't duplicate code." "A system's knowledge is far broader than just its code", which covers schemas, build and documentation (<https://www.artima.com/articles/orthogonality-and-the-dry-principle>).
   - **Rule of three**: attributed to Don Roberts and published in Fowler's *Refactoring* (1999). The first time you just do it, the second time you wince at the duplication but do it anyway, the third time you refactor. **[unverified]**: the book isn't online, so this is from secondary sources only (e.g. <https://en.wikipedia.org/wiki/Rule_of_three_(computer_programming)>).
   - Sandi Metz: "duplication is far cheaper than the wrong abstraction" and "prefer duplication over the wrong abstraction". The fix: "Re-introduce duplication by inlining the abstracted code back into every caller", then "Delete the bits that aren't needed for this particular caller." "When the abstraction is wrong, the fastest way forward is back." (<https://sandimetz.com/blog/2016/1/20/the-wrong-abstraction>).
2. **Rust/talkr.** Separate the two kinds of duplication:
   - **Knowledge** (Hunt & Thomas's DRY): must have one home now, not on the third copy. Examples: the sample rate the Runtime expects, the Catalog's Model metadata, the default Hotkey, the Dictation state names shown in the Overlay, the Accessibility-permission check. In Rust that home is a `const`, a newtype with its invariant (**Newtype the domain**), or a single function. A sample rate written as a literal `16_000` in two crates is a DRY violation, even if the code around it differs.
   - **Code shape** (two loops that look alike): the rule of three applies. Rust adds a particular trap: an early generic function or trait with a growing list of bounds, `bool` flags or `Option` parameters to serve callers that differ. That is Metz's wrong abstraction, and the fix is to inline it back.
   - Macros (`macro_rules!`) used only to deduplicate two or three call sites are the most opaque form of the wrong abstraction.
3. **Classification.** **Judgement**: adopt **One home for each fact** and **Inline the wrong abstraction**. Clippy's `fn_params_excessive_bools` (pedantic) is a weak mechanical signal for flag-accumulating functions.
4. **Conflict/overlap.**
   - **Counting conflict.** **Earn the pattern elsewhere** asks for "a second concrete case today" before introducing Strategy/Command/generic indirection. The rule of three asks for a *third* occurrence before extracting shared code. These cover different things (introducing indirection that varies behaviour vs. merging duplicate code), but a reviewer could read them as contradictory. The standards should say which count applies to what. Suggested: 2 for a pattern that *varies behaviour*, 3 for extracting *duplicated code*, 1 (immediately) for duplicated *knowledge*.
   - ADR 0002's "a wrong abstraction is harder to remove than a missing one is to add" is Metz's point; cite her.

## 5. Law of Demeter

1. **Source.** Lieberherr, Holland & Riel, *Object-Oriented Programming: An Objective Sense of Style*, OOPSLA '88 (<https://www2.ccs.neu.edu/research/demeter/papers/law-of-demeter/oopsla88-law-of-demeter.pdf>). The object form: a method M of class C sends messages only to M's argument objects (including self) and the instance-variable objects of C; "Objects created by M, or by functions or methods which M calls, and objects in global variables are considered as arguments of M." The extracted PDF text is column-garbled, so this sentence was reassembled from fragments. The paper's own motivation: "Any method written to obey this Law will only know about the immediate structure of the class to which it is attached." "The Law of Demeter enforces one kind of information hiding: structure hiding." "The Law prohibits the nesting of generic accessor function calls, which return objects that are not instance variable objects. It allows the nesting of constructor function calls." "Therefore The Law promotes narrow interfaces between methods." Northeastern's summary: "Each unit should have only limited knowledge about other units", "Only talk to your immediate friends" (<https://www2.ccs.neu.edu/research/demeter/demeter-method/LawOfDemeter/general-formulation.html>, <https://www.ccs.neu.edu/home/lieber/LoD.html>). The 1989 IEEE Software version (Lieberherr & Holland, "Assuring Good Style for Object-Oriented Programs") was not reachable.
2. **Rust/talkr.** Rust adds a cost to violations that OO languages don't have: `app.audio.device.stream.config()` borrows through four fields and ties the caller to every intermediate type's layout. That is often the source of the whole-struct borrow problems **Split for borrowing** addresses. The paper's own exemption for constructor nesting covers builder chains and iterator adaptors (`iter().map().filter()`), which return new values, not existing internals. Across crates, Rust enforces structure hiding when fields are private (API Guidelines C-STRUCT-PRIVATE, "Structs have private fields", <https://rust-lang.github.io/api-guidelines/checklist.html>).
3. **Classification.** **Judgement**, but not as its own rule. LoD is the "structure hiding" special case of information hiding (§7), so fold it into **Hide the structure**. A mechanical chain-length lint doesn't exist in Clippy and would misfire on iterator chains.
4. **Conflict/overlap.** Overlaps **Split for borrowing** (same symptom) and **Newtype the domain** ("Keep the inner field private"). No conflict.

## 6. Composition over inheritance

1. **Source.** The phrase comes from the Gang of Four's *Design Patterns* (1994), which was not fetched **[unverified at source]**. The Rust Book states Rust's position: "If a language must have inheritance to be object oriented, then Rust is not such a language. There is no way to define a struct that inherits the parent struct's fields and method implementations without using a macro." For code reuse, Rust offers "default trait method implementations"; for polymorphism, "generics" with "trait bounds" and "trait objects". "Inheritance is often at risk of sharing more code than necessary." (<https://doc.rust-lang.org/book/ch18-01-what-is-oo.html>).
2. **Rust/talkr.** The language enforces composition. The remaining ways to fake inheritance are (a) `Deref` to a "parent" struct, which is already banned by **`Deref` is for pointers**, and (b) traits with many default methods acting as a base class, with implementations overriding a few. (b) hides behaviour in the trait and makes LSP harder to check.
3. **Classification.** **Don't adopt** as a rule. (a) is covered; (b) is rare enough to leave to **Deep platform interfaces** (a platform interface carries required methods, not a default-method framework).
4. **Conflict/overlap.** Fully overlaps **`Deref` is for pointers** and **Split for borrowing**.

## 7. Deep modules and information hiding

1. **Source.**
   - Parnas 1972, *On the Criteria To Be Used in Decomposing Systems into Modules*, CACM 15(12) (course-hosted copy: <https://www.cse.sc.edu/~mgv/csce590f20/ParnasCriteria.pdf>): "it is almost always incorrect to begin the decomposition of a system into modules on the basis of a flowchart. We propose instead that one begins with a list of difficult design decisions or design decisions which are likely to change. Each module is then designed to hide such a decision from the others."
   - Ousterhout, Stanford CS190 notes (<https://web.stanford.edu/~ouster/cgi-bin/cs190-winter18/lecture.php?topic=modularDesign>): "Deep class: small interface, lots of functionality". "It's more important for a class to have a simple interface than a simple implementation". Information hiding is "the single most important idea in software design". "Information leakage: opposite of information hiding", "Implementation details exposed, other classes depend on them". "Temporal decomposition: one of the most common causes of information leakage", "Code structure reflects the order in which operations execute". "Shallow class": "Complex interface and/or not much functionality". "Classitis: small classes taken to the extreme". In the Martin debate: "The best methods are those that provide a lot of functionality but have a very simple interface" (<https://github.com/johnousterhout/aposd-vs-clean-code/blob/main/README.md>). The book itself (*A Philosophy of Software Design*, <https://web.stanford.edu/~ouster/cgi-bin/aposd.php>) was not available to read. These quotes are Ousterhout's own lecture notes and essay.
2. **Rust/talkr.**
   - Parnas's list of "design decisions likely to change" *is* ADR 0002's table (OS, Runtime, audio source, text insertion). Each platform interface should hide its decision completely. No `cfg`, no macOS type, no whisper.cpp parameter, no CoreAudio buffer layout in its signature. That's what makes the trait deep.
   - Ousterhout's warning on temporal decomposition applies directly to the Dictation lifecycle. Splitting code into a "capture module", a "transcribe module" and an "insert module" that each know the audio buffer's layout is a flowchart decomposition in Parnas's sense. ADR 0002 avoids it by hiding the layout behind `ChannelSource`/`Transcriber`.
   - Rust visibility tools: private fields, `pub(crate)` by default, re-exports to shape the crate's surface, `#[non_exhaustive]` where a cross-crate enum may grow.
   - Shallow pass-through: a trait method or wrapper that forwards to one call with the same arguments adds an interface without hiding anything. Ousterhout's "shallow class" is the target, not the existence of a one-impl trait.
3. **Classification.** **Judgement**: adopt **Deep platform interfaces** and **Hide the structure**. **Mechanical** helpers: rustc `unreachable_pub` (allow-by-default) for over-wide visibility; `clippy::partial_pub_fields` (restriction) for structs with mixed `pub`/private fields.
4. **Conflict/overlap.**
   - **Split for borrowing** already says "If the pieces aren't honest abstractions, the struct needs a redesign, not a split", which is Ousterhout's "shallow class" warning. Cross-reference it.
   - Possible tension with naive SRP (§2.1) and with "small functions". Ousterhout explicitly disagrees with Clean Code here. The standards should side with depth, consistent with "simple insides".

## 8. Rust API Guidelines for an application workspace

Source: the checklist at <https://rust-lang.github.io/api-guidelines/checklist.html>. talkr's crates are internal: no crates.io publication and no semver promises, but six crates calling each other. Items that matter:

| Item | Wording (source) | Use for talkr | Classification | Overlap |
|---|---|---|---|---|
| C-CUSTOM-TYPE | "Arguments convey meaning through types, not `bool` or `Option`". "Use a deliberate type (whether enum, struct, or tuple) to convey interpretation and invariants." (<https://rust-lang.github.io/api-guidelines/type-safety.html>) | `start(true, false)` → `start(Mode::Hold, Channels::MicOnly)`. Hold/Toggle mode is a textbook case. | Judgement; `clippy::fn_params_excessive_bools`, `struct_excessive_bools` (pedantic) as mechanical aid | Extends **Newtype the domain** |
| C-NEWTYPE, C-NEWTYPE-HIDE | "Newtypes provide static distinctions"; "Newtypes encapsulate implementation details" | Already adopted | — | **Newtype the domain** |
| C-GOOD-ERR | "Error types should always implement the std::error::Error trait"; "error types should implement the Send and Sync traits"; "Never use () as an error type"; the Display message "should be lowercase without trailing punctuation" (<https://rust-lang.github.io/api-guidelines/interoperability.html>) | Errors cross threads (audio → core → Tauri), so `Send + Sync` matters | Judgement; part of **Typed errors at crate boundaries** | — |
| C-SEND-SYNC | "Types are `Send` and `Sync` where possible"; check this "especially in types that handle raw pointers" | FFI handle types (`CGEventTap`, CoreAudio refs) must get their `Send`/`Sync` deliberately, with a `// SAFETY:` justification for any `unsafe impl Send` | Judgement + `undocumented_unsafe_blocks` (which also covers `unsafe impl`) | **Unsafe in small modules** |
| C-DTOR-FAIL | "Destructors are executed while panicking, and in that context a failing destructor causes the program to abort." Provide "a `close` method" returning `Result`; "If that `close` method is not called, the `Drop` implementation should do the teardown" (<https://rust-lang.github.io/api-guidelines/dependability.html>) | Already adopted | — | **Quiet destructors** |
| C-DTOR-BLOCK | "destructors should not invoke blocking operations"; "consider providing a separate method for preparing for an infallible, nonblocking teardown" | Joining the audio thread or stopping the event tap's run loop inside `Drop` can stall the main/UI thread | Judgement: extend **Quiet destructors** | **RAII guards** |
| C-VALIDATE | "Rust code should *enforce* the validity of input whenever practical"; static > dynamic > `debug_assert!` > `_unchecked` | Matches the Book's `Guess` pattern (§11) | Judgement; already implied by **Make illegal states unrepresentable** | — |
| C-FAILURE | "Error conditions should be documented in an "Errors" section", "Panic conditions… "Panics" section", "Unsafe functions… "Safety" section" (<https://rust-lang.github.io/api-guidelines/documentation.html>) | Required for platform interface methods (their contract, §2.3); optional elsewhere | `# Safety`: mechanical (`clippy::missing_safety_doc`, style, warn by default). `# Errors`/`# Panics`: judgement on platform interfaces only | **Small unsafe blocks** |
| C-STRUCT-PRIVATE | "Structs have private fields" | Cross-crate structs keep fields private | Judgement; `clippy::partial_pub_fields` as aid | **Hide the structure** |
| C-DEBUG | "All public types implement `Debug`" | Useful, **but** a derived `Debug` on `Transcript`, audio buffers or `Dictionary` will print speech into logs | Judgement: adopt with privacy exception (**No speech in logs**) | Privacy boundary in **Justify every crate** |
| C-CTOR, C-BUILDER, C-DEREF, C-SMART-PTR | Constructors are static inherent methods; builders; only smart pointers implement `Deref` | Already adopted | — | **`new` and `Default`**, **Builder for many options**, **`Deref` is for pointers** |
| C-CONV, C-GETTER, C-CASE, C-ITER | `as_`/`to_`/`into_`; getters without `get_` | Naming; low stakes in an app | Mostly mechanical: `clippy::wrong_self_convention` (style, warn by default) covers C-CONV | — |
| C-OBJECT | "Traits are object-safe if they may be useful as a trait object" | `talkr-app` picks implementations at startup; if it stores `Box<dyn Transcriber>` (one per Runtime chosen at runtime from the Catalog), `Transcriber` must be object-safe | Judgement at the platform interfaces | ADR 0002 |

**Not worth adopting** for an unpublished workspace: C-METADATA, C-RELNOTES, C-CRATE-DOC/C-EXAMPLE (rustdoc examples on every item), C-SEALED, C-STABLE, C-SERDE (only where needed), C-PERMISSIVE (license policy belongs to a dependency-audit tool such as `cargo-deny`, outside this research), macro items, C-NUM-FMT, C-COLLECT, C-RW-VALUE.

## 9. Clippy lint groups and `[workspace.lints]`

**Source facts.**
- Groups and defaults: `correctness` deny; `suspicious`, `style`, `complexity`, `perf` warn; `pedantic` ("lints which are rather strict or have occasional false positives"), `restriction`, `nursery` ("new lints that are still under development") and `cargo` allow (<https://doc.rust-lang.org/clippy/>).
- "The `restriction` category should, *emphatically*, not be enabled as a whole. … Lints should be considered on a case-by-case basis before enabling." (<https://doc.rust-lang.org/clippy/>).
- `[workspace.lints]` is inherited with `[lints] workspace = true` (<https://doc.rust-lang.org/cargo/reference/workspaces.html#the-lints-table>). `priority` "is a signed integer that controls which lints or lint groups override other lint groups", where lower numbers are overridden by higher ones (<https://doc.rust-lang.org/cargo/reference/manifest.html#the-lints-section>). A group therefore needs `priority = -1` for per-lint overrides at the default `0` to win. That conclusion follows from the documented rule; the page gives no group example.
- Per-lint options such as `allow-unwrap-in-tests` go in `clippy.toml` (<https://doc.rust-lang.org/clippy/configuration.html>; options listed on each lint's entry in the lint list).
- Edition 2024 already makes `unsafe_op_in_unsafe_fn` warn by default (<https://doc.rust-lang.org/edition-guide/rust-2024/unsafe-op-in-unsafe-fn.html>).

**Pedantic: adopt as a group at `warn`, with three carve-outs.** It's the group that encodes several judgement rules mechanically: `needless_pass_by_value` (**Borrowed arguments**), `fn_params_excessive_bools`/`struct_excessive_bools` (C-CUSTOM-TYPE), `cast_possible_truncation`/`cast_sign_loss`/`cast_precision_loss` (sample-format and duration conversions in audio code), `large_futures`, `unused_self`, `implicit_clone`, `float_cmp`, `manual_let_else`, `match_wildcard_for_single_variants` (catches `_` arms on the Dictation state enum). Carve-outs:
- `missing_errors_doc`, `missing_panics_doc`: these are library-documentation lints for every public fn. In an app workspace they'd force boilerplate on internal APIs. The contract docs that matter (platform interfaces) are a judgement call (§2.3).
- `must_use_candidate`: very noisy on internal getters.

Note: `module_name_repetitions` is listed under **restriction** in the current lint list, not pedantic, so it needs no carve-out.

**Restriction lints, checked one at a time** (group, default level and "what it does" taken from the lint list):

| Lint | Group | What it checks (lint list) | Why for talkr | Level |
|---|---|---|---|---|
| `unwrap_used` | restriction | "`.unwrap()` or `.unwrap_err()` calls on `Result`s and `.unwrap()` call on `Option`s" | §11 policy; `allow-unwrap-in-tests` exists (default false) | deny |
| `expect_used` | restriction | `.expect()` calls | **Not enabled**: the Book endorses `expect` with a reason (§11). Message quality is a judgement call | — |
| `undocumented_unsafe_blocks` | restriction | "unsafe blocks and impls without a `// SAFETY:` comment" | FFI with `CGEventTap`/CoreAudio/Accessibility | deny |
| `multiple_unsafe_ops_per_block` | restriction | "unsafe blocks that contain more than one unsafe operation" | Mechanises **Small unsafe blocks** | warn |
| `unnecessary_safety_comment`, `unnecessary_safety_doc` | restriction | `// SAFETY:` on safe code; `# Safety` on safe fns | Keeps safety comments meaningful | warn |
| `allow_attributes` | restriction | `#[allow]`, "suggests replacing it with the `#[expect]` attribute" | `#[expect]` warns when the suppression goes stale | warn |
| `allow_attributes_without_reason` | restriction | "attributes that allow lints without a reason" | Each suppression explains itself to the reviewer | warn |
| `todo`, `unimplemented` | restriction | usage of `todo!` / `unimplemented!` | Stubs are presumptive features (§3) and panic at runtime | warn |
| `dbg_macro`, `print_stdout`, `print_stderr` | restriction | `dbg!`; printing on stdout/stderr ("catch debugging remnants") | A desktop app has no console audience, and a print of a Transcript is a privacy leak; route through logging | warn |
| `exit` | restriction | "calls to the `exit()` function that are not in the main function" | `exit` skips `Drop`, so RAII guards (event tap, audio stream) never release | warn |
| `mem_forget` | restriction | "`std::mem::forget(t)` where `t` is `Drop`" | Same: defeats **RAII guards** | warn |
| `clone_on_ref_ptr` | restriction | `.clone()` on `Rc`/`Arc`, suggests `Arc::clone(&x)` | Makes cheap pointer clones visually distinct, so **Deliberate clone** reviews only real copies | warn |
| `wildcard_dependencies` | cargo | wildcard versions in `Cargo.toml` | **Justify every crate**: pin what enters the privacy boundary | deny |

**Considered and not recommended:** `panic` (Book-sanctioned contract panics need it; would need many `#[expect]`s), `indexing_slicing` (audio code indexes slices constantly, so it's noisy; reviewer judgement), `arithmetic_side_effects`/`as_conversions` (too broad for DSP code; the pedantic cast lints are the right granularity), `missing_docs_in_private_items`, `exhaustive_enums`/`exhaustive_structs` (library future-proofing), `wildcard_enum_match_arm` (pedantic's `match_wildcard_for_single_variants` covers the main case with less noise), `redundant_clone` (nursery, i.e. still under development; useful but optional), `cognitive_complexity` (the lint list itself says "We used to think it measured how hard a method is to understand").

**Already on by default and relevant (no config needed):** `await_holding_lock`, `await_holding_refcell_ref` (suspicious, warn), `missing_safety_doc` (style, warn), `large_enum_variant` (perf, warn), `let_underscore_future` (suspicious, warn), `new_without_default` (style, warn, which mechanises half of **`new` and `Default`**).

**rustc lints:** `unsafe_op_in_unsafe_fn = "deny"` (escalates the 2024 default warn); `unreachable_pub = "warn"` (information hiding across crates); `let_underscore_drop = "warn"` (mechanises the "bound to `_name`, never to bare `_`" half of **Quiet destructors**: verified to fire on `let _ = Guard;`).

**Classification.** All of the above is **mechanical**; remove the matching prose from `CODING_STANDARDS.md` where a lint now covers it fully (see Conflicts).

## 10. Error handling: thiserror vs anyhow

1. **Source.**
   - thiserror README, "Comparison to anyhow": "Use thiserror if you care about designing your own dedicated error type(s) so that the caller receives exactly the information that you choose in the event of failure. This most often applies to library-like code. Use Anyhow if you don't care what error type your functions return, you just want it to be easy. This is common in application-like code." (<https://github.com/dtolnay/thiserror>). Docs: "Thiserror deliberately does not appear in your public API." (<https://docs.rs/thiserror/latest/thiserror/>).
   - anyhow: "a trait object based error type for easy idiomatic error handling in Rust applications"; `.context(...)` exists to "help the person troubleshooting the error understand where things went wrong"; backtraces are captured on Rust ≥1.65 and controlled by `RUST_BACKTRACE` / `RUST_LIB_BACKTRACE` (<https://docs.rs/anyhow/latest/anyhow/>).
   - std: `Result` is for "an anticipated runtime failure mode", `panic!` for "a bug that has been detected in your program" (<https://doc.rust-lang.org/std/macro.panic.html>).
   - Tauri: "everything returned from commands must implement serde::Serialize, including errors", with a thiserror enum as the documented pattern (<https://v2.tauri.app/develop/calling-rust/>).
2. **Rust/talkr.** By the authors' own split, `talkr-dictation` and the crates implementing each platform interface are "library-like": their callers (the core, `talkr-app`) need to *match* on failures. Examples: `ChannelSource` "device disconnected" vs "permission denied" (onboarding must prompt for the permission); `HotkeyListener` "Accessibility not granted" vs "Secure Event Input on" (ADR 0001 requires a distinct "Hotkey paused" state); `Transcriber` "Model missing" vs "Runtime failed". That needs `thiserror` enums. `talkr-app` is "application-like": `anyhow` with `.context()` is fine *inside* it. At the Tauri command boundary, errors must be `Serialize`, so commands return a small `thiserror` + `Serialize` enum. Whether `anyhow::Error` itself implements `Serialize` was not checked **[unverified]**; the Tauri docs' thiserror pattern sidesteps the question. Combine with C-GOOD-ERR (`Send + Sync`, lowercase messages) and the existing **Return what you consumed**.
3. **Classification.** **Judgement**: adopt **Typed errors at crate boundaries**. Partly **mechanical**: Cargo can't forbid a dependency per crate, but a CI check that `anyhow` appears only in `talkr-app`'s `Cargo.toml` is a one-line `cargo metadata`/`grep`.
4. **Conflict/overlap.** Overlaps **Return what you consumed** (the error variant carries the buffer back), which pushes even harder toward typed errors: you can't get a buffer back out of an `anyhow::Error` without downcasting. Also **Justify every crate**: `anyhow`/`thiserror` are dtolnay single-purpose crates with no networking, which fits.

## 11. Panics, `unwrap`, `expect`

1. **Source.**
   - Rust Book ch. 9.3: "returning `Result` is a good default choice when you're defining a function that might fail." Panicking is appropriate in "examples, prototype code, and tests". When "you have some other logic that ensures that the `Result` will have an `Ok` value", "it's perfectly acceptable to call `expect` and document the reason you think you'll never have an `Err` variant in the argument text". A *bad state* is a broken "assumption, guarantee, contract, or invariant" that is "unexpected", that later code relies on, and where "There's not a good way to encode this information in the types you use". "Panicking when the contract is violated makes sense because a contract violation always indicates a caller-side bug". "Contracts for a function, especially when a violation will cause a panic, should be explained in the API documentation". Validation goes in a type (`Guess::new`) "rather than repeating the validations everywhere" (<https://doc.rust-lang.org/book/ch09-03-to-panic-or-not-to-panic.html>).
   - std `Option::expect`, *Recommended Message Style*: "We recommend that `expect` messages are used to describe the reason you *expect* the `Option` should be `Some`", with the hint to focus on the word "should" (e.g. `"slice should not be empty"`). `Option::unwrap`: "its use is generally discouraged. Panics are meant for unrecoverable errors, and may abort the entire program." (<https://doc.rust-lang.org/std/option/enum.Option.html>).
   - `std::sync::Mutex` poisoning: "Most usage of a mutex will simply unwrap() these results, propagating panics among threads to ensure that a possibly invalid invariant is not witnessed." "Poisoning is only advisory": `PoisonError::into_inner` recovers the guard (<https://doc.rust-lang.org/std/sync/struct.Mutex.html>). "If the main thread panics it will terminate all your threads and end your program with code `101`." (<https://doc.rust-lang.org/std/macro.panic.html>).
2. **Rust/talkr.** A panic in talkr kills Dictation mid-sentence and loses the user's speech, so the bar is high:
   - `unwrap()` is banned outside tests (lint).
   - `expect("… should …")` is allowed only for the Book's "more information than the compiler" case. The message states the invariant, not the failure (`"default config should parse"`, not `"failed to parse"`).
   - `panic!`/`assert!` are for documented contract violations (`# Panics`), never for device, permission, file or Model failures, which are "anticipated runtime failure modes" and so `Result`.
   - Mutex lock poisoning: `lock().expect("… mutex should not be poisoned")` is acceptable per std docs. Recovering with `into_inner` needs a stated reason.
   - Never panic on the real-time audio callback thread (§12). It runs inside a callback from the OS audio stack, and the effect of unwinding there was not verified for cpal **[unverified]**. Treat it as forbidden.
   - Prefer a validating constructor (`SampleRate::new`) to repeated `expect`s (overlaps **Newtype the domain**).
3. **Classification.** `unwrap_used` = **mechanical** (deny, tests allowed via `clippy.toml`). `expect` message quality, the panic-vs-`Result` choice, and the poison policy = **judgement**: adopt **`expect` says why** and **Panics are for bugs**.
4. **Conflict/overlap.** Consistent with **Quiet destructors** (no panic in `Drop`). Also check the existing standards' **Borrow foreign strings** example, `CString::new(s)?`, which already uses `?`, so it's consistent.

## 12. Async and threading: real-time audio, global Hotkey, Tauri

### 12.1 The audio callback is real-time

1. **Source.**
   - cpal: "the given callback is called by a dedicated, high-priority thread"; "Creating and running a stream will *not* block the thread." (<https://docs.rs/cpal/latest/cpal/>). `build_input_stream`'s data callback is bound `D: FnMut(&[T], &InputCallbackInfo) + Send + 'static`, "Called periodically with captured audio data" (<https://docs.rs/cpal/latest/cpal/traits/trait.DeviceTrait.html>). cpal's docs do **not** state real-time rules themselves.
   - Ross Bencina (author of PortAudio's Windows/ASIO backends and AudioMulch), *Real-time audio programming 101: time waits for nothing* (<http://www.rossbencina.com/code/real-time-audio-programming-101-time-waits-for-nothing>): "If you don't know how long it will take, don't do it." His checklist: "Don't allocate or deallocate memory", "Don't lock a mutex", "Don't read or write to the filesystem or otherwise perform i/o. (In case there's any doubt, this includes things like calling printf or NSLog, or GUI APIs.)", "Don't call OS functions that may block waiting for something", "Don't execute any code that has unpredictable or poor worst-case timing behavior", "Don't call any code that you don't trust to follow these rules". On macOS specifically he quotes Apple guidance: "You also cannot be making calls to any ObjC or CF objects from inside your IOProc." Remedy: "Pre-allocate all your data", and hand work to other threads using lock-free FIFOs.
   - rtrb: "A realtime-safe single-producer single-consumer (SPSC) ring buffer." "Reading from and writing into the ring buffer is lock-free and wait-free." After construction, "no more memory is allocated (unless the type `T` does that internally)." (<https://docs.rs/rtrb/latest/rtrb/>).
2. **Rust/talkr.** Rust translations of Bencina's rules for the closure passed to `build_input_stream`:
   - No allocation: no `Vec::push` past capacity, `vec![]`, `format!`, `to_string`, `Box::new`, `String` building, `collect()`.
   - No deallocation: don't drop the last `Arc`/`Vec`/`Box` on this thread. Dropping frees.
   - No `Mutex::lock`/`RwLock`, no `std::sync::mpsc::Sender::send` on an unbounded `channel()`. std calls that channel "infinitely buffered", so growing it presumably allocates **[inference, not stated in the std docs]**. No blocking `SyncSender::send` ("blocking until there is buffer space available", <https://doc.rust-lang.org/std/sync/mpsc/index.html>).
   - No logging macros, `println!`, file or Tauri calls, and no `objc`/Core Foundation calls.
   - No `unwrap`/`expect`/indexing that could panic.
   The callback copies samples into a pre-allocated SPSC ring buffer (`rtrb` or equivalent) and returns. Overruns are counted with an atomic, not logged. Resampling, VAD and Transcript work happen on a consumer thread. This also keeps the `ChannelSource` trait deep: the core never sees the callback.
3. **Classification.** **Judgement**: adopt **Real-time callback stays real-time**. No Clippy lint can scope a check to one closure. A debug-build allocation guard such as the `assert_no_alloc` crate would make the allocation half mechanical; it was not researched here **[unverified]**.
4. **Conflict/overlap.** Applies **Justify every crate**: a ring-buffer crate must be justified. `rtrb` is small, single-purpose, with no networking. Overlaps **Callbacks own nothing they don't control** (lifetime of state captured by the callback).

### 12.2 Threads vs tasks, channels vs shared state

1. **Source.**
   - Tokio `spawn_blocking`: "issuing a blocking call or performing a lot of compute in a future without yielding is problematic" because "it may prevent the executor from driving other futures forward." "For workloads that run indefinitely or for extended periods", "prefer a dedicated thread"; "Use dedicated threads for long-lived or persistent blocking workloads." (<https://docs.rs/tokio/latest/tokio/task/fn.spawn_blocking.html>).
   - Tokio `Mutex`: "Contrary to popular belief, it is ok and often preferred to use the ordinary Mutex from the standard library"; the async mutex's only advantage is "the ability to keep it locked across an `.await` point"; for IO resources, "it is often better to spawn a task to manage the IO resource, and to use message passing to communicate with that task." (<https://docs.rs/tokio/latest/tokio/sync/struct.Mutex.html#which-kind-of-mutex-should-you-use>).
   - Rust Book ch. 16: "One increasingly popular approach to ensuring safe concurrency is message passing", quoting Go's "Do not communicate by sharing memory; instead, share memory by communicating." (<https://doc.rust-lang.org/book/ch16-02-message-passing.html>).
2. **Rust/talkr.** Suggested thread map:
   - **Audio callback** (OS-owned, real-time): §12.1.
   - **Hotkey event tap** (ADR 0001): long-lived, so a dedicated `std::thread` per Tokio's rule. The claim that a `CGEventTap` must be attached to a run loop on the thread that services it comes from Apple's docs, which were not fetched **[unverified]**.
   - **Transcription**: CPU-heavy and blocking (whisper.cpp-style Runtimes), so `tokio::task::spawn_blocking` per Dictation, or a dedicated worker thread fed by a channel. Never inline in an `async fn` or a sync Tauri command.
   - **Dictation core**: receives `Start`/`Finish`/`Cancel` Commands (ADR 0002) from the Hotkey thread and the Overlay over a channel. That is message passing, which fits the Commands pattern, and avoids a `Mutex<DictationState>` shared by three threads.
   - Shared state that remains (settings, Active Model): `std::sync::Mutex` is fine per Tokio, as long as it's never held across `.await` (`clippy::await_holding_lock`, warn by default).
   - Keep `talkr-dictation` free of Tokio and Tauri. Plain `std` channels and sync code keep the core testable with fakes and no runtime. That's a judgement call; ADR 0003's "nothing OS- or Runtime-specific" doesn't literally cover async runtimes.
3. **Classification.** **Judgement**: adopt **Right thread for the work** and **Commands over channels**. **Mechanical**: `await_holding_lock` and `await_holding_refcell_ref` are already on; `await_holding_invalid_type` (suspicious, warn) can list extra guard types in `clippy.toml` (`await-holding-invalid-types`); `large_futures` comes with pedantic.
4. **Conflict/overlap.** **Commands over channels** fits ADR 0002's "Typestate, driven by Commands". "Keep the core runtime-free" could become an ADR 0003 row if the user agrees; it's an architectural edge, which the standards say goes to an ADR first.

### 12.3 Tauri's command and async model

1. **Source.**
   - "Commands without the async keyword are executed on the main thread unless defined with #[tauri::command(async)]." "Async commands are executed on a separate async task using async_runtime::spawn." "you cannot simply include borrowed arguments in the signature of an asynchronous function", e.g. "&str and State<'_, Data>"; workaround: "Wrap the return type in a Result." Errors must be `serde::Serialize` (<https://v2.tauri.app/develop/calling-rust/>).
   - State: "you don't need to use Arc for things stored in State because Tauri will do this for you." With the wrong `State` type "you will not get a compile time error": the invoke "fails at runtime", and "Retrieving an unmanaged type directly with Manager::state() panics instead." (<https://v2.tauri.app/develop/state-management/>).
   - Rust → frontend: "The event system is not designed for low latency or high throughput situations"; "Channels are designed to be fast and deliver ordered data" (<https://v2.tauri.app/develop/calling-frontend/>).
   - "Tauri uses tokio Runtime to initialize code"; `async_runtime::spawn_blocking` "Runs the provided function on an executor dedicated to blocking operations" (<https://docs.rs/tauri/latest/tauri/async_runtime/index.html>).
2. **Rust/talkr.** A sync `#[tauri::command]` that does I/O, model loading or waits on a channel freezes the UI (it runs on the main thread). Such commands must be `async` or `#[tauri::command(async)]`, and CPU-bound work inside them goes to `spawn_blocking`. Streaming data to the Overlay (audio level meter, live partial Transcript) uses a Tauri `Channel`, not events. State types are registered once at startup in `talkr-app` and never fetched with `Manager::state()` in a way that can panic.
3. **Classification.** **Judgement**: part of **Right thread for the work**. Plus a small Tauri-specific rule, **Commands don't block the main thread**.
4. **Conflict/overlap.** Tauri lives only in `talkr-app` (ADR 0003), so these rules apply only there. No conflict.

---

## Conflicts and overlaps with the current documents (summary)

1. **OCP vs Earn the pattern elsewhere.** These look opposed, but Martin's own "strategic closure" (1996) says closure must be chosen "for the most probable changes". ADR 0002's table is that choice. Add one sentence so reviewers don't cite OCP outside the table.
2. **Rule of three vs Earn the pattern elsewhere.** "Second concrete case" (patterns) vs "third occurrence" (extraction) will read as inconsistent. State the three counts explicitly: knowledge = 1, behaviour-varying pattern = 2, code-shape extraction = 3.
3. **YAGNI vs one-implementation traits.** Fowler's YAGNI excludes "effort to make the software easier to modify", which backs ADR 0002's "not speculative generality". It does *not* back stub implementations for unbuilt OSes/Runtimes; say so.
4. **SRP vs deep modules.** Read SRP as Martin's "reason to change = people/actor", not "small functions"; side with Ousterhout's depth inside a platform interface ("simple insides").
5. **C-DEBUG vs privacy.** "All public types implement Debug" conflicts with speech never leaving the machine if `Debug` output reaches logs. Adopt C-DEBUG with redaction for speech-bearing types.
6. **Prose that lints now cover.** The standards' preamble says anything Clippy enforces belongs to Clippy. With the TOML below:
   - the `_name` vs bare `_` half of **Quiet destructors** is covered by `let_underscore_drop`;
   - "Every `unsafe fn` documents its contract under `# Safety`" in **Small unsafe blocks** is covered by `missing_safety_doc` (already default-on), and the one-op-per-block part by `multiple_unsafe_ops_per_block`;
   - the `Default` half of **`new` and `Default`** is covered by `new_without_default` (default-on);
   - **Borrowed arguments** is partly covered by `needless_pass_by_value` (pedantic).
   Trim or mark those halves as lint-backed.
7. **Anti-patterns section.** "Deny specific lints by name under `[workspace.lints]`" matches the proposed block. It uses `deny` only for the safety/panic lints and `warn` (turned into errors by CI's `-D warnings`) elsewhere.

---

## Recommended additions

Proposed rules for `CODING_STANDARDS.md` (judgement calls), one line each:

- **Deep platform interfaces.** Each platform interface is a small trait that hides one design decision likely to change (Parnas); a method that leaks OS/Runtime detail, exists for one non-core caller, or merely forwards a call is a finding.
- **Honour the contract.** Every implementation *and fake* of a platform interface meets the trait's documented `# Errors`/`# Panics`/timing contract: no stronger preconditions, no weaker results (LSP).
- **Strategic closure only.** Don't cite Open/Closed to demand abstraction outside ADR 0002's table; closure is chosen for the most probable changes, and the table is that list.
- **No presumptive features.** No stub OS/Runtime implementations, settings, flags, `Option` fields or `pub` items for features not in the current issue; one-implementation platform interfaces are exempt.
- **One home for each fact.** Domain knowledge (sample rate, Model metadata, default Hotkey, permission checks) is defined once, now; duplicated *code shape* may wait for a third occurrence.
- **Inline the wrong abstraction.** A shared function or generic growing `bool`/`Option` parameters or `if caller == …` branches for divergent callers is inlined back into its callers (Metz).
- **Hide the structure.** Fields private, `pub(crate)` by default, no reaching through another crate's internals (`a.b.c.d()`); builder and iterator chains are fine.
- **Typed errors at crate boundaries.** `talkr-dictation` and the crates implementing platform interfaces return `thiserror` enums that are `Send + Sync`, with lowercase messages the caller can match on; `anyhow` + `.context()` only inside `talkr-app`; Tauri commands return a `Serialize` error enum.
- **`expect` says why.** `expect` only where you know more than the compiler, with a "should …" message naming the invariant; `.lock()` poisoning may `expect`, recovering via `into_inner` needs a reason.
- **Panics are for bugs.** `panic!`/`assert!` only for documented contract violations; device, permission, file and Model failures are `Result`; nothing panics on the audio callback.
- **Real-time callback stays real-time.** The audio callback doesn't allocate, free, lock, log, print, do I/O, call ObjC/CF, or block; it copies into a pre-allocated lock-free SPSC buffer and returns.
- **Right thread for the work.** Long-lived loops (event tap, audio consumer) get dedicated `std` threads; Model inference goes to `spawn_blocking` or a worker; nothing blocking runs in an `async fn`; no `std` lock across `.await`.
- **Commands over channels.** Hotkey, Overlay and audio threads talk to the Dictation core by sending Commands/frames over channels, not by sharing a `Mutex`-guarded state.
- **Keep the core runtime-free.** `talkr-dictation` depends on neither Tokio nor Tauri (candidate ADR 0003 row).
- **Commands don't block the main thread.** A `#[tauri::command]` doing I/O, waiting or inference is `async` (or `#[tauri::command(async)]`); stream to the Overlay with a Tauri `Channel`, not events.
- **Teardown doesn't block in `Drop`.** A guard whose release can block (joining a thread, stopping a run loop) exposes `stop()`/`close() -> Result`; `Drop` is the non-blocking fallback (extends **Quiet destructors**, C-DTOR-BLOCK).
- **Name intent, not `bool`.** Arguments carry meaning through enums/newtypes, e.g. `Mode::Hold` rather than `true` (extends **Newtype the domain**, C-CUSTOM-TYPE).
- **No speech in logs.** Transcript text, audio and Dictionary entries never reach logs, `Debug` output, panic or error messages; speech-bearing types get a redacting `Debug`.

Not adopted as rules: KISS, SRP, OCP, DIP, ISP and composition-over-inheritance as standalone rules. Each is either already covered (**Earn the pattern elsewhere**, **Point inward**, **Split for borrowing**, **`Deref` is for pointers**) or folded into a rule above.

Proposed root `Cargo.toml` block (verified with `cargo clippy` 0.1.99 / rustc 1.99.0, edition 2024: no unknown-lint warnings):

```toml
[workspace.lints.rust]
unsafe_op_in_unsafe_fn = "deny"   # 2024 default is warn; FFI crates must scope every unsafe op
unreachable_pub = "warn"          # pub that no other crate can reach -> pub(crate)
let_underscore_drop = "warn"      # `let _ = guard;` drops immediately (Quiet destructors)

[workspace.lints.clippy]
pedantic = { level = "warn", priority = -1 }
# pedantic carve-outs for an unpublished app workspace
missing_errors_doc = "allow"
missing_panics_doc = "allow"
must_use_candidate = "allow"

# panics
unwrap_used = "deny"
todo = "warn"
unimplemented = "warn"
exit = "warn"

# unsafe / FFI
undocumented_unsafe_blocks = "deny"
multiple_unsafe_ops_per_block = "warn"
unnecessary_safety_comment = "warn"
unnecessary_safety_doc = "warn"

# resources and ownership
mem_forget = "warn"
clone_on_ref_ptr = "warn"

# suppressions explain themselves
allow_attributes = "warn"
allow_attributes_without_reason = "warn"

# privacy / debugging remnants
dbg_macro = "warn"
print_stdout = "warn"
print_stderr = "warn"

# dependencies
wildcard_dependencies = "deny"
```

Each member crate adds `[lints] workspace = true`. Companion `clippy.toml` at the workspace root:

```toml
allow-unwrap-in-tests = true
allow-print-in-tests = true
allow-dbg-in-tests = true
```

CI: `cargo clippy --workspace --all-targets -- -D warnings`, plus two small checks: `talkr-dictation` has no OS/Runtime/Tokio/Tauri dependency (**Point inward**), and `anyhow` appears only in `talkr-app`.
