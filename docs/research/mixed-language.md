# Can talkr transcribe a Dictation that switches between English and Portuguese?

Research for [#18](https://github.com/andresousadotpt/talkr/issues/18), under the map [#1](https://github.com/andresousadotpt/talkr/issues/1). It follows the decision in [#9](https://github.com/andresousadotpt/talkr/issues/9): no language setting, and Parakeet Ultra as the default **Active Model**, run by `transcribe-cpp`. Gathered 2026-12-04 from model cards, papers, transcribe.cpp source at [`f88d1ce`](https://github.com/handy-computer/transcribe.cpp/tree/f88d1ce661eca0d85a7dfb80be8a6c9edb63375f), Handy source at [`7f9626b`](https://github.com/cjpais/Handy/tree/7f9626b329e1f63fdca451a9bc82f0b74b217cc7), and GitHub issues. Terms follow `GLOSSARY.md`.

## Answer

**Partly, and only with the Parakeet Models. Transcribe each Dictation in one pass with Parakeet Ultra, and do not split it by VAD for language's sake.** Then say honestly in the spec that mixing languages is best effort.

- **Parakeet v3 and Parakeet Ultra are the only Catalog Models whose design allows two languages in one output.** They have no language token. A single SentencePiece vocabulary covers all 25 languages, so nothing locks a run to one language. NVIDIA says its unified tokenizer "enables natural code-switching" because its training data mixes languages inside utterances. **Nobody has published a code-switching measurement** for either Model, for English–Portuguese or any other pair.
- **Their known failure is the reverse of what we want.** On short or ambiguous stretches with little context, Parakeet picks the wrong language and writes the sounds phonetically as words of that language. Users report Spanish coming out as English look-alike words, French "translated" into English, and short English phrases coming out in another language. The more context before a switch, the better it does (measured by a Handy user, below).
- **Whisper large-v3-turbo, as transcribe.cpp runs it, cannot do it.** transcribe.cpp detects **one language per run**, from the first 30 s window, and forces that language token on every later window. Speech in the other language then comes out mistranscribed or *translated* into the detected language.
- **Transcribing each VAD speech segment separately helps only Whisper, and costs a lot.** Each segment gets its own language, and transcribe.cpp's batch API already detects the language per utterance. But each Whisper segment pays a full 30 s encoder pass (~1 s on a base M4), loses the previous text as context, and relies on language detection over a few seconds of audio, which is unreliable. **For Parakeet, splitting only removes context** and makes the wrong-language failure more likely.
- **The honest limit.** No approach available to talkr reliably handles:
  - a switch **mid-sentence**;
  - a **single word or short phrase** of the other language;
  - a switch with **no pause** before it.

  Whisper's per-run language token cannot express two languages. VAD cannot cut where there is no pause. Language detection needs at least 0.5 s of audio and is unreliable on short clips. Parakeet guesses from context it may not have. The best case is a switch **between sentences**, after a pause, with several seconds in each language. Even that is unmeasured for English ↔ Portuguese.

Suggested wording for the spec: *"talkr detects the language by itself. If you switch between English and Portuguese, talkr tries to write each part in the language you spoke it in. This works best when you switch between sentences. A word or short phrase in the other language may come out wrong or spelled as the surrounding language."*

## 1. Parakeet v3 and Parakeet Ultra

**How they pick a language.** There is no language input at all. The model card says the model "automatically detects the language of the audio and transcribes it without requiring additional prompting" ([card](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3)). In transcribe.cpp, v3 has no prompt table, and `transcribe_detected_language` returns an empty string for families "without an LID head or language tags" ([`transcribe.h`](https://github.com/handy-computer/transcribe.cpp/blob/f88d1ce661eca0d85a7dfb80be8a6c9edb63375f/include/transcribe.h#L2563-L2581)). So talkr cannot ask Parakeet which language it heard. A NeMo discussion confirms "the exported encoder/decoder/joint accept only acoustic and decoder-state tensors", and that no workaround exists to force a language ([NVIDIA-NeMo/Speech#14620](https://github.com/NVIDIA-NeMo/Speech/discussions/14620)). Handy says the same: "Parakeet v3 does not accept a language hint" ([Handy#2584](https://github.com/cjpais/Handy/issues/2584), referring to [#679](https://github.com/cjpais/Handy/issues/679)).

**Why code-switching can work at all.** The NVIDIA report on Canary-1B-v2 and Parakeet-TDT-0.6B-v3 trained one tokenizer for all 25 languages. Its stated reason: "a unified tokenizer enables natural code-switching functionality, which is essential given that Granary data … contains multilingual content where words from different languages appear within single-language datasets" ([arXiv 2509.14128, §4.1](https://arxiv.org/abs/2509.14128)). Parakeet v3 was "trained exclusively on the ASR subset of the Canary-1B-v2 training set (∼660,000 hours across the same 25 languages)" (§3). The report contains **no code-switching evaluation**; its multilingual tables are per-language FLEURS, MLS and CoVoST.

Parakeet Ultra is "post-trained … without changing its architecture, tokenizer or frontend" ([transcribe.cpp doc](https://github.com/handy-computer/transcribe.cpp/blob/f88d1ce661eca0d85a7dfb80be8a6c9edb63375f/docs/models/parakeet-ultra.md)). Moondream's [card](https://huggingface.co/moondream/parakeet-ultra) has no code-switching or language-ID material either. Its evaluations are English Open ASR sets, per-language FLEURS (Portuguese 4.65 → 3.96 WER), noise and long-form.

**Evidence of behaviour on mixed or ambiguous input** (all third-party, none English–Portuguese):

- **Context decides the language.** A Handy user measured one 128.7 s Spanish recording with Parakeet v3 Q8 GGUF under transcribe.cpp ([Handy#2584](https://github.com/cjpais/Handy/issues/2584)). It was deterministic: 5/5 runs gave identical output. Moving only the start of the chunk gave:

  | Speech before the chunk start | Output |
  |---|---|
  | ~26 s | no English |
  | ~1.4 s | two English islands |
  | 0 s | the chunk head in English, Spanish function words "transliterated" into English ones |

  "Later in the same file it recovered Spanish on its own." So **Parakeet is not locked to one language per run**: it switches inside a run, for better or worse. A newer transcribe.cpp build reduced the English words inside the Spanish span from ~16 to 4, but did not remove them.
- **Short phrases.** "When I said 'What time is it?' very quickly, it transcribed it in another language. But when I first said 'This is my text' clearly and then repeated … it transcribed everything correctly" ([NeMo#14620](https://github.com/NVIDIA-NeMo/Speech/discussions/14620)).
- **A commercial macOS dictation app** that ships Parakeet v3 reports from a 10-language, ~1,700-transcription benchmark: "on short or ambiguous audio the model switches languages per-utterance", including German coming out in Greek script. Every post-hoc masking approach they tried damaged "clean speech or code-switching" (same thread). Their methodology is unpublished.
- **French "translated" to English** by Parakeet v3 ([Handy#679](https://github.com/cjpais/Handy/issues/679)).

**What this means for English ↔ Portuguese.** Both use the Latin script. Script-based filtering therefore cannot catch a wrong-language stretch, and the failure looks like plausible words in the other language. The risk is highest for a short English phrase inside Portuguese speech, or the reverse, at the start of a Dictation or right after a pause. That is unmeasured for this pair.

**Long Dictations.** Parakeet v3 in transcribe.cpp encodes the whole input in one pass (no length limit, [input-limits.md](https://github.com/handy-computer/transcribe.cpp/blob/f88d1ce661eca0d85a7dfb80be8a6c9edb63375f/docs/input-limits.md)). Parakeet Ultra does the same up to 30 s. Beyond that it cuts at pauses into segments of at most 30 s, and "each segment is transcribed independently" ([parakeet-ultra.md](https://github.com/handy-computer/transcribe.cpp/blob/f88d1ce661eca0d85a7dfb80be8a6c9edb63375f/docs/models/parakeet-ultra.md)). So in a Dictation over 30 s, Ultra already has the context loss described in Handy#2584, at its own segment starts.

## 2. Whisper large-v3-turbo

**transcribe.cpp detects the language once per run.** In the long-form path the comment reads "Language detection: once, first chunk, only if no hint". The detected token then prefixes the decoder for every later 30 s window ([`whisper/model.cpp` L1764](https://github.com/handy-computer/transcribe.cpp/blob/f88d1ce661eca0d85a7dfb80be8a6c9edb63375f/src/arch/whisper/model.cpp#L1764-L1817)). This matches OpenAI's reference: "Detecting language using up to the first 30 seconds" ([`transcribe.py`](https://github.com/openai/whisper/blob/main/whisper/transcribe.py)). So the ticket's premise (one language per 30 s window) is too generous: talkr would get **one language per Dictation**.

**What happens to the other language.** A Whisper language token "only represents one language". With mixed Mandarin–English speech, a common error was that "the model outputs monolingual translation for code-switched utterances … especially … English to Mandarin translation, as the model was only trained to perform X→En translation" ([Peng et al. 2023, §4](https://arxiv.org/abs/2305.11095)). The same paper shows that the *transcribe* task with language token X on English audio is an effective En→X translator (§5). This is how a Dictation detected as Portuguese can turn its English part into Portuguese. Measured on SEAME, letting Whisper Large detect the language instead of forcing `<|en|>` raised English WER from 33.8 to 85.5 (Table 3).

Handy users see this with real Dictations. One user with English and Portuguese configured, speaking English, got Portuguese output ("Translated: Yes"). Handy's maintainer concluded that "the translation that you're seeing is largely an artifact of the model doing that itself. And that is not something that can be turned off" ([Handy#2405](https://github.com/cjpais/Handy/issues/2405); Canary and Whisper were tested). Turbo was fine-tuned on "transcription data … excluding translation data" ([openai/whisper#2363](https://github.com/openai/whisper/discussions/2363)). That removes the explicit translate task. It does not show that turbo stops "translating" under a wrong language token; that is unmeasured.

**Measured code-switching accuracy (closest available).** CS-FLEURS ([arXiv 2509.14161](https://arxiv.org/abs/2509.14161)) includes a **read-speech Portuguese–English** pair (Portuguese sentences with English words embedded; Portuguese Code-Mixing Index 37.2, among the highest). It also includes 13 other X–English pairs. Whisper **large-v3** (not turbo) results, as read from Figure 2 and Table 8:

| Test set | CER |
|---|---|
| Monolingual FLEURS | 8.44 |
| Code-switched READ set | 19.83 |
| Same-script pairs, including Portuguese–English | 7.32 |
| Distinct-script pairs | 32.33 |

No per-pair number is published. No Parakeet results are given. FLEURS Portuguese is Brazilian.

**Other prompt tricks are out of reach.** Peng et al. improved code-switched ASR by putting **two** language tokens in the prompt (`<|zh|><|en|>`, 19 % relative gain on SEAME). transcribe.cpp's `language` is a single code ([`transcribe_run_params`](https://github.com/handy-computer/transcribe.cpp/blob/f88d1ce661eca0d85a7dfb80be8a6c9edb63375f/include/transcribe.h#L1179-L1187)), so talkr cannot do this without patching the runtime.

## 3. Transcribing each VAD speech segment separately

**What the runtime offers.**
- transcribe.cpp's Silero VAD returns speech segments `[start_sample, end_sample)`. The defaults are min speech 250 ms, min silence 100 ms and pad 30 ms ([vad.md](https://github.com/handy-computer/transcribe.cpp/blob/f88d1ce661eca0d85a7dfb80be8a6c9edb63375f/docs/vad.md)).
- **Whisper:** `transcribe_run_batch` with no language hint runs language detection **per utterance** for short-form (≤ 30 s) inputs ([`whisper/model.cpp` L2901](https://github.com/handy-computer/transcribe.cpp/blob/f88d1ce661eca0d85a7dfb80be8a6c9edb63375f/src/arch/whisper/model.cpp#L2901-L2944)). The result is read back with `transcribe_batch_detected_language(i)`. A hint, if given, applies to the whole batch: "v1 applies one params … to the whole batch" ([`transcribe.h` L1773](https://github.com/handy-computer/transcribe.cpp/blob/f88d1ce661eca0d85a7dfb80be8a6c9edb63375f/include/transcribe.h#L1773)).
- **A separate language-ID Model** ships in the transcribe.cpp catalog: VoxLingua107 ECAPA-TDNN, 27 MB at Q8_0 ([langid.md](https://github.com/handy-computer/transcribe.cpp/blob/f88d1ce661eca0d85a7dfb80be8a6c9edb63375f/docs/langid.md), [model page](https://github.com/handy-computer/transcribe.cpp/blob/f88d1ce661eca0d85a7dfb80be8a6c9edb63375f/docs/models/lang-id-voxlingua107-ecapa.md)). It can be restricted to `{en, pt}`. It rejects audio under 500 ms. Its accuracy is 85–86 % top-1, open-set over 107 labels, on the first 5 s of FLEURS clips. Two-way en/pt accuracy on short segments is unmeasured. Its output could be passed as a per-segment hint to Whisper. It cannot steer Parakeet.

**What it costs.**

| | Whisper turbo | Parakeet v3 / Ultra |
|---|---|---|
| Per-segment language | Yes, its own detection or a LangID hint | Nothing to gain: it has no per-run language state to reset |
| Compute per extra segment | Every input is padded to a 30 s window, so encode costs the same for 11 s as for 35 s: ~0.95 s on a base M4 (Metal, Q8_0); ~0.25 s on an M4 Max. A 30 s Dictation in 5 segments ≈ 5 encoder passes instead of 1 | Encode scales with audio length (~0.11 s for 11 s on a base M4), so splitting adds little compute |
| Context lost | The previous text, which Whisper otherwise feeds forward across windows; each segment also decides its language from a few seconds of audio | The acoustic and linguistic context Parakeet uses to pick the language. Handy#2584 shows that 0–1.4 s of lead-in produces wrong-language text |
| Net | More right-language segments for switches between sentences, at roughly N× the encoder time; worse punctuation and casing across joins | **Worse**: more wrong-language errors |

Speed numbers are from the transcribe.cpp catalog ([whisper-large-v3-turbo.json](https://github.com/handy-computer/transcribe.cpp/blob/f88d1ce661eca0d85a7dfb80be8a6c9edb63375f/catalog/whisper-large-v3-turbo.json), [parakeet-ultra.json](https://github.com/handy-computer/transcribe.cpp/blob/f88d1ce661eca0d85a7dfb80be8a6c9edb63375f/catalog/parakeet-ultra.json)). On a base M4, the 11 s `jfk` sample has these encode times:

| Model | Encode |
|---|---|
| Whisper turbo | 969 ms |
| Parakeet Ultra | 111 ms |

For 35 s, the totals are:

| Model | Total |
|---|---|
| Whisper turbo | 2.35 s |
| Parakeet Ultra | 0.58 s |

**Short-segment language detection is the weak point either way.** Detection on short clips is unreliable:

- Handy's maintainer, after testing Whisper and the ECAPA detector, found language detection on short clips "kind of a crapshoot". One user's English came out as Romanian at 97 % detector confidence ([Handy#2405](https://github.com/cjpais/Handy/issues/2405)).
- Peng et al. found Whisper's own language ID badly wrong on accented code-switched speech (SEAME).

A bilingual user speaking English with a Portuguese accent, or the reverse, is exactly that case.

**What Handy, the closest analogue, does.** One language per transcription. For Models that can't detect the language themselves, Handy's detector picks between the user's configured spoken languages from "the first window of speech", and every run of that transcription uses the result ([`transcription.rs` L1118–1160](https://github.com/cjpais/Handy/blob/7f9626b329e1f63fdca451a9bc82f0b74b217cc7/src-tauri/src/managers/transcription.rs#L1118-L1160)). Handy's code notes that "models tag a whole run with one language, and mixed Mandarin/English speech is often tagged English" ([`chinese_script.rs`](https://github.com/cjpais/Handy/blob/7f9626b329e1f63fdca451a9bc82f0b74b217cc7/src-tauri/src/chinese_script.rs#L7-L11)). Handy makes no per-segment language attempt.

## 4. What no approach can handle

| Case | Why it fails | Evidence |
|---|---|---|
| Switch mid-sentence, with no pause | VAD needs ≥ 100 ms of silence to cut. A Whisper run has one language token. Parakeet must guess with little context | transcribe.cpp VAD defaults; Peng et al. §4 |
| One word or a short phrase in the other language | Too short for language detection (ECAPA rejects < 0.5 s). Parakeet may spell it as the surrounding language | langid.md; Handy#2584; NeMo#14620 |
| Short Dictation in a different language from the user's habit (e.g. a 1 s English reply) | Parakeet has no context. Whisper's detection is unreliable on short audio | NeMo#14620 ("What time is it?"); Handy#2405 |
| Telling pt-PT from pt-BR | No language label for the variant in any Catalog Model. Parakeet's training data is European Portuguese, but the output variant is not controllable | [Parakeet v3 card](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3) |
| Choosing the language per part with Parakeet | No language input exists, so talkr cannot fix a wrong guess even when it knows the right language | NeMo#14620 |

## Open questions for the spec

1. **How strong is the promise?** The Answer proposes "best effort, works best between sentences". Is that acceptable, or should mixed-language Dictation be called out as unsupported in v1?
2. **Measure before promising.** Should a small English ↔ Portuguese check run before release? It would use the author's own pt-PT recordings plus the CS-FLEURS Portuguese–English read set (CC BY-NC, internal testing only, and Brazilian speakers), run through Parakeet Ultra, Parakeet v3 and Whisper turbo. #9 ruled out benchmarking Models in general; this is a one-off quality check of the default.
3. **Is Whisper turbo ever the right Active Model for a bilingual user?** As transcribe.cpp runs it, it is worse than Parakeet for mixed Dictations. Should its Catalog label say "one language per Dictation"?
4. **No per-segment pipeline in v1?** This research recommends no VAD-split-per-language pipeline. If it is wanted later, it should be Whisper-only, gated on segments of at least a few seconds, and with the latency cost accepted.
5. **Long Dictations on Parakeet Ultra** are cut at pauses into independent ≤ 30 s segments by the Model itself. Does the spec need to say anything about Dictations over 30 s, or is that rare enough to ignore?
