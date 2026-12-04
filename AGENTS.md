# AGENTS.md

## Agent skills

### Issue tracker

Issues live in GitHub Issues for andresousadotpt/talkr, managed with the `gh` CLI. See `docs/agents/issue-tracker.md`.

### Triage labels

Uses the five default triage labels (`needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`). See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: one `GLOSSARY.md` and `docs/adr/` at the repo root. See `docs/agents/domain.md`.

Any talkr-specific name you use with the user (a platform interface, a component, a Crate, a Rust or third-party concept) must be in `GLOSSARY.md`. If it isn't, add it with a one- or two-sentence definition before relying on it. Code and third-party terms get a reference URL.

### Asking the user to decide

The user is not a Rust expert. When you put a decision to them, give the context needed to decide with data: the options that exist today (e.g. the current crate list when asking which crate owns something), what each choice changes, and plain-language meaning of any technical term. Brief, but never so short that they have to ask what the question means.

## Architecture

Before adding OS- or Runtime-specific code, read `docs/adr/0002-platform-interfaces.md` for the list and `docs/adr/0003-workspace-crates.md` for which crate it goes in. **Platform interface** is defined in `GLOSSARY.md`.

## Checks

Run `scripts/setup.sh` once per clone: it checks the README's prerequisites and turns on the pre-commit hook. The hook runs `scripts/check.sh`, which fixes formatting and safe lint issues, then checks; commit the fixes it stages. Never skip it with `--no-verify`. The full baseline is in `docs/adr/0004-lint-baseline.md` and `docs/adr/0006-supply-chain-and-ci-hardening.md`.

Never add an `unsafe` block, a CI secret or a `pull_request_target`/`workflow_run` trigger on your own: stop and put it to the user with the "Why unsafe" note from `CODING_STANDARDS.md` (or the equivalent for the other two).
