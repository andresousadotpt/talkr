# Research: pausing and resuming playing media during a Dictation on macOS

Answers [#20](https://github.com/andresousadotpt/talkr/issues/20). Feeds the map ([#1](https://github.com/andresousadotpt/talkr/issues/1)).

Researched 2026-12-04. Live probes ran on macOS 26.5.1 (25F80), Apple Silicon, while a video was playing in Microsoft Edge. Source code was read at these commits: Handy `7f9626b`, Handy PR [#1028](https://github.com/cjpais/Handy/pull/1028) (open), VoiceInk `c7a2e27`, Hex `3e30072`, VoiceTypr `f86e571`, OpenSuperWhisper `c8e6fe7`, `ungive/mediaremote-adapter` `9e9dcbe`, `ejbills/mediaremote-adapter` `7d5b6cc`, `media-remote` crate 0.5.2 (`17821e2`).

## Answer

**There is no public macOS API for one app to read or control another app's playback.** The only system-wide mechanism is Apple's private **MediaRemote** framework. Since macOS 15.4, MediaRemote refuses to give now-playing *state* to third-party processes. That restriction still holds on macOS 26.5.1. Apple's own platform binaries (`/usr/bin/perl`, `/usr/bin/osascript`) are still served. Every working open-source implementation routes the state query through one of them.

**Recommended mechanism (macOS):**

1. **Read state through an Apple platform binary.** Run a small MediaRemote helper inside `/usr/bin/perl` using `ungive/mediaremote-adapter` (BSD-3, built from source and bundled), or run a JXA snippet through `/usr/bin/osascript`. Both were verified working on 26.5.1 (see [Live probe](#live-probe-macos-2651)). Use the result to decide whether anything is playing and which app it is (`bundleIdentifier`, `playing`).
2. **Pause only if `playing == true`.** Send an explicit MediaRemote **Pause** (not a toggle) through the same helper. Remember a pause token holding the bundle ID and a Dictation ID. Confirm the pause took effect by re-reading state. If the player is still playing, fall back to posting the hardware Play/Pause key (`NX_KEYTYPE_PLAY`) with `CGEventPost`. That needs Accessibility, which talkr already holds for paste.
3. **On Dictation end or cancel, resume only what talkr paused.** Resume only if *all* of these hold: the token exists, the same bundle ID is still the now-playing app, it is still running, and it is still **paused**. Send **Play**, or the media key if Play is ignored. If the user resumed or switched media themselves, or the state can't be read, do nothing and drop the token.
4. **If the state can't be read** (the helper breaks in a future macOS), **do nothing**. Never send a blind toggle: it would start playback the user had stopped, or launch Music.app. Optionally offer **Mute** as a separate, user-chosen behaviour. Mute uses CoreAudio `kAudioDevicePropertyMute` on the default output device (public API, no permission).

**Limits to state in the spec:**

- **Only one app is reached:** the app macOS has elected "now playing". If two sources play at once (say Spotify plus a YouTube tab), only one pauses. Commands cannot be aimed at a specific app ([adapter #43](https://github.com/ungive/mediaremote-adapter/pull/43) was closed for exactly this reason).
- **Only media that publishes Now Playing info is covered:** Music, Spotify, and browser `<video>`/`<audio>` with Media Session (Edge/Chromium verified live, Safari via `com.apple.WebKit.GPU` per the adapter docs). **Missed:** Web Audio games, call and meeting audio, sounds and notifications, apps that never register, and some players that accept the command but keep playing.
- **It depends on private behaviour Apple has already tightened once.** Perl is also formally deprecated as a bundled runtime. Treat the feature as **best-effort, off-able, and self-testing**. The adapter ships a `test` command for this.
- **No new permission prompts.** Reading state through perl/osascript needs no Automation or TCC grant (osascript here loads a framework; it sends no Apple Events). The media-key fallback uses the Accessibility grant talkr already has. Everything is local IPC, so it fits the network guarantee.
- **It ports to the other platforms, and they are better.** Windows (`GlobalSystemMediaTransportControlsSessionManager`) and Linux (MPRIS over the D-Bus session bus) both have public APIs with per-session state and explicit pause/play. They can pause *every* playing session. A `MediaPauser` seam with `pause_if_playing() -> Option<Token>` / `resume(Token)` fits all three.

## Mechanisms compared

| Mechanism | Knows if playing? | Explicit pause (not toggle)? | Reach | Permission | Self-built app can use? | Status |
|---|---|---|---|---|---|---|
| MediaRemote, in-process (`dlopen`) | **No** on 15.4+ (returns nothing) | Pause/Play commands: reported to still work on 15.4 (unverified on 26.x) | Elected now-playing app | None | Yes, but blind | State verified broken on 26.5.1 |
| MediaRemote via `/usr/bin/perl` + mediaremote-adapter | Yes (`playing`, `bundleIdentifier`, per-app `--bundle-id` read) | Yes (`send 1` = Pause, `send 0` = Play) | Elected now-playing app | None | Yes (bundle framework + script) | State verified on 26.5.1; used by VoiceInk |
| MediaRemote via `/usr/bin/osascript` JXA | Yes (`MRNowPlayingRequest.localIsPlaying`, client bundle ID) | Not shown (state only, used by `media-remote` crate and VoiceTypr) | Elected now-playing app | None | Yes (no assets) | Verified on 26.5.1 |
| Hardware Play/Pause key (`NX_KEYTYPE_PLAY` via `CGEventPost`) | No | **No** (toggle) | Whatever macOS routes media keys to; launches Music.app when nothing is registered | Accessibility (talkr already needs it) | Yes | Public-ish, long-standing |
| Per-app AppleScript (`tell application "Spotify"`) | Yes (`player state`) for Music, Spotify, VLC | Yes | Only scriptable apps; not browsers (needs "Allow JavaScript from Apple Events") | Automation prompt per target app + `com.apple.security.automation.apple-events` | Yes | Can launch the app it addresses (Hex #277) |
| Mute default output (CoreAudio `kAudioDevicePropertyMute`) | n/a | n/a (silences, doesn't pause) | Everything on that device, including talkr's own sounds | None | Yes | Fails on devices without a software mute (many USB interfaces) |
| Lower volume (`kAudioDevicePropertyVolumeScalar`) | n/a | n/a | Same as mute | None | Yes | Same device caveat |
| Core Audio process tap with `CATapMuted` (14.2+) | Partial (`kAudioProcessPropertyIsRunningOutput` per process) | n/a (mutes chosen processes) | Per-process, includes non-Now-Playing audio | System Audio Recording | Yes | Plausibly what Superwhisper "Muffle" uses (unverified) |

## Evidence

### The macOS 15.4 MediaRemote restriction and its current state

- **What broke.** From macOS 15.4, `MRMediaRemoteGetNowPlayingInfo` from a third-party process fails with `kMRMediaRemoteFrameworkErrorDomain Code=3 "Operation not permitted"`. The same report says `MRMediaRemoteSendCommand` "still work[s], which means still can pause and play music" ([LyricFever#94 issue body](https://github.com/aviwad/LyricFever/issues/94), 2025-03-22, on 15.4 beta).
- **Why.** Reverse engineering by Mx-Iris found that the 15.4 `mediaremoted` started checking client entitlements (`com.apple.mediaremote.now-playing-read-access`, `com.apple.mediaremote.full-now-playing-read-access`), and that "Apple has blocked all possible paths" short of SIP-off injection ([comment 2746155419](https://github.com/aviwad/LyricFever/issues/94#issuecomment-2746155419), [comment 2746313459](https://github.com/aviwad/LyricFever/issues/94#issuecomment-2746313459)). A commenter links the change to [CVE-2024-23297](https://github.com/aviwad/LyricFever/issues/94#issuecomment-3181834818) (a MediaRemote privacy issue). That link is unverified.
- **The workaround.** `mediaremote-adapter` loads a helper framework into `/usr/bin/perl`. The daemon admits perl because it is an Apple process, and the adapter docs show `mediaremoted` logging `bundleIdentifier = com.apple.perl5` ([README "Why this works"](https://github.com/ungive/mediaremote-adapter/blob/9e9dcbe4f05e322a35e818c256b3e960c3a74f28/README.md)). The README badge says it was last tested on macOS 27.0 (26A5425a) on 2026-09-04. On this machine `codesign -dv /usr/bin/perl` reports `Identifier=com.apple.perl` and `Platform identifier=26`, and `/usr/bin/osascript` reports `com.apple.osascript`.
- **The adapter's API.** `get` / `stream` return JSON whose mandatory keys are `bundleIdentifier`, `playing`, and `title`. `--bundle-id=ID` reads a specific app's state even when it is not the now-playing app ([PR #42](https://github.com/ungive/mediaremote-adapter/pull/42), merged 2026-11-20). `send N` sends MediaRemote command N to the **now-playing application** only. The supported commands for the live Edge session were 0 Play, 1 Pause, 2 TogglePlayPause, 3 Stop, and 24 Seek. `test` exits 0 if the adapter still works, "to … fall back to other methods … since future macOS updates may break MediaRemote access again" ([README](https://github.com/ungive/mediaremote-adapter/blob/9e9dcbe4f05e322a35e818c256b3e960c3a74f28/README.md)).
- **No targeted commands.** A PR that aimed commands by temporarily overriding the now-playing election was withdrawn. The override "changes system-wide state and can redirect commands from unrelated processes … a killed process can leave it active" ([adapter #41 discussion](https://github.com/ungive/mediaremote-adapter/issues/41), [PR #43 closed](https://github.com/ungive/mediaremote-adapter/pull/43)). Change notifications only fire for the now-playing app ([owner, #41](https://github.com/ungive/mediaremote-adapter/issues/41)).
- **Rust options.** The `media-remote` crate (MIT, 0.5.2) documents the same three routes for 15.4+: an embedded perl adapter (`NowPlayingPerl`, recommended), JXA via `osascript` (`NowPlayingJXA`, polling only), or SIP-off injection. Its in-process `send_command` calls `MRMediaRemoteSendCommand` directly ([README](https://github.com/nohackjustnoobb/media-remote/blob/17821e2105f3e8f08c38062145b70b8ac2ca5290/README.md), `src/low_level/low_level.rs`).
- **Perl deprecation risk.** Apple's Catalina release notes say: "Future versions of macOS won't include scripting language runtimes by default … it's recommended that you bundle the runtime within the app" ([macOS 10.15 release notes](https://developer.apple.com/documentation/macos-release-notes/macos-catalina-10_15-release-notes)). Python was later removed. Perl is still present on 26.5.1 (perl 5.34.1). Bundling a runtime would defeat the trick, because only Apple's binary is entitled. `osascript` has no such deprecation notice, which makes the JXA route the more durable fallback.

### Live probe (macOS 26.5.1)

All probes were read-only: no command was sent and no key was posted, so the user's playback was not touched.

- **A third-party app gets nothing.** A minimal ad-hoc-signed `.app` (bundle ID `dev.example.mrprobe`) `dlopen`ed MediaRemote. The symbols resolved, but `MRMediaRemoteGetNowPlayingApplicationIsPlaying` returned `0`, `…GetNowPlayingApplicationPID` returned `0`, and `MRMediaRemoteGetNowPlayingInfo` returned `NULL`.
- **Perl sees the video.** At the same moment, `/usr/bin/perl mediaremote-adapter.pl <framework> get` returned `bundleIdentifier: com.microsoft.edgemac`, `playing: true`, `playbackRate: 1`, with Play/Pause/Toggle/Stop/Seek enabled. Warm calls took about 20 ms.
- **osascript sees it too.** `/usr/bin/osascript -l JavaScript` with `MRNowPlayingRequest.localIsPlaying` and `localNowPlayingPlayerPath.client.bundleIdentifier` returned `{"isPlaying":true,"bundle":"com.microsoft.edgemac"}`. It took about 160 ms cold and about 35 ms warm, with no prompt.
- **Public CoreAudio fallback signal.** The CoreAudio process list (`kAudioHardwarePropertyProcessObjectList` + `kAudioProcessPropertyIsRunningOutput`, a public API) showed exactly one process with running output, `com.microsoft.edgemac.helper`. This is a usable "is any app emitting audio" hint, but it is per-process IO state, not "playing". Apps may keep output IO running while paused or silent. That was not tested here.
- **Not tested here:** sending Pause/Play (to avoid disturbing the user's playback) and the media key.

### How existing apps do it

- **Superwhisper (closed source).** Its documentation has a "Sound while recording" setting with Keep Playing, **Pause** ("Pauses, then resumes when you stop"; the default), Mute, Lower, and Muffle. Muffle "needs macOS 14.2 or later and the System Audio Recording permission" ([Essential settings](https://superwhisper.com/docs/get-started/essential-settings.md)). The mechanism is not documented. The 14.2 requirement plus the System Audio Recording permission matches Core Audio process taps (inference, unverified).
- **VoiceInk (Swift, open source).** It uses `ejbills/mediaremote-adapter` (a Swift fork whose `pause()`/`play()` also run through `/usr/bin/perl`). The flow:
  1. Stream state continuously.
  2. On start, pause only if `isPlaying == true`, after a 50 ms debounce, and record `OwnedPause{bundleID, stateRevision}`.
  3. On end, wait up to 2 s for the paused state to arrive, apply a user-set resume delay, and re-read state.
  4. Resume only if the app is still running, still the now-playing app, and still `isPlaying == false`, using the **media key**: "Some apps (e.g. Plexamp) ignore the MediaRemote `play` command but respond to the same HID key event."

  Mute is a separate option on `kAudioDevicePropertyMute` that tracks which devices *it* muted ([PlaybackController.swift](https://github.com/Beingpax/VoiceInk/blob/c7a2e2755250ba0c89309bfefcf99dc8a1c3d0af/VoiceInk/Infrastructure/SystemIntegration/Media/PlaybackController.swift), [MediaController.swift](https://github.com/Beingpax/VoiceInk/blob/c7a2e2755250ba0c89309bfefcf99dc8a1c3d0af/VoiceInk/Infrastructure/SystemIntegration/Media/MediaController.swift)). Even with these guards, a cancel within a short Dictation resumes only about 50% of the time ([VoiceInk#974](https://github.com/Beingpax/VoiceInk/issues/974), macOS 15.7).
- **Handy (Tauri/Rust, open source).** Upstream has **mute only** ("Mute while recording"). It sets CoreAudio `mute` on the default output, falls back to `osascript "set volume output muted"`, snapshots the prior mute state, and restores it ([audio.rs](https://github.com/cjpais/Handy/blob/7f9626b329e1f63fdca451a9bc82f0b74b217cc7/src-tauri/src/managers/audio.rs)). Mute fails on USB interfaces with no software mute, such as the Focusrite Scarlett ([Handy#998](https://github.com/cjpais/Handy/issues/998)). The open, unmerged PR [#1028](https://github.com/cjpais/Handy/pull/1028) adds "pause while recording":
  - **macOS:** an ObjC state probe hosted in `/usr/bin/perl` ("Direct MediaRemote state calls from Handy are entitlement-gated on newer macOS releases"), then the media key.
  - **Windows:** GSMTC.
  - **Linux:** MPRIS via `zbus`.

  A tester's Windows results there: with two sources playing in different apps, both are paused and resumed. With multiple tabs in **one** browser, only one is reached, because a browser exposes a single SMTC session. VLC and legacy WMP don't register at all.
- **VoiceTypr (Tauri/Rust, open source).** Reads state with JXA via `/usr/bin/osascript`. Pauses in layers, each verified by re-reading state: (1) in-process `media_remote::send_command(Pause)`, (2) `NX_KEYTYPE_PLAY` via `CGEventPost`, (3) mute the default output. Its source notes "a Chromium-embedded player accepted layers 1–2 with 'success' while still playing", which is why every step is verified ([controller.rs](https://github.com/moinulmoin/voicetypr/blob/f86e571df5bd5c0a4d8950095167b45185fa59d4/src-tauri/src/media/controller.rs), [plan 058](https://github.com/moinulmoin/voicetypr/blob/f86e571df5bd5c0a4d8950095167b45185fa59d4/plans/058-pause-media-during-dictation.md)). It defaults the feature to **off**.
- **Hex (Swift, open source).** Tries, in order: in-process MediaRemote (its `isPlaying` gate can never pass on 15.4+, per the probe above), per-app AppleScript for Music, iTunes, Spotify, and VLC, then the media key ([RecordingClient.swift](https://github.com/kitlangton/Hex/blob/3e300721b8784ea19ede0359d8fbcca94cfb6a04/Hex/Clients/RecordingClient.swift)). Users report that Pause doesn't work for Spotify or YouTube on 26.3 ([Hex#170](https://github.com/kitlangton/Hex/issues/170)), and that the AppleScript path launches VLC on every recording on macOS 27.0 ([Hex#277](https://github.com/kitlangton/Hex/issues/277)).
- **OpenSuperWhisper:** no media pause/mute code at `c8e6fe7`.

### Media key and its Music.app trap

- **The event.** The key is a `NSEventTypeSystemDefined` event, subtype 8, with `data1 = (16 << 16) | (0xA|0xB << 8)` (down/up), posted to `kCGHIDEventTap`. VoiceInk, Hex, and VoiceTypr use identical code (links above).
- **It only toggles, and can launch Music.** It goes to whatever macOS routes media keys to. With no registered player, the key launches Music.app ([Logitech note](https://hub.sync.logitech.com/k620/post/play-pause-and-media-control-buttons-on-macos-xGFCM9Mg9aKZJJg), [AntiMusic](https://github.com/nift4/AntiMusic): disabling `rcd` "disables media keys entirely"). Hence the rule: only send it when state reads confirm a specific player is paused or playing.
- **Permission.** Posting with `CGEventPost` needs Accessibility, as established for Cmd+V in `docs/research/hotkey-and-paste.md` (branch `research/hotkey-and-paste`).

### Public Apple APIs that do *not* solve it

- `MPNowPlayingInfoCenter` / `MPRemoteCommandCenter` (MediaPlayer) let an app *publish* its own Now Playing info and *receive* remote commands. They cannot query or command other apps ([MPRemoteCommandCenter](https://developer.apple.com/documentation/mediaplayer/mpremotecommandcenter)).
- `AVAudioInputNode.voiceProcessingOtherAudioDuckingConfiguration` (macOS 14+) ducks "other (i.e. non-voice) audio" while voice processing is on (`AVAudioIONode.h`, macOS 26.5 SDK). It is a public "Lower" option, but it turns on AEC/AGC/noise suppression on the microphone, which could change what the Model hears. Not tested.
- Core Audio taps (`AudioHardwareCreateProcessTap`, macOS 14.2; `CATapDescription.muteBehavior = CATapMuted`: "Audio is captured by the tap but no audio is sent from the process to the audio hardware", `CATapDescription.h`) can silence chosen processes. This is a per-process "mute media apps but not talkr's own sounds" option. It needs the System Audio Recording permission, which talkr will probably ask for anyway for the system-audio **Channel** of a **Recording**. Not tested.

### Windows and Linux equivalents (for the seam)

- **Windows:** `GlobalSystemMediaTransportControlsSessionManager` (Windows 10 1809+) "provides access to playback sessions throughout the system". It has `GetSessions()`, `GetCurrentSession()`, per-session playback status, and `TryPauseAsync` / `TryPlayAsync`. The documented app capability is `globalMediaControl`, which matters for packaged apps ([Microsoft Learn](https://learn.microsoft.com/en-us/uwp/api/windows.media.control.globalsystemmediatransportcontrolssessionmanager)). Field results are in Handy PR #1028 (above).
- **Linux:** MPRIS `org.mpris.MediaPlayer2.Player` on the session bus: `PlaybackStatus`, `Pause`, `Play`, for every registered player ([MPRIS spec](https://specifications.freedesktop.org/mpris-spec/latest/)). Handy PR #1028 uses `zbus`.
- **Network.** All three platforms use local IPC only (XPC/Mach, WinRT, D-Bus), so none touches the network.

## Open questions for the spec

1. **Default.** Should Pause be on by default (Superwhisper) or off (VoiceTypr, given its fragility)? Should Mute or Lower be offered as separate choices, as Superwhisper and Hex do, rather than as a silent fallback?
2. **Helper choice.** Perl + mediaremote-adapter (streaming, about 20 ms, extra bundled framework, perl deprecation risk) or JXA via osascript (no assets, about 35–160 ms per poll), or both with a fallback chain and a startup `test`? The JXA route has no verified *command* path, so pausing would use the media key or in-process `MRMediaRemoteSendCommand`.
3. **Does in-process `MRMediaRemoteSendCommand` still work on 26.x/27.x?** It was reported working on 15.4 beta, and VoiceTypr relies on it as its first layer. A short spike should confirm it, along with perl `send 1`/`send 0`, against Music, Spotify, Safari, Chrome, and Firefox (Firefox is unverified).
4. **Short Dictations.** Should talkr wait (e.g. 50–200 ms or longer) before pausing, so an accidental tap of the hotkey in Hold mode doesn't flicker playback ([Hex#239](https://github.com/kitlangton/Hex/issues/239), [VoiceInk#974](https://github.com/Beingpax/VoiceInk/issues/974))? And should resume wait for the start/stop chime and the paste to finish?
5. **Cancel from the Overlay.** It must resume exactly like finishing. Should a new Dictation starting within the resume delay take over the pending pause token (as VoiceInk does)?
6. **Two sources playing.** Accept "only the now-playing app pauses" on macOS, or add the Core Audio tap mute for the remainder (needs the System Audio Recording permission)?
7. **Failure visibility.** When the adapter `test` fails after a macOS update, should the setting show "unavailable on this macOS version" rather than silently doing nothing?
