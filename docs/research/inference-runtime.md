# Which Rust inference runtime should run talkr's Models?

Research for [#3](https://github.com/andresousadotpt/talkr/issues/3), feeding the decision ticket [#9](https://github.com/andresousadotpt/talkr/issues/9). Gathered 2026-12-04 from crate metadata (crates.io API), official repos, docs, release notes and issue trackers. Terms follow `GLOSSARY.md`.

## Answer

**Use `transcribe-cpp`**, the Rust bindings to [transcribe.cpp](https://github.com/handy-computer/transcribe.cpp). It is a ggml-based C/C++ library that runs Whisper, Parakeet, Canary, Moonshine, SenseVoice, Qwen3-ASR and about ten other Model families through a single API and a single file format (GGUF). Compared with the alternatives, it is the only one that does all of these at once:

- runs Whisper **and** Parakeet (multilingual, including Portuguese) on the Apple Silicon GPU through Metal;
- includes Silero VAD for silence trimming;
- has an API for biasing the Model toward the user's terms, which maps onto the **Dictionary**;
- builds from vendored source with CMake, so the build never downloads binaries (this helps keep the privacy guarantee auditable);
- also builds for Windows and Linux (Vulkan, CUDA or CPU);
- is MIT-licensed.

It is also the runtime that [Handy](https://github.com/cjpais/Handy) uses. Handy is the closest existing analogue to talkr: an offline Tauri Dictation app with about 41k stars. In October 2026 Handy removed ONNX entirely and moved to transcribe.cpp.

**The main risk is the project's age.** transcribe.cpp was created in April 2026. It is pre-1.0 (v0.5.2), has already shipped breaking API migrations, and nearly all commits come from one maintainer. To contain that risk:

- put the runtime behind a talkr-owned seam (a `Transcriber` trait);
- pin an exact version;
- keep `whisper-rs` or `sherpa-onnx` in mind as the fallback.

**No cross-platform Rust option gives dependable Apple Neural Engine (ANE) use.** Plan on the Metal GPU instead.

## Comparison

| Option | Apple Silicon acceleration | Windows/Linux later | Model families | Build inside Tauri | Biasing (Dictionary/prompt) | VAD / silence trimming | Maintenance health | License |
|---|---|---|---|---|---|---|---|---|
| **`transcribe-cpp`** (transcribe.cpp, ggml) | Metal GPU, metallib embedded. No ANE. Parakeet v3 runs at about 180× realtime on an M4 Max with Metal, versus about 38× on CPU [1] | Vulkan, CUDA, HIP and CPU backends [2] | 16+ families: Whisper (tiny→large-v3-turbo), Parakeet (incl. TDT 0.6B v3, 25 languages), Canary, Moonshine, SenseVoice, Qwen3-ASR, Voxtral, Granite, GigaAM… [2] | Rust crate builds C++ from source with `cmake`. Needs a C++ toolchain and CMake; no prebuilt download, no env vars [3][4] | `vocabulary` (Whisper, Parakeet TDT/RNN-T, Qwen3-ASR, Granite…), `prompt` context (Whisper, Qwen3-ASR), `prefix` [5] | Built-in Silero VAD v6.2 session API (offline and streaming) [3][6] | Very active: 29 releases since June 2026, latest v0.5.2 on 2026-11-29. Pre-1.0 with breaking migrations (0.2, 0.4). Dominant single maintainer [7] | MIT |
| **`whisper-rs`** (whisper.cpp) | Metal GPU. Optional `coreml` feature runs the **encoder** on the ANE, but needs a separate `.mlmodelc` per Model generated with Python `coremltools`, and the first run is slow while the ANE compiles it [8] | Vulkan, CUDA, OpenBLAS [9] | **Whisper only** | CMake source build of a git submodule | `initial_prompt` (Whisper prompt slot) | whisper.cpp Silero VAD (`whisper_vad.rs`) [8][9] | GitHub repo **archived**; moved to Codeberg. Last release 0.16.0 (2026-03-12) pins whisper.cpp v1.8.3 (Jan 2026), while upstream is at v1.9.6 (2026-11-23) [9][10] | Unlicense (whisper.cpp: MIT) |
| **`sherpa-onnx`** (official Rust crate, ONNX Runtime) | ONNX Runtime CoreML execution provider via `provider`. Has several open CoreML bugs (crashes, failures with some Models, a macOS deployment-target crash) [11] | Yes, the broadest platform list of any option | Very wide: Whisper, NeMo transducer/CTC (Parakeet), Canary, Moonshine, SenseVoice, Paraformer, Zipformer, FireRedASR, Qwen3-ASR, Cohere, FunASR-Nano… [12] | By default `build.rs` **downloads a prebuilt native archive from GitHub releases** at build time. Override with `SHERPA_ONNX_LIB_DIR` [13]. Ships Tauri examples [14] | Hotwords only for **transducer** Models with `modified_beam_search`. "All other models don't support hotwords" (so not Whisper) [15] | Silero/ten-vad in the Rust API (`vad.rs`) [12] | Very active (v2.0.3 on 2026-11-22). The third-party `sherpa-rs` is archived [16] | Apache-2.0 |
| **`ort`** (ONNX Runtime) + own Model code | CoreML execution provider. For int8 Parakeet on macOS, **CPU-only beat CoreML** (about 3.5 vs 12 µs/sample) [17]. CoreML execution errors were also reported [18] | Yes (CUDA, DirectML, ROCm…) | Any ONNX export, but you write the preprocessing and decoding yourself | Default `download-binaries` fetches ONNX Runtime from **pyke's CDN** at build time. Otherwise you compile ONNX Runtime yourself [19] | None built in | Run Silero ONNX yourself | 2.0 still RC (`2.0.0-rc.15`) [20] | MIT OR Apache-2.0 |
| **`transcribe-rs`** (wraps `ort` + `whisper-rs`) | Inherits both: CoreML execution provider for ONNX engines, Metal for Whisper | Yes (Vulkan, CUDA, DirectML…) | Parakeet, Canary, Cohere, Moonshine, SenseVoice, GigaAM, Whisper [21] | Combines both of the above build stories | Whisper `initial_prompt` only | `vad-silero` feature [22] | Active (0.3.12). The maintainer says the ONNX paths are kept, "but they will not be used for Handy" [17] | MIT |
| **`candle`** (pure Rust) | Metal GPU. No ANE | CUDA, CPU | Whisper, Voxtral in `candle-transformers` [23] | Simplest build (pure Rust, no CMake) | Implement yourself | None; implement yourself | Hugging Face maintained, active (0.11.1) | MIT OR Apache-2.0 |
| **`mlx-rs`** (MLX) | MLX on Apple GPU | MLX supports Linux (CUDA/CPU) but **not Windows** [24] | No ASR Models shipped (only `mlx-lm`) [25] | Unofficial bindings | — | — | Active, unofficial | MIT OR Apache-2.0 |

Out of scope: [FluidAudio](https://github.com/FluidInference/FluidAudio) runs Parakeet on the ANE via Core ML, but it is a Swift library and Apple-only, so it would break the "port, not a rewrite" rule.

## Findings by criterion

### GPU and ANE acceleration on Apple Silicon

Each runtime's acceleration on Apple Silicon:

- **Metal GPU** is the acceleration path that works reliably.
  - transcribe.cpp publishes measured speeds on an M4 Max for Parakeet TDT 0.6B v3 Q8_0 [1]:
    - Metal: 60 ms for 11 s of audio (181.7× realtime);
    - CPU: 286 ms (38.5×).
  - whisper.cpp and candle also use Metal.
- **ANE** is reachable in only two ways, and neither suits talkr:
  - **whisper.cpp's Core ML encoder** [8]. It covers Whisper only, needs an extra Python-generated artifact per Model, and the first run is slow while the ANE compiles it.
  - **ONNX Runtime's CoreML execution provider.** For ONNX Models (`ort`, `sherpa-onnx`, `transcribe-rs`), the evidence is negative:
    - CPU-only was 3–7× faster than CoreML for int8 Parakeet [17];
    - parakeet-rs hit CoreML "Unable to compute the prediction" failures and its author concluded "I don't have any hope about CoreML anymore in onnx" [18];
    - sherpa-onnx has several open CoreML issues, including a crash at launch on macOS < 15 [11].

### Windows and Linux later

- Every option except `mlx-rs` builds on Windows and Linux.
- transcribe.cpp documents Vulkan for Linux and Windows (with a dedicated Windows build guide), plus CUDA and HIP [2].
- Handy already ships transcribe.cpp on macOS (Metal on arm64, CPU on x86_64), Windows (Vulkan on x86_64, static CPU on ARM) and Linux. It does this with per-target Cargo features [26]. talkr can copy that `[target.'cfg(...)'.dependencies]` pattern.

### Model families

What each option can run, judged against talkr's languages (English and pt-PT):

- **transcribe.cpp** and **sherpa-onnx** cover the families that matter for English and pt-PT:
  - **Whisper**: multilingual, including Portuguese.
  - **Parakeet TDT 0.6B v3**: 25 European languages including Portuguese. Its training data is European Portuguese. It outputs punctuation and capitalization and is CC BY 4.0 licensed [27].
  - **Canary 1B v2**.
- transcribe.cpp publishes GGUF conversions of every Model under the `handy-computer` Hugging Face org, "numerically verified and WER-tested against its reference implementation" [2]. That makes it a ready-made source for the **Catalog**.
- **`whisper-rs`** limits talkr to Whisper.

### Build complexity inside a Tauri app

How each option builds, and what it pulls from the network during the build:

- **`transcribe-cpp`**: needs CMake and a C++ toolchain on the first build. "No prebuilt download and no environment variables on the happy path", and no system zlib [3]. The `metal` feature embeds the metallib, so the app bundle stays self-contained [4].
- **`whisper-rs`**: has the same CMake story.
- **`sherpa-onnx`** and **`ort`**: by default **download native binaries at build time** (GitHub releases [13] and pyke's CDN [19] respectively). That is not runtime network use, but it weakens the "auditable" half of the privacy guarantee unless talkr builds ONNX Runtime from source.
- **`candle`**: the simplest build, but talkr would own all the model code, decoding and VAD.
- **Crash isolation**: Handy runs transcribe.cpp in a separate worker so that a native crash can be survived, with a fallback to CPU [28]. talkr may want the same.

### Biasing with vocabulary or prompts (for the Dictionary)

- **transcribe.cpp** has a uniform `RunOptions::vocabulary` [3][5]:
  - For **Whisper** the terms go into the prompt slot. The budget is 223 tokens, shared with the context prompt.
  - For **Parakeet TDT/RNN-T** the terms become phrase boosting: an Aho-Corasick automaton over token ids with a logit bonus of 3.0. The docs state that it "cannot invent speech on silence", and that with no terms, decoding is bit-exact.
  - CTC heads do not take vocabulary yet, and streaming ignores it.
  - Handy feeds its custom words through this API [29].
- **sherpa-onnx** hotwords work only for transducer Models with beam search [15].
- **whisper-rs** and **transcribe-rs** offer only the Whisper `initial_prompt`.
- **Replacements**: the replacement half of the Dictionary is plain text post-processing whichever runtime is chosen.

### VAD and silence trimming

- **transcribe.cpp** ships Silero VAD v6.2 as a Model role, with offline and streaming APIs. Its segments match Silero's reference `get_speech_timestamps` "sample for sample". Defaults are threshold 0.5, minimum silence 100 ms and padding 30 ms [6]. It also loads whisper.cpp's `ggml-silero-*.bin` files [3].
- **whisper.cpp** has the same Silero VAD [8].
- **sherpa-onnx** exposes VAD in Rust.
- **`ort`** and **`candle`** leave VAD to the app.

### Maintenance health and license

| Crate | Latest | Recent signal |
|---|---|---|
| `transcribe-cpp` | 0.5.2 (2026-11-29) | Repo created 2026-04; 2.2k stars; 21 contributors but cjpais has ~575 commits; 81 open issues [7] |
| `whisper-rs` | 0.16.0 (2026-03-12) | GitHub archived, Codeberg last commit 2026-03-14; bundled whisper.cpp is ~10 months behind [9][10] |
| `sherpa-onnx` | 2.0.3 (2026-11-22) | 16.4k stars, frequent releases, broad platform CI [12] |
| `ort` | 2.0.0-rc.15 | Widely used, 2.0 still RC [20] |
| `transcribe-rs` | 0.3.12 | ONNX + whisper-rs paths maintained; no longer used by Handy [17][21] |
| `candle` | 0.11.1 | Active, Hugging Face [23] |

All runtime licenses (MIT, Apache-2.0, Unlicense) are compatible with a public-source personal tool. Model licenses vary per Model; that is a Catalog concern.

## Open questions for the decision ticket (#9)

1. **Do we accept a pre-1.0, effectively single-maintainer core dependency?** The recommendation assumes yes, mitigated by an exact version pin and a talkr `Transcriber` seam. `sherpa-onnx` is the most credible fallback: mature, broad, Apache-2.0. Its costs are build-time binary downloads and CPU-only on Mac in practice.
2. **Which Model format does talkr accept?** Choosing transcribe.cpp means the Catalog and user-supplied URLs/files must be **transcribe.cpp GGUF**. I did not confirm whether it loads legacy whisper.cpp `ggml-*.bin` Whisper files; only the VAD file is documented as compatible.
3. **Should inference run in-process or in an isolated worker process?** Handy chose a worker so native crashes are survivable [28].
4. **Does Dictionary biasing work for the Models in the Catalog?** Vocabulary biasing works for Whisper and Parakeet TDT/RNN-T but not CTC heads, so the Catalog choice from [#2](https://github.com/andresousadotpt/talkr/issues/2) affects how far the Dictionary can reach.
5. **Is pt-PT quality acceptable?** This research cannot settle it. It needs the author's dogfooding on the shortlisted Models.

## Sources

1. transcribe.cpp, Parakeet TDT 0.6B v3 model card (M4 Max Metal/CPU table): https://github.com/handy-computer/transcribe.cpp/blob/main/docs/models/parakeet-tdt-0.6b-v3.md
2. transcribe.cpp README (families, backends, build, HF models): https://github.com/handy-computer/transcribe.cpp
3. `transcribe-cpp` Rust bindings README (install, prompting, VAD): https://github.com/handy-computer/transcribe.cpp/tree/main/bindings/rust/transcribe-cpp
4. `transcribe-cpp-sys` build.rs (CMake, `TRANSCRIBE_METAL`, `GGML_METAL_EMBED_LIBRARY`): https://github.com/handy-computer/transcribe.cpp/blob/main/bindings/rust/sys/build.rs
5. transcribe.cpp prompting doc: https://github.com/handy-computer/transcribe.cpp/blob/main/docs/prompting.md
6. transcribe.cpp VAD doc: https://github.com/handy-computer/transcribe.cpp/blob/main/docs/vad.md
7. crates.io `transcribe-cpp` (29 versions since 2026-06-09) and GitHub repo/contributors API: https://crates.io/crates/transcribe-cpp · https://github.com/handy-computer/transcribe.cpp/graphs/contributors · migration guides `docs/migrating-to-0.2.md`, `docs/migrating-to-0.4.md`
8. whisper.cpp README (Metal, Core ML/ANE encoder, VAD): https://github.com/ggml-org/whisper.cpp
9. whisper-rs on Codeberg (features `coreml`/`metal`/`vulkan`/`openblas`, `whisper_vad.rs`, submodule at whisper.cpp v1.8.3): https://codeberg.org/tazz4843/whisper-rs
10. whisper-rs archived GitHub repo: https://github.com/tazz4843/whisper-rs · whisper.cpp releases: https://github.com/ggml-org/whisper.cpp/releases
11. sherpa-onnx CoreML issues: [#1448](https://github.com/k2-fsa/sherpa-onnx/issues/1448), [#1449](https://github.com/k2-fsa/sherpa-onnx/issues/1449), [#3099](https://github.com/k2-fsa/sherpa-onnx/issues/3099), [#3840](https://github.com/k2-fsa/sherpa-onnx/issues/3840)
12. sherpa-onnx Rust API source (`offline_asr.rs` model configs, `vad.rs`): https://github.com/k2-fsa/sherpa-onnx/tree/master/sherpa-onnx/rust/sherpa-onnx/src
13. sherpa-onnx Rust crate README and `sherpa-onnx-sys/build.rs` (auto-download, `SHERPA_ONNX_LIB_DIR`): https://github.com/k2-fsa/sherpa-onnx/tree/master/sherpa-onnx/rust
14. sherpa-onnx Tauri examples: https://github.com/k2-fsa/sherpa-onnx/tree/master/tauri-examples
15. sherpa-onnx hotwords docs: https://k2-fsa.github.io/sherpa/onnx/hotwords/index.html
16. sherpa-rs (archived): https://github.com/thewh1teagle/sherpa-rs
17. transcribe-rs issue #86, "CPU-only beats CoreML Auto for int8 Parakeet on macOS": https://github.com/cjpais/transcribe-rs/issues/86
18. parakeet-rs issue #3, "coreml issue tracking": https://github.com/altunenes/parakeet-rs/issues/3 (links microsoft/onnxruntime#26355, pykeio/ort#468)
19. ort Cargo features doc (`download-binaries` from pyke's CDN): https://github.com/pykeio/ort/blob/main/docs/content/setup/cargo-features.mdx
20. crates.io `ort` (max version 2.0.0-rc.15, no stable 2.x): https://crates.io/crates/ort
21. transcribe-rs README: https://github.com/cjpais/transcribe-rs
22. transcribe-rs Cargo.toml (`vad-silero`, `ort-coreml`, `whisper-metal`): https://github.com/cjpais/transcribe-rs/blob/main/Cargo.toml
23. candle-transformers models (`whisper`, `voxtral`): https://github.com/huggingface/candle/tree/main/candle-transformers/src/models
24. MLX README (macOS, Linux CUDA/CPU): https://github.com/ml-explore/mlx
25. mlx-rs repo: https://github.com/oxiglade/mlx-rs
26. Handy `src-tauri/Cargo.toml` (per-target `transcribe-cpp` features): https://github.com/cjpais/Handy/blob/main/src-tauri/Cargo.toml
27. NVIDIA Parakeet TDT 0.6B v3 model card: https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3
28. Handy PR #2208, "isolate transcribe.cpp backend in own worker": https://github.com/cjpais/Handy/pull/2208
29. Handy v0.10.0 release notes (ONNX removed in #2277/#2279, transcribe.cpp VAD #2267, vocabulary API #2284): https://github.com/cjpais/Handy/releases/tag/v0.10.0
