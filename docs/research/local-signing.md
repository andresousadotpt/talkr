# Local code signing so macOS permissions survive rebuilds

Research for [#8](https://github.com/andresousadotpt/talkr/issues/8), part of the v1 map [#1](https://github.com/andresousadotpt/talkr/issues/1).
Researched 2026-12-04 against Tauri v2 docs and source (`tauri-apps/tauri` at `881424a`), Apple technotes, Apple developer documentation, and Apple DTS (Quinn "The Eskimo!") answers on the Apple Developer Forums.

## Answer

Sign every build of talkr with the **same non-ad-hoc code signing identity** and keep the **bundle identifier fixed**. A self-signed "Code Signing" certificate made once in Keychain Access is enough; it needs no Apple Developer account. Tauri passes `bundle > macOS > signingIdentity` (or `APPLE_SIGNING_IDENTITY`) straight to `codesign`. The resulting designated requirement (DR) depends on the certificate and the identifier, not on the binary's hash, so TCC treats each rebuild as the same app. The Microphone, Accessibility and Input Monitoring grants then carry over.

Two conditions matter as much as the certificate:

- Grant permissions to the **bundled `.app`**, built with `tauri build`, not to the `tauri dev` binary. A binary started from Terminal has Terminal as its "responsible code".
- With Tauri's default hardened runtime, the Microphone also needs the `com.apple.security.device.audio-input` entitlement and an `NSMicrophoneUsageDescription` in `Info.plist`.

## Why ad-hoc signatures reset TCC permissions

- macOS identifies an app across versions by its **designated requirement**. TCC records the DR when the user grants access, and on every later access it checks that the running app still satisfies that DR. In Apple's words: "macOS solves this problem by recording your app's DR in its database of apps authorized to access the microphone. Each time your app tries to access the microphone, macOS checks that this version of the app satisfies the original DR. In short, the DR is all about code identity." ([TN3127, Designated requirement][tn3127])
- "Unsigned code has no DR. Ad hoc signed code, called Sign to Run Locally by Xcode, has a DR but it's tied to that specific version of the code. … If you tweak the code and run it again, macOS repeats that prompt." ([TN3127][tn3127]) In practice an ad-hoc DR pins the code's **cdhash**, a hash of the code directory. TN3127 gives `cdhash H"…"` as its example of a requirement that matches exactly one build, and any change to the binary changes the cdhash ([TN3126][tn3126]).
- Apple DTS says the same thing: "Ad hoc signed code does not include a stable DR, and thus macOS is unable to tell that version N+1 of your app is the 'same code' as version N." The advice is to "sign your code with a stable code-signing identity" ([forum 795739][f795739]). Another answer: "99 times out of a 100 this is caused by the program not having a stable signing identity. The signing identity is used as a component of the designated requirement (DR), and TCC uses the DR to track whether build N+1 of your program is the same as build N." ([forum 707177][f707177])
- Tauri's ad-hoc option, `"signingIdentity": "-"`, has exactly this problem. Tauri documents it only as a way to satisfy Apple Silicon's "must be signed to run" rule ([Tauri macOS signing][tauri-sign]).

### Why a self-signed certificate is enough

- A DR normally combines a check on the signer with an `identifier` term ([TN3127][tn3127]). With a stable certificate and a stable identifier, the DR is the same for every build.
- TN2206: "Many parts of macOS do not care about the identity of the signer. (Gatekeeper is a notable exception.) They care only whether the program is validly signed and stable. Stability is determined through the designated requirement (DR) mechanism, and does not depend on the nature of the certificate authority used. … Self-signed identities and homemade certificate authorities (CA) work by default for this case." ([TN2206][tn2206])
- Apple's Code Signing Guide describes this use directly: a Certificate Assistant self-signed certificate "is not recognized by users' operating systems as a valid certificate for any purpose other than validating the designated requirement of your signed code … the user can only verify that two versions of your application came from the same source" ([Code Signing Tasks][cs-tasks]). For a build-from-source personal tool, that limit is all we need.
- For a self-signed certificate, "the leaf and root refer to the same single certificate" ([Requirement Language][req-lang]). `codesign` generates a default DR from the signing identity ([TN3127, Default DRs][tn3127]). For a non-Apple certificate we expect it to look like `identifier "<bundle id>" and certificate leaf = H"<sha1 of cert>"`. **Not verified here**: we created no certificate on this machine. Step 6 below checks it on the first real build.

### The Apple-blessed alternative

Apple DTS recommends an Apple-issued **Apple Development** identity for day-to-day work. He adds: "Apple Development signing does not require that you be part of a paid team. It just requires that you have an Apple Account. Xcode can use any Apple Account to sign code under its Personal Team feature." ([forum 782645][f782645], [forum 730043][f730043]) This also gives a stable DR, of the form `identifier … and anchor apple generic and certificate leaf[subject.CN] = "Apple Development: …"` ([TN3127][tn3127]). It needs Xcode and an Apple Account sign-in, and the certificate is renewed through Xcode. The self-signed route needs neither and stays fully offline.

## Setup (self-signed, reproducible)

You do this once per Mac. Nothing here was run during the research.

1. **Create the certificate** in Keychain Access, following [Code Signing Tasks][cs-tasks]:
   Keychain Access → Certificate Assistant → Create a Certificate…
   - Name: e.g. `talkr local signing`. This becomes the signing identity name.
   - Identity Type: **Self Signed Root**
   - Certificate Type: **Code Signing**
   - Tick **Let me override defaults**. Set a long **Validity Period** (e.g. 3650 days) so you rarely need a new certificate. A new certificate has a different hash, which means a new DR and one more round of re-granting.
   - Accept the remaining defaults. The key pair is stored in the login keychain.
2. **Check that codesign can see it:**
   ```sh
   security find-identity -p codesigning
   ```
   Tauri's docs use `security find-identity -v -p codesigning` to list identities ([Tauri macOS signing][tauri-sign]). `-v` shows only *valid* identities, and an untrusted self-signed root may be left out of that list even though `codesign` can still use it. If `codesign` refuses the identity, set the certificate's Trust → Code Signing to **Always Trust** in Keychain Access. This last point is common practice; we did not verify it against an Apple document.
3. **Fix the bundle identifier** in `src-tauri/tauri.conf.json` (top-level `identifier`, reverse-DNS; `com.tauri.dev` is rejected by `tauri build`, see [Tauri config][tauri-config]) and never change it. TCC keys grants by bundle ID (`tccutil reset <service> <bundle id>`, [Resetting access][tcc-reset]), and the DR includes the `identifier` term.
4. **Point Tauri at the identity.** Either put it in config:
   ```json
   { "bundle": { "macOS": { "signingIdentity": "talkr local signing" } } }
   ```
   or set it per shell with `export APPLE_SIGNING_IDENTITY="talkr local signing"` ([Tauri macOS signing][tauri-sign]). Tauri runs `codesign --force -s <identity> [--options runtime] [--entitlements <file>] <path>` with whatever name you give it, so a self-signed identity works as well as an Apple one. Leave `APPLE_CERTIFICATE`/`APPLE_CERTIFICATE_PASSWORD` unset; those import a `.p12` into a temporary keychain for CI ([`tauri-bundler/src/bundle/macos/sign.rs`][tauri-sign-rs], [`tauri-macos-sign/src/keychain.rs`][tauri-keychain-rs]).
5. **Declare what the app accesses.** `hardenedRuntime` defaults to `true` ([Tauri config][tauri-config]). Under the hardened runtime the Microphone needs the Audio Input entitlement ([audio-input][ent-audio], [Hardened Runtime][hardened]):
   - `src-tauri/Entitlements.plist`:
     ```xml
     <?xml version="1.0" encoding="UTF-8"?>
     <!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
     <plist version="1.0"><dict>
       <key>com.apple.security.device.audio-input</key><true/>
     </dict></plist>
     ```
     and `"bundle": { "macOS": { "entitlements": "./Entitlements.plist" } }` ([Tauri app bundle][tauri-bundle]).
   - `src-tauri/Info.plist` with `NSMicrophoneUsageDescription`. Apple says it "is required if your app uses APIs that access the device's microphone" ([NSMicrophoneUsageDescription][ns-mic]). Tauri merges this file into the generated one ([Tauri app bundle][tauri-bundle]).
   - Accessibility and Input Monitoring have no usage-description key or entitlement. They are granted in System Settings → Privacy & Security, and that grant is tracked by the same DR ([Resetting access][tcc-reset] lists `Accessibility`, `ListenEvent` and `PostEvent` with no Info.plist key).
6. **Build, install to a fixed path, and check the DR:**
   ```sh
   npm run tauri build -- --bundles app        # or: cargo tauri build --bundles app
   codesign -d -r- src-tauri/target/release/bundle/macos/talkr.app
   # expect: designated => identifier "<bundle id>" and certificate leaf = H"…"   (no cdhash)
   ```
   Copy the `.app` to `/Applications` (or run it from one fixed path every time) and grant permissions to that copy. To prove that a rebuild keeps its identity, use the TN3127 mutual-DR check: save the DR of build N, then verify build N+1 against it.
   ```sh
   codesign -d -r old.req.txt /Applications/talkr.app && sed -i '' 's/designated => //' old.req.txt
   # …rebuild…
   codesign --verify -vv -R old.req.txt src-tauri/target/release/bundle/macos/talkr.app   # "explicit requirement satisfied"
   ```
7. **Day-to-day loop.** `tauri dev` runs an unbundled binary from `target/`, started by the terminal. Quinn: a tool "run by the user from Terminal — The tool's responsible code is Terminal" ([forum 756510][f756510]). Under `tauri dev`, permission prompts and grants therefore attach to your terminal app, not to talkr. (Tauri still embeds the merged Info.plist into the binary, see [`tauri-codegen/src/context.rs`][tauri-codegen], so usage strings are present.) Use `tauri build --debug --bundles app` and launch the `.app` when you test Dictation end to end with real permissions.

## Inspecting and resetting TCC while debugging

From [Resetting access to protected resources in macOS][tcc-reset] and `man tccutil`:

```sh
tccutil reset Microphone    <bundle id>   # re-prompt for the microphone
tccutil reset Accessibility <bundle id>   # remove stale Accessibility entry
tccutil reset ListenEvent   <bundle id>   # Input Monitoring
tccutil reset PostEvent     <bundle id>   # "sending keystrokes"
tccutil reset All           <bundle id>   # everything for talkr
codesign -d -r- /Applications/talkr.app   # what DR TCC will record
codesign -dvv  /Applications/talkr.app    # Authority=…, Identifier=…, Signature=adhoc?
```

A common symptom: after a build with a changed DR, the Accessibility toggle in System Settings still shows **on** for talkr, but the app is not trusted. The stored entry belongs to the old DR. Reset it with `tccutil reset Accessibility <bundle id>` and grant again. This follows from TN3127's DR check; the symptom itself is our inference, not an Apple statement.

## Things that will still cause a re-prompt

- Changing the bundle identifier.
- Signing with a different certificate, including a newly created one with the same name. The leaf hash changes. The same goes for switching between self-signed and Apple Development, since TN3127 shows that differently-anchored DRs are not mutually compatible.
- Any build signed ad hoc (`"-"`), unsigned, or run via `tauri dev`.

## Open questions for a decision ticket

- **Self-signed vs. free Apple Development (Personal Team).** Self-signed is offline and needs no Apple Account. Apple Development is what Apple DTS recommends and needs Xcode plus an Apple Account. The spec should pick one and say so in the build-from-source instructions.
- **Where the identity name lives.** In the public repo's `tauri.conf.json`, where it forces every builder to use the same certificate name, or only in `APPLE_SIGNING_IDENTITY`, which keeps the repo neutral but means a forgotten variable silently builds unsigned. Related: should the build fail loudly when no identity is set?
- **Hardened runtime on or off** for local builds. On (the Tauri default) requires the audio-input entitlement. Off removes that step but also drops protections that cost nothing here.
- **Which TCC services talkr really needs** depends on the hotkey and paste mechanism. That is outside this ticket: Accessibility vs. `PostEvent` for synthetic Cmd-V, and whether the hotkey API needs Input Monitoring (`ListenEvent`) at all.

## Sources

- [TN3127: Inside Code Signing: Requirements][tn3127] (Apple)
- [TN3126: Inside Code Signing: Hashes][tn3126] (Apple)
- [TN2206: macOS Code Signing In Depth][tn2206] (Apple, archived)
- [Code Signing Guide: Code Signing Tasks][cs-tasks] (Apple, archived)
- [Code Signing Requirement Language][req-lang] (Apple, archived)
- [Resetting access to protected resources in macOS][tcc-reset] (Apple)
- [Audio Input entitlement][ent-audio], [Hardened Runtime][hardened], [NSMicrophoneUsageDescription][ns-mic] (Apple)
- Apple Developer Forums, Quinn "The Eskimo!" (Apple DTS): [795739][f795739], [707177][f707177], [782645][f782645], [730043][f730043], [756510][f756510]
- [Tauri v2: macOS code signing][tauri-sign], [Tauri v2: macOS application bundle][tauri-bundle], [Tauri v2 config reference][tauri-config]
- Tauri source: [`sign.rs`][tauri-sign-rs], [`keychain.rs`][tauri-keychain-rs], [`context.rs`][tauri-codegen]

[tn3127]: https://developer.apple.com/documentation/technotes/tn3127-inside-code-signing-requirements
[tn3126]: https://developer.apple.com/documentation/technotes/tn3126-inside-code-signing-hashes
[tn2206]: https://developer.apple.com/library/archive/technotes/tn2206/_index.html
[cs-tasks]: https://developer.apple.com/library/archive/documentation/Security/Conceptual/CodeSigningGuide/Procedures/Procedures.html
[req-lang]: https://developer.apple.com/library/archive/documentation/Security/Conceptual/CodeSigningGuide/RequirementLang/RequirementLang.html
[tcc-reset]: https://developer.apple.com/documentation/xcode/resetting-access-to-protected-resources-in-macos
[ent-audio]: https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.security.device.audio-input
[hardened]: https://developer.apple.com/documentation/security/hardened-runtime
[ns-mic]: https://developer.apple.com/documentation/bundleresources/information-property-list/nsmicrophoneusagedescription
[f795739]: https://developer.apple.com/forums/thread/795739
[f707177]: https://developer.apple.com/forums/thread/707177
[f782645]: https://developer.apple.com/forums/thread/782645
[f730043]: https://developer.apple.com/forums/thread/730043
[f756510]: https://developer.apple.com/forums/thread/756510
[tauri-sign]: https://v2.tauri.app/distribute/sign/macos/
[tauri-bundle]: https://v2.tauri.app/distribute/macos-application-bundle/
[tauri-config]: https://v2.tauri.app/reference/config/
[tauri-sign-rs]: https://github.com/tauri-apps/tauri/blob/881424a98439e7f65674d56d4fc3355d99000615/crates/tauri-bundler/src/bundle/macos/sign.rs
[tauri-keychain-rs]: https://github.com/tauri-apps/tauri/blob/881424a98439e7f65674d56d4fc3355d99000615/crates/tauri-macos-sign/src/keychain.rs
[tauri-codegen]: https://github.com/tauri-apps/tauri/blob/881424a98439e7f65674d56d4fc3355d99000615/crates/tauri-codegen/src/context.rs
