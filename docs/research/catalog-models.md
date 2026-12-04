# Which local speech-to-text Models should the Catalog offer?

Research for [#2](https://github.com/andresousadotpt/talkr/issues/2). Feeds the decision ticket [#9](https://github.com/andresousadotpt/talkr/issues/9) (choose the v1 Catalog and inference runtime). Researched 2026-12-04.

Scope: open-weight **Models** that run fully offline on Apple Silicon (M-series), judged on speed and quality for **English** and **European Portuguese (pt-PT)**. This file does not choose the inference runtime; that is [#3](https://github.com/andresousadotpt/talkr/issues/3). It records which formats each Model ships in, so #9 can match the two.

## Answer

**Recommended v1 Catalog (shortlist)**

| # | Model | Catalog label | Role |
|---|---|---|---|
| 1 | **NVIDIA Parakeet TDT 0.6B v3** | Multilingual (25 European languages, incl. English + Portuguese) | **First-launch default** |
| 2 | **OpenAI Whisper large-v3-turbo** | Multilingual (99 languages) | Accuracy alternative for Portuguese; fallback if Parakeet's pt-PT disappoints |
| 3 | **Moondream Parakeet Ultra** | Multilingual (25 European languages) | Same size and speed as #1, lower error on both languages in third-party benchmarks; dogfood it against #1 |
| 4 | **NVIDIA Parakeet Unified EN 0.6B** *(optional)* | English-only | Most accurate English Model at this size |

**First-launch default: Parakeet TDT 0.6B v3, Q8_0 GGUF (~0.74 GB on disk; Q4_K_M ~0.49 GB).**

Why Parakeet v3:
- **One Model covers both languages, with automatic language detection.** A bilingual user never switches Models between Dictations ([NVIDIA model card](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3)).
- **It is the only first-party Model whose maker says it was trained on European Portuguese.** NVIDIA's card says: "our training data uses European Portuguese while most benchmarks use Brazilian Portuguese" ([card, Evaluation Notes](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3)).
- **It is fast on Apple Silicon.** It runs at about 72× real time on a base M4 with Metal, which is about 0.4 s for a 30-second Dictation. Whisper large-v3-turbo runs at about 15×, roughly 2 s for the same Dictation ([transcribe.cpp catalog](https://github.com/handy-computer/transcribe.cpp/tree/main/catalog)).
- **It outputs punctuation and capitalization**, and its license is permissive (CC-BY-4.0, which requires attribution).

There is no good *small* (<300 MB) Model for Portuguese. Whisper small (270 MB) has 7.65 % WER on FLEURS-pt against Parakeet v3's 4.96 %, and it is slower than Parakeet v3 on Metal. Whisper base (85 MB) has 13.9 % WER on FLEURS-pt. So the "small default" is Parakeet v3 at roughly 0.5–0.75 GB.

**The biggest caveat: no public benchmark measures these Models on pt-PT.** Every Portuguese number below comes from FLEURS `pt_br`, CoVoST, MLS or Common Voice, and those sets are mostly Brazilian Portuguese. The only real pt-PT benchmark (CAMÕES) did not test Parakeet or Whisper turbo. Its authors found that zero-shot Models do *better* on Brazilian than on European Portuguese ([CAMÕES paper](https://arxiv.org/abs/2508.19721)). Dogfooding in pt-PT must settle the default between Parakeet v3, Parakeet Ultra and Whisper turbo.

---

## Evidence

### 1. Quality: English and Portuguese

All figures are word error rate (WER, %); lower is better.

**A. transcribe.cpp catalog: FLEURS test and LibriSpeech, Q8_0 GGUF.** Measured by the transcribe.cpp maintainers on the same quantized files a Catalog would download, with 95 % confidence intervals in the source ([catalog/*.json](https://github.com/handy-computer/transcribe.cpp/tree/main/catalog)). ⚠ FLEURS Portuguese is the `pt_br` split.

| Model | Params | FLEURS en | FLEURS pt (**pt-BR**) | LibriSpeech clean |
|---|---|---|---|---|
| Parakeet TDT 0.6B v3 | 627 M | 4.83 | 4.96 | 1.94 |
| Parakeet Ultra | 627 M | 4.26 | 4.16 | 1.80 |
| Parakeet Unified EN 0.6B | 618 M | 3.99 | — (English-only) | 1.60 |
| Parakeet TDT 0.6B v2 | 618 M | 4.11 | — (English-only) | 1.69 |
| Whisper large-v3-turbo | 809 M | 4.38 | 4.17 | 2.01 |
| Whisper small | 242 M | 6.51 | 7.65 | 3.33 |
| Whisper base | 73 M | 9.88 | 13.91 | 5.12 |
| Canary 1B v2 | 980 M | 4.47 | 4.50 | 1.91 |
| Nemotron 3.5 ASR Streaming 0.6B | 638 M | 7.90 | 8.52 | 3.05 |
| Cohere Transcribe 03-2026 | 2.0 B | 5.08 | 5.18 | 1.27 |
| Qwen3-ASR 0.6B | ~0.6 B | 4.23 | 6.57 | 2.11 |
| Voxtral Mini 3B 2507 | ~3 B | 3.89 | 3.84 | 1.87 |
| Moonshine base | 62 M | 12.25 | — (no Portuguese) | 3.26 |
| Parakeet TDT-CTC 110M | 114 M | 6.11 | — (English-only) | 2.43 |

Quantization barely matters for English. For Parakeet v3, LibriSpeech WER is 1.95 at F32, 1.94 at Q8_0 and 1.98 at Q4_K_M; Whisper turbo goes 2.01 → 2.04 from F16 to Q4_K_M (same source). No Portuguese figure exists for the lower quants.

**B. Hugging Face Open ASR Leaderboard, v1.17.2 (2026-12-03).** Read from the [leaderboard Space](https://huggingface.co/spaces/hf-audio/open_asr_leaderboard). English is the average WER over its default short-form English sets. Portuguese comes from the multilingual tab, which per the [Space source](https://huggingface.co/spaces/hf-audio/open_asr_leaderboard/blob/main/app.py) draws on CoVoST, MLS and FLEURS. ⚠ All three are mostly or entirely pt-BR.

| Model | English avg WER | Portuguese WER (**mostly pt-BR**) |
|---|---|---|
| Parakeet TDT 0.6B v3 | 7.04 | 6.08 |
| Parakeet Ultra | 6.56 | 4.88 |
| Fluid Speech Pro (Parakeet v3 fine-tune) | 6.06 | 4.88 |
| Whisper large-v3-turbo | 8.75 | 4.62 |
| Whisper large-v3 | 8.24 | 4.94 |
| Canary 1B v2 | 8.43 | 6.26 |
| Voxtral Mini 3B 2507 | 8.32 | 4.90 |
| Qwen3-ASR 1.7B / 0.6B | 6.15 / 7.07 | 6.16 / 10.0 |
| Cohere Transcribe 03-2026 | 6.72 | 6.0 |
| Nemotron 3.5 ASR Streaming 0.6B | 11.09 | 8.25 |

Both sources agree on the pattern. Parakeet v3 is a little better or level on English, and Whisper turbo is a little better on (Brazilian-leaning) Portuguese. NVIDIA attributes Parakeet's Portuguese gap partly to its European Portuguese training data ([Parakeet v3 card](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3); the same note is on the [Canary 1B v2 card](https://huggingface.co/nvidia/canary-1b-v2)). On pt-PT speech, that gap may shrink or reverse. That is unverified.

**C. Model-card numbers (first-party, not quantized).** Parakeet v3: FLEURS en 4.85, FLEURS pt (`pt_br` config) 4.76, MLS pt 7.50, CoVoST pt 3.96 ([card metadata](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3/blob/main/README.md)). Canary 1B v2: FLEURS en 4.50, FLEURS pt 4.39, MLS pt 8.14, CoVoST pt 6.87 ([card metadata](https://huggingface.co/nvidia/canary-1b-v2/blob/main/README.md)). Whisper large-v3-turbo's card only says it has "minor quality degradation" against large-v3 and gives no per-language numbers ([card](https://huggingface.co/openai/whisper-large-v3-turbo)).

### 2. European Portuguese specifically

- **CAMÕES** (INESC-ID, ASRU 2025) is the first broad pt-PT ASR benchmark: 46.2 h of test audio across read speech, broadcast news, talks, conversation and interviews ([arXiv 2508.19721](https://arxiv.org/abs/2508.19721)).
  - Zero-shot, the best Model was Whisper large-v3 with WhisperX VAD (text reports 19.2 % average WER).
  - Fine-tuning Whisper large-v3 on 425 h of pt-PT brought that down to 12.5 %.
  - The paper notes zero-shot Models "tend to perform better on BP", because they saw more Brazilian data in pre-training. Parakeet, Canary and Whisper turbo were not evaluated.
- **INESC-ID's pt-PT fine-tunes are the strongest pt-PT evidence, but none can ship in v1.**
  - [`inesc-id/WhisperLv3-EP-X-CPP`](https://huggingface.co/inesc-id/WhisperLv3-EP-X-CPP) (Nov 2026) outputs capitalized, punctuated, post-Acordo pt-PT text at 12.15 % CAMÕES average WER. **However:**
    - Its repo declares **no license**.
    - It ships only as **CTranslate2**.
    - It is full large-v3 (1.55 B parameters), so it is slow.
  - [`inesc-id/WhisperLv3-EP-X`](https://huggingface.co/inesc-id/WhisperLv3-EP-X) is MIT-licensed. It outputs normalized text (lowercase, no punctuation), which is unsuitable for Dictation.
  - [`amalia-llm/CAMOES-whisper-asr`](https://huggingface.co/amalia-llm/CAMOES-whisper-asr) ships safetensors but also declares no license.
- **Nemotron 3.5 ASR Streaming 0.6B** is the only Model whose card lists **pt-PT as a target locale** ("Portuguese (pt-BR, pt-PT)"), selectable through a language prompt ([card](https://huggingface.co/nvidia/nemotron-3.5-asr-streaming-0.6b)). Its measured accuracy is clearly worse: FLEURS-pt 8.52 against Parakeet v3's 4.96, and English 7.90 against 4.83 (transcribe.cpp catalog). It is a streaming Model, and talkr transcribes after the Dictation ends, so streaming buys nothing. **Not recommended**, but worth one pt-PT dogfood trial if Parakeet misspells pt-PT forms.

### 3. Speed on Apple Silicon

**transcribe.cpp benchmarks** ([catalog/*.json](https://github.com/handy-computer/transcribe.cpp/tree/main/catalog), profile `asr-publication-v2` in [`_benchmark_profiles.json`](https://github.com/handy-computer/transcribe.cpp/blob/main/catalog/_benchmark_profiles.json)):
- Q8_0, one 35.3-second clip, 3 iterations after warm-up.
- Values are × real time (audio seconds ÷ wall seconds). "30 s Dictation" is derived as 30 ÷ that multiple.
- Base M4 measured 2026-10-22; M4 Max measured 2026-09-14.

| Model | M4, Metal | M4, CPU | M4 Max, Metal | 30 s Dictation on M4 (Metal) |
|---|---|---|---|---|
| Parakeet TDT 0.6B v3 | 71.9× | 25.5× | 206.8× | ~0.4 s |
| Parakeet Ultra | 60.5× | 23.0× | 167.5× | ~0.5 s |
| Parakeet Unified EN 0.6B | 74.6× | 24.6× | 218.8× | ~0.4 s |
| Whisper large-v3-turbo | 15.0× | 4.0× | 51.1× | ~2.0 s |
| Whisper small | 39.8× | 15.6× | 88.1× | ~0.75 s |
| Whisper base | 96.2× | 47.3× | 184.2× | ~0.3 s |
| Canary 1B v2 | 38.1× | 15.6× | 88.7× | ~0.8 s |
| Nemotron 3.5 ASR Streaming 0.6B | 45.8× | 20.6× | 132.8× | ~0.65 s |
| Cohere Transcribe 03-2026 | 28.3× | 8.3× | 72.9× | ~1.1 s |
| Qwen3-ASR 0.6B | 23.0× | 12.0× | 61.5× | ~1.3 s |
| Voxtral Mini 3B 2507 | 4.2× | 1.7× | 14.1× | ~7 s |
| Parakeet TDT-CTC 110M | 194.7× | 95.5× | 475.0× | ~0.15 s |

**A second, independent Apple data point.** Moondream measured Parakeet v3 runtimes on a MacBook Air M2 (16 GB, macOS 15), one utterance at a time ([parakeet-redux card](https://huggingface.co/moondream/parakeet-redux)):

| Runtime and weights | Speed |
|---|---|
| parakeet.cpp (ggml) q8_0, Metal | 38× |
| parakeet.cpp (ggml) q8_0, CPU | 12× |
| parakeet-mlx fp32 | 37× |
| onnx-asr int8, CPU | 33× |
| sherpa-onnx int8, CPU | 28× |

Even an M2 Air transcribes a 30-second Dictation in under a second with any of these runtimes.

### 4. Size on disk and RAM

| Model | Q8_0 GGUF | Q4_K_M GGUF | Upstream full precision |
|---|---|---|---|
| Parakeet TDT 0.6B v3 | 739.5 MB | 485.4 MB | 2.51 GB (`.nemo`, safetensors) |
| Parakeet Ultra | 740.4 MB | 486.3 MB | — |
| Parakeet Unified EN 0.6B | 731.4 MB | 477.3 MB | — |
| Whisper large-v3-turbo | 886.4 MB (whisper.cpp ggml q8_0: 874.2 MB; q5_0: 574.0 MB) | 536.1 MB | 1.62 GB (ggml f16) |
| Whisper small | 269.8 MB (whisper.cpp q8_0: 264.5 MB) | 171.6 MB | 487.6 MB (ggml f16) |

Sizes are from the Hugging Face file listings in §6 and from the transcribe.cpp catalog.

RAM:
- **NVIDIA**: Parakeet v3 needs "at least 2GB RAM for model to load" in NeMo ([card](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3)).
- **ggml runtimes**: transcribe.cpp memory-maps GGUF weights on CPU and Metal, so resident weight memory is about the file size and the OS can reclaim it ([README](https://github.com/handy-computer/transcribe.cpp#readme)).
- **whisper.cpp** lists ~852 MB of memory for small and ~3.9 GB for large at f16 ([README](https://github.com/ggml-org/whisper.cpp#memory-usage)).
- **Bottom line**: every shortlisted Model fits comfortably on an 8 GB M-series Mac.

### 5. Licenses and formats

| Model | License | Formats available (verified) |
|---|---|---|
| Parakeet TDT 0.6B v3 | CC-BY-4.0 ([card](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3)) | NeMo `.nemo`; safetensors (🤗 Transformers); **GGUF q8_0 (NVIDIA, for [NeMo-Speech.cpp](https://github.com/NVIDIA/NeMo-Speech.cpp))**; GGUF F32…Q4_K_M ([handy-computer, for transcribe.cpp](https://huggingface.co/handy-computer/parakeet-tdt-0.6b-v3-gguf)); ONNX int8 ([sherpa-onnx](https://huggingface.co/csukuangfj/sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8), [onnx-asr](https://huggingface.co/istupakov/parakeet-tdt-0.6b-v3-onnx)); Core ML ([FluidInference](https://huggingface.co/FluidInference/parakeet-tdt-0.6b-v3-coreml), for the Swift FluidAudio SDK); MLX fp32 ([mlx-community](https://huggingface.co/mlx-community/parakeet-tdt-0.6b-v3)). **Not** runnable by whisper.cpp. |
| Whisper large-v3-turbo | MIT ([card](https://huggingface.co/openai/whisper-large-v3-turbo)) | ggml `.bin` f16/q8_0/q5_0 plus Core ML encoder ([ggerganov/whisper.cpp](https://huggingface.co/ggerganov/whisper.cpp)); GGUF ([handy-computer](https://huggingface.co/handy-computer/whisper-large-v3-turbo-gguf)); safetensors |
| Parakeet Ultra | CC-BY-4.0 ([card](https://huggingface.co/moondream/parakeet-ultra)) | Moondream Photon weights; GGUF ([handy-computer](https://huggingface.co/handy-computer/parakeet-ultra-gguf)) |
| Parakeet Unified EN 0.6B | **NVIDIA Open Model License** ([card](https://huggingface.co/nvidia/parakeet-unified-en-0.6b)). Handy's catalog wrongly labels it CC-BY-4.0, so check every license against the upstream card. | NeMo; GGUF ([handy-computer](https://huggingface.co/handy-computer/parakeet-unified-en-0.6b-gguf)) |
| Nemotron 3.5 ASR Streaming 0.6B | OpenMDW-1.1, a broad grant that requires keeping notices ([license](https://openmdw.ai/license/1-1/)) | NeMo; GGUF q8_0 (NVIDIA, for NeMo-Speech.cpp); GGUF (handy-computer) |
| Canary 1B v2 | CC-BY-4.0 | NeMo, safetensors, GGUF (handy-computer). It needs the source language passed in; it has no automatic language detection ([card usage](https://huggingface.co/nvidia/canary-1b-v2)). |

**One runtime can run every Model on the shortlist.** [transcribe.cpp](https://github.com/handy-computer/transcribe.cpp) supports all of them:
- MIT license, built on ggml, Metal on by default.
- Official Rust bindings ([`bindings/rust/transcribe-cpp`](https://github.com/handy-computer/transcribe.cpp/tree/main/bindings/rust/transcribe-cpp), default feature `metal`).
- It reads one format, GGUF, for 16 Model families.
- It powers [Handy](https://github.com/cjpais/Handy), an MIT-licensed, offline Tauri + Rust dictation app with 41k stars. Handy is the closest prior art to talkr: it offers Parakeet v3 and Whisper turbo and recommends Parakeet Unified EN for English dictation.

**Runtime constraints that #3 and #9 must weigh:**
- whisper.cpp / whisper-rs cannot run Parakeet.
- NVIDIA's NeMo-Speech.cpp (Apache-2.0, ggml) runs Parakeet and Nemotron but not Whisper.
- The Core ML and MLX conversions target Swift and Python.

### 6. Canonical download sources (pin by commit, verify SHA-256)

Hashes are the Git LFS SHA-256 values reported by the Hugging Face API on 2026-12-04. The Catalog should pin the repo commit, not `main`. Hugging Face GGUF repos get re-uploaded, and Handy's pinned Whisper turbo Q8_0 hash (`b2e30cc2…`) already differs from current `main`.

| Model | Repo @ commit | File | Bytes | SHA-256 |
|---|---|---|---|---|
| Parakeet v3 (GGUF, transcribe.cpp) | `handy-computer/parakeet-tdt-0.6b-v3-gguf` @ `d8d8c32c` | `parakeet-tdt-0.6b-v3-Q8_0.gguf` | 739508576 | `5859f77944efcd8eafa23a6350731960b2b55b2203df51f319665c807d802cc7` |
| 〃 | 〃 | `parakeet-tdt-0.6b-v3-Q4_K_M.gguf` | 485425504 | `b68557be1e3c40207fd7c4bd9d63f1d3316b963f15325bfb0cc16a8bb0ffd181` |
| Parakeet v3 (GGUF, NVIDIA / NeMo-Speech.cpp) | `nvidia/parakeet-tdt-0.6b-v3` @ `541d1f99` | `parakeet-tdt-0.6b-v3.q8_0.gguf` | 713975456 | `e3880d0aaaaf2c308ea2c35016b2b895c423eb3fda924c1b463d1c19b7f4d32e` |
| Parakeet v3 (ONNX int8, sherpa-onnx) | `csukuangfj/sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8` @ `ed5d7456` | `encoder.int8.onnx` (+ `decoder.int8.onnx`, `joiner.int8.onnx`, `tokens.txt`) | 652282294 | `1afbe69c1ffdabee94755f42e4daf1d93549131a3da11356bda84fcef0f2c479` |
| Whisper large-v3-turbo (GGUF, transcribe.cpp) | `handy-computer/whisper-large-v3-turbo-gguf` @ `18ada752` | `whisper-large-v3-turbo-Q8_0.gguf` | 886381728 | `257aa7ec9121c22c167d5e2c49e3e76b4ba0e6e27ebc13074eba0a80f8190220` |
| Whisper large-v3-turbo (ggml, whisper.cpp) | `ggerganov/whisper.cpp` @ `5359861c` | `ggml-large-v3-turbo-q8_0.bin` | 874188075 | `317eb69c11673c9de1e1f0d459b253999804ec71ac4c23c17ecf5fbe24e259a1` |
| 〃 | 〃 | `ggml-large-v3-turbo-q5_0.bin` | 574041195 | `394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2` |
| Parakeet Ultra (GGUF) | `handy-computer/parakeet-ultra-gguf` @ `a1539be1` | `parakeet-ultra-Q8_0.gguf` | 740363168 | `007a59761e9258779f189df396b50d12b83bb5b79e66df4b955c230d2f2a0a59` |
| Parakeet Unified EN (GGUF) | `handy-computer/parakeet-unified-en-0.6b-gguf` @ `843b1b17` | `parakeet-unified-en-0.6b-Q8_0.gguf` | 731357568 | `4b50b6dd862bf6e346929aaf4f5eaacec003bfa3f56462d6c874b41ef2f38795` |
| Whisper small (GGUF) | `handy-computer/whisper-small-gguf` @ `4afdc794` | `whisper-small-Q8_0.gguf` | 269751136 | `9b9c8811bbcc82a7766f0fb0925614bdacb0923b2cc630daeac17108b655b860` |

Download URL pattern: `https://huggingface.co/<repo>/resolve/<full-commit>/<file>`.

The `handy-computer` GGUFs are third-party conversions. transcribe.cpp says each is "numerically verified and WER-tested against its reference implementation" ([README](https://github.com/handy-computer/transcribe.cpp#readme)). The only first-party GGUF is NVIDIA's q8_0, and it targets NeMo-Speech.cpp. Whether transcribe.cpp can load it is unverified.

### 7. Considered and not shortlisted

| Model | Why not |
|---|---|
| Canary 1B v2 | Same 25 languages as Parakeet v3 and similar accuracy (FLEURS-pt 4.50), but 1.5× the size and half the speed. It needs the language set per Dictation (no auto-detect), and it does slightly worse on the leaderboard's Portuguese (6.26 vs 6.08). |
| Nemotron 3.5 ASR Streaming 0.6B | Lists pt-PT explicitly, but its English and Portuguese error is clearly higher (FLEURS en 7.90, pt 8.52). Streaming is irrelevant to after-the-fact transcription. |
| Voxtral Mini 3B 2507 | Best Portuguese score (FLEURS-pt 3.84), but 5.0 GB at Q8_0 and ~7 s per 30-second Dictation on a base M4. Possible later as a "max accuracy" option for M-Pro/Max Macs. |
| Cohere Transcribe 03-2026 | 2 B params, 2.4 GB at Q8_0, slower, and no better than Parakeet v3 on en or pt. No automatic language detection, according to Handy's catalog capabilities. |
| Qwen3-ASR 0.6B / 1.7B | 0.6B is weak on Portuguese (FLEURS 6.57; leaderboard 10.0). 1.7B is decent but slower; no edge over Whisper turbo for pt. |
| Distil-Whisper large-v3.5 | English-only ([card](https://huggingface.co/distil-whisper/distil-large-v3.5)); Parakeet covers English better and faster. |
| Moonshine (tiny/base/streaming) | Variants exist for English, Arabic, Chinese, Japanese, Korean, Ukrainian and Vietnamese; none for Portuguese. Weakest English accuracy here (FLEURS en 7.9–18.2 % across variants) ([transcribe.cpp family table](https://github.com/handy-computer/transcribe.cpp#readme), catalog). |
| Whisper small / base | The only small multilingual options, but their pt error is 1.5–3× Parakeet v3's, and they are slower than Parakeet v3 on Metal. |
| Fluid Speech Pro (Parakeet v3 fine-tune, CC-BY-4.0, Nov 2026) | Strong leaderboard numbers (en 6.06, pt 4.88) and ships GGUF/ONNX/MLX/Core ML ([card](https://huggingface.co/FluidVoice-Labs/fluid-speech-pro)). It is weeks old, from a commercial vendor, with no transcribe.cpp verification. Watch-list. |
| TheStage AI whisper-large-v3-turbo | Strong leaderboard pt (3.62). Its Apple engines are delivered through an SDK that needs an API token, which conflicts with offline and auditable ([card](https://huggingface.co/TheStageAI/thewhisper-large-v3-turbo)). |
| INESC-ID pt-PT Whisper fine-tunes | Best pt-PT evidence, but no license on the punctuated Model and CTranslate2-only format (see §2). |
| Nemotron 3.5 Transcribe 30B-A4B, VibeVoice-ASR (8.7 B), SOV-Transcribe-1 (27 B) | Too large for a Dictation Model on a laptop. |

## Open questions for #9

1. **Is Parakeet v3's pt-PT good enough, or is Whisper turbo / Parakeet Ultra better?** No benchmark answers this. Settle it by dogfooding the same pt-PT Dictations through all three.
2. **Runtime first, then download source.** Each runtime implies a different canonical file for the same Model, so the hashes in §6 depend on the #3 decision:
   - transcribe.cpp → `handy-computer` GGUF
   - whisper.cpp → `ggerganov` ggml
   - NeMo-Speech.cpp → NVIDIA GGUF
   - sherpa-onnx → ONNX
3. **Quantization for the default:** Q8_0 (740 MB) or Q4_K_M (485 MB)? English loses almost nothing at Q4_K_M, but Portuguese at Q4_K_M is unmeasured.
4. **Is a third-party fine-tune acceptable in the Catalog?** This applies to Parakeet Ultra (Moondream), and it is unknown whether Moondream's post-training shifts Portuguese toward pt-BR.
5. **Attribution UI:** CC-BY-4.0 and OpenMDW require attribution or notice retention, so the Catalog should show each Model's license and source.
6. **pt-PT specialist later:** ask INESC-ID to license `WhisperLv3-EP-X-CPP`, and check whether it can be converted to GGUF/ggml (it is a Whisper large-v3 architecture).
