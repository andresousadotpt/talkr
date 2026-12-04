# AGENTS.md

## Agent skills

### Issue tracker

Issues live in GitHub Issues for andresousadotpt/talkr, managed with the `gh` CLI. See `docs/agents/issue-tracker.md`.

### Triage labels

Uses the five default triage labels (`needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`). See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: one `GLOSSARY.md` and `docs/adr/` at the repo root. See `docs/agents/domain.md`.

## Architecture

Before adding OS- or Runtime-specific code, read `docs/adr/0002-seams.md` for the list and `docs/adr/0003-workspace-crate-per-seam.md` for which crate it goes in. **Seam** is defined in `GLOSSARY.md`.
