# Research: making the no-network guarantee enforced and verifiable

Ticket: [#7](https://github.com/andresousadotpt/talkr/issues/7) (feeds decision ticket [#10](https://github.com/andresousadotpt/talkr/issues/10)). Researched 2026-12-04.

**The promise:** talkr never touches the network, except to download a **Model**, either from the **Catalog** or from a URL the user pastes. A reader of the public repo must be able to check this claim, not just trust it.

## Answer in one paragraph

No single mechanism enforces "network only for Model downloads" on macOS for a self-built, non-App-Store app. App Sandbox network entitlements are one all-or-nothing Boolean with no per-host scoping, and the App Sandbox also forbids things a **Dictation** app needs. The macOS firewall filters only incoming traffic. The guarantee therefore has to come from layers that a reader can check mechanically:

1. All HTTP code lives in one crate, enforced in CI by `cargo-deny` and clippy.
2. A strict webview CSP, with no Tauri HTTP or updater plugin.
3. Catalog downloads pinned to a hash.
4. A runtime test that kills the process on any outgoing connection.
5. A short `PRIVACY.md` that gives the exact commands to re-check each claim.

Optionally, a cargo feature can build talkr with no networking code at all, as KeePassXC does.

## Enforcement layers

Each row says what the layer guarantees, what it does not, and how a reader verifies it.

| # | Layer | What it actually guarantees | What it does **not** cover | How a reader verifies it |
|---|---|---|---|---|
| 1 | **One download crate** (e.g. `talkr-download`), the only crate that depends on an HTTP client | Networking code has one home to audit | Nothing on its own; it needs layers 2 and 3 to stay true | Read one crate |
| 2 | **`cargo-deny` `[bans]`**: HTTP/socket crates denied, with `wrappers` naming only the download crate. Updater and telemetry crates denied outright | CI fails if any other crate starts depending directly on `reqwest`/`hyper`/`ureq`/etc., or if `tauri-plugin-updater`, `tauri-plugin-http` or `sentry` appears anywhere | `std::net`, raw `libc` sockets, and C/C++ code (e.g. whisper.cpp) | `deny.toml` plus `cargo deny check bans` |
| 3 | **Clippy `disallowed-types` / `disallowed-methods`** on `std::net::TcpStream`, `UdpSocket`, `TcpListener`, `ToSocketAddrs`, with an explicit `#[allow]` only in the download crate | Workspace code cannot open std sockets without a visible, greppable exemption | Code in dependencies (clippy lints only the workspace) | `clippy.toml`, `cargo clippy -- -D warnings`, `rg 'allow\(clippy::disallowed'` |
| 4 | **Webview lockdown**: `app.security.csp` with `default-src 'self'` and `connect-src ipc: http://ipc.localhost`; no remote URLs in windows; no `tauri-plugin-http`; minimal capabilities; an `on_navigation` handler that refuses non-local URLs | The UI's JavaScript cannot `fetch`/XHR/WebSocket/`sendBeacon`/`<a ping>` to any host. Downloads are started by a Rust command, never by the frontend | Rust code. Tauri says capabilities do not protect against "Malicious or insecure Rust code" | `tauri.conf.json` and `capabilities/*.json` |
| 5 | **Pinned, verified downloads**: each Catalog entry pins a URL at a commit revision plus `sha256` and size. The SHA-256 is computed while streaming and the file is moved into `~/.talkr/` only on a match. User-URL downloads show the host, need an explicit action, and display the computed SHA-256 | A Catalog download is exactly the reviewed bytes. Nothing else is fetched (no metadata, no "latest") | Contents of user-supplied URLs (by design) | The Catalog file in the repo, plus the verification code in the download crate |
| 6 | **Runtime "kill on connect" test**: run the talkr binary or a headless pipeline test under `sandbox-exec` with `(deny network-outbound (with send-signal SIGKILL))` and exercise a full Dictation | Any outgoing connection attempt from that process during the tested flow kills it, so the test fails. Verified locally on macOS 26: a socket `connect` exits with code 137 | Untested code paths. WebKit's separate Networking process (see the WKWebView caveat below). `sandbox-exec` is marked **DEPRECATED** in its man page | Run the test script |
| 7 | **User-side observation**: LuLu (free, open source) or Little Snitch; `nettop -p <pid>`; `lsof -i -a -p <pid>` | Anyone can watch the running app and see that no connections happen outside a Model download | Proof over all possible inputs | Instructions in `PRIVACY.md` |
| 8 | **Optional "no-download" build**: a cargo feature (`download`, on by default). `--no-default-features` compiles talkr with no HTTP crate, so Models are imported from files only | The strongest claim available: the binary contains no networking code. `cargo tree` proves it | Usability (no Catalog downloads in that build) | `cargo tree --no-default-features -e normal \| rg -i 'reqwest\|hyper'` returns nothing |
| 9 | **App Sandbox** (`com.apple.security.app-sandbox` without `network.client`) | OS-enforced: the process cannot open outgoing connections | **Not viable for v1 as the main app**; see below | `codesign -d --entitlements -` |

### Why App Sandbox is not the answer for v1

- **The network entitlement is a single Boolean:** `com.apple.security.network.client` is "A Boolean value indicating whether your app may open outgoing network connections." There is no way to allow only one host. Since talkr must download Models, the app would need the entitlement, and that removes the network restriction.
- **The sandbox forbids "Use of accessibility APIs in assistive apps"**, along with sending Apple Events to arbitrary apps. Pasting at the cursor of the focused app is very likely to need these. The paste mechanism still has to be confirmed (see the open questions).
- **A sandboxed app "doesn't have unrestricted access to the user's home folder"**; it gets a container under `~/Library/Containers`. That conflicts with the standing decision to store Models in `~/.talkr/`.
- **Community reports** (Apple Developer Forums; not confirmed by Apple) say a sandboxed WKWebView can need `network.client` just to render local content.
- **The built-in macOS firewall** settings describe only incoming connections, so they cannot block talkr's outgoing traffic.

A later option is to split the downloader into a separately signed helper and sandbox the main app with no network access. This runs into the accessibility and home-folder problems above, so it is not worth doing for v1.

### Caveat: WKWebView networking runs in another process

WebKit's architecture has a separate **Networking process** that "handles network requests" for all WebContent processes. Traffic from the webview is therefore not attributed to talkr's own PID in `nettop`/`lsof`. It is also probably not covered by a `sandbox-exec` profile applied to the talkr binary, because WebKit's XPC services are launched separately. This is not verified. For the webview, the CSP in layer 4 is the control, not the runtime test. In LuLu or Little Snitch, webview traffic would show up under WebKit's networking process.

### Caveat: Hugging Face redirects to CDN hosts

`https://huggingface.co/<repo>/resolve/<rev>/<file>` answers with a redirect to a CDN host. Observed: `us.aws.cdn.hf.co`. A host allowlist must therefore cover redirect targets, or check only the initial host and rely on the hash check.

Two response details help with verification. The `X-Linked-ETag` header and the `lfs.oid` field from `GET /api/models/<repo>/tree/<rev>` both contain the file's SHA-256 (checked: `ggml-base.en.bin` gives `a03779c8…c6d002` in both). `X-Repo-Commit` gives the commit to pin. The `huggingface_hub` docs state: "An object's ETag is: its git-sha1 if stored in git, or its sha256 if stored in git-lfs."

So for a pasted HF URL, talkr can show the expected SHA-256 before downloading and verify the file against it, at the cost of one metadata request to the same host.

## How established apps handle this

- **KeePassXC** has a build-time switch, `KPXC_FEATURE_NETWORK`, described as "Code that can reach out to external networks is included (e.g. downloading icons)". Update checks sit behind a separate `KPXC_FEATURE_UPDATES`, which "requires networking". Its `INSTALL.md` says the app can be built "with all TCP/IP networking code disabled". This is the model for layer 8.
- **Handy** (an open-source Tauri speech-to-text app, the closest analog) only *claims* privacy in its README ("works completely offline", "Your voice stays on your computer"). It downloads Models from `blob.handy.computer` and `huggingface.co` and ships the Tauri updater. The README does not document update checks or how to verify the claim. This is the gap talkr's promise is meant to close.

## Recommendation

For v1, adopt layers **1–7** and document them in a `PRIVACY.md` (or a "Network" section of the README). For every claim, it should give the file that enforces the claim and the command that checks it:

1. **Workspace layout:** one `talkr-download` crate owns `reqwest` (rustls, no cookies, no proxy auto-config extras). Every other crate is network-free.
2. **`deny.toml`:**
   - Deny outright: `tauri-plugin-updater`, `tauri-plugin-http`, `sentry`, and any analytics crate.
   - Deny with `wrappers = ["talkr-download"]`: `reqwest`, `ureq`, `curl`, `isahc`, `surf`, `attohttpc`.
   - Deny with `wrappers = ["reqwest"]` (or the equivalent client): `hyper`, `h2`.
   - Deny with no wrapper: `tungstenite`, `tokio-tungstenite`.
   - Run `cargo deny check bans` in CI.
3. **`clippy.toml`:** `disallowed-types` for `std::net::{TcpStream, UdpSocket, TcpListener}`; build with `-D warnings`.
4. **`tauri.conf.json`:** a strict `app.security.csp` (and `devCsp`), no remote window URLs, `dangerousDisableAssetCspModification` left unset, and minimal `capabilities/`.
5. **Catalog as data in the repo:** URL pinned to a commit, plus `sha256` and size. Streamed verification, then an atomic move into `~/.talkr/`.
6. **A `scripts/no-network-test.sh`** (or `cargo test` wrapper) that runs the headless Dictation pipeline under `sandbox-exec` with deny + SIGKILL.
7. **`PRIVACY.md`:** the list of every network request talkr can make (only Model download URLs), plus LuLu/`nettop` instructions.

Layer 8 (a no-download build) is cheap once layer 1 exists, and gives the strongest verifiable claim. Whether to ship it is a decision for #10.

## Open questions for #10

- **User-pasted URLs:** allow any HTTPS host with a warning plus a displayed SHA-256? Or allowlist hosts? The allowlist would need to cover HF CDN redirect hosts.
- **A file-import-only / no-download build:** should one ship (layer 8)? Should a runtime "lockdown" setting also disable downloads?
- **The runtime test:** does it run in CI on a macOS runner, or only locally? Is a deprecated `sandbox-exec` acceptable as the test harness?
- **Paste-at-cursor mechanism:** confirm it (synthetic Cmd+V via CGEvent or the Accessibility API). This settles whether App Sandbox is permanently off the table.

## Sources

- Tauri v2, Content Security Policy: <https://v2.tauri.app/security/csp/>. "The CSP protection is only enabled if set on the Tauri configuration file"; Tauri "appends its nonces and hashes … automatically"; the example uses `connect-src ipc: http://ipc.localhost`.
- Tauri v2, Capabilities: <https://v2.tauri.app/security/capabilities/>. Capabilities do not protect against "Malicious or insecure Rust code" or "Intentional bypasses from Rust code".
- Tauri v2, configuration reference (`app.security.csp`, `devCsp`, `dangerousDisableAssetCspModification`, `bundle.macOS.entitlements`): <https://v2.tauri.app/reference/config/>
- Tauri v2, HTTP client plugin (URL `allow`/`deny` scopes apply to the frontend fetch; the Rust example calls `reqwest` directly): <https://v2.tauri.app/plugin/http-client/>
- Tauri v2, Updater (a separate plugin, `tauri-plugin-updater`, installed explicitly): <https://v2.tauri.app/plugin/updater/>
- Tauri `WebviewWindowBuilder::on_navigation`: <https://docs.rs/tauri/latest/tauri/webview/struct.WebviewWindowBuilder.html>
- MDN, CSP `connect-src` (covers `fetch`, XHR, WebSocket, EventSource, `sendBeacon`, `<a ping>`; falls back to `default-src`): <https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy/connect-src>
- cargo-deny, `[bans]` config (`deny`, `wrappers` "allows specific crates to have a direct dependency on the banned crate but denies all transitive dependencies on it", `allow`, `features`): <https://embarkstudios.github.io/cargo-deny/checks/bans/cfg.html>
- Clippy, `disallowed-types` / `disallowed-methods` configuration: <https://doc.rust-lang.org/clippy/lint_configuration.html>
- Apple, `com.apple.security.network.client`: <https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.security.network.client>
- Apple, Protecting user data with App Sandbox (restricted activities; container; `codesign` check): <https://developer.apple.com/documentation/security/protecting-user-data-with-app-sandbox>
- Apple, Accessing files from the macOS App Sandbox: <https://developer.apple.com/documentation/security/accessing-files-from-the-macos-app-sandbox>
- Apple Support, firewall settings (incoming connections only): <https://support.apple.com/guide/mac-help/change-firewall-settings-on-mac-mh11783/mac>
- Apple Developer Forums (community report, low trust), "WKWebView requires com.apple.security.network.client for local content": <https://developer.apple.com/forums/thread/116359>
- `sandbox-exec(1)` and `nettop(1)` man pages (macOS 26, local). The `sandbox-exec` deny/SIGKILL behaviour was checked by hand.
- WebKit, WebKit2 multi-process architecture (Networking process): <https://docs.webkit.org/Deep%20Dive/Architecture/WebKit2.html>
- Hugging Face, `huggingface_hub` file download reference (ETag = SHA-256 for LFS files; revision pinning): <https://huggingface.co/docs/huggingface_hub/en/package_reference/file_download>. Observed headers/API: `curl -I https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base.en.bin` and `https://huggingface.co/api/models/ggerganov/whisper.cpp/tree/main`.
- KeePassXC `CMakeLists.txt` / `INSTALL.md` (`KPXC_FEATURE_NETWORK`): <https://github.com/keepassxreboot/keepassxc/blob/develop/CMakeLists.txt>, <https://github.com/keepassxreboot/keepassxc/blob/develop/INSTALL.md>
- Handy README: <https://github.com/cjpais/Handy/blob/main/README.md>
- LuLu (free, open-source outbound firewall): <https://objective-see.org/products/lulu.html>
