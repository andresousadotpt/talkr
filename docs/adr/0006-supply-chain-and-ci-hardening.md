# Treat dependencies and CI as part of the privacy boundary

Speech never leaving the machine depends on every library talkr ships and every workflow that builds it, and the 2025–26 attacks (the Shai-Hulud npm worm, the `tj-actions` tag rewrite, the Nx `pull_request_target` compromise, credential theft pushing workflow files) all came through those. So each install, action and workflow is pinned and checked, and no fork pull request can ever reach a secret. Research: `docs/research/js-tooling-supply-chain.md`, `docs/research/github-actions-security.md`.

## Dependencies

- **Rust:** `deny.toml` turns on all four `cargo-deny` checks. `[bans]`: HTTP crates only through `talkr-download`; `tauri-plugin-updater`, `tauri-plugin-http` and telemetry crates (e.g. `sentry`) banned. `[licenses]`: a permissive allowlist (MIT, Apache-2.0, BSD-2/3-Clause, ISC, Zlib, Unicode-3.0); anything else is a deliberate edit. `[advisories]`: RustSec. `[sources]`: crates.io only.
- **JavaScript:** **pnpm** 12, its version pinned in `package.json` and installed through `corepack`. `pnpm-workspace.yaml` sets `minimumReleaseAge: 10080` (a release must be 7 days old), `trustPolicy: no-downgrade` (fail if a release has weaker publisher proof than earlier ones, the sign of a hijacked account), and an empty build-script allowlist (an unreviewed install script fails the install). The lockfile is committed; CI runs `pnpm install --frozen-lockfile`.
- **Dependabot** opens weekly PRs for Cargo, pnpm and GitHub Actions with a 7-day cooldown.
- **Developer tools** (`prek`, `cargo-deny`, `zizmor`, `actionlint`, `betterleaks`) are pinned to exact versions in the README's prerequisites; Rust tools install with `cargo install --locked`, others as verified release binaries. None comes through npm or Python.

## Workflow files

- Triggers only `push`, `pull_request` and `schedule`. Never `pull_request_target` or `workflow_run`: they run with secrets and a write token on code from a fork.
- `permissions: {}` at the top; `contents: read` per job.
- Every action pinned to a full commit SHA; `persist-credentials: false` on every checkout.
- No `${{ github.event.* }}` inside `run:`; pass it through `env:`.
- The Model cache is keyed on the Model's SHA-256, and the hash is re-checked after each restore. Fork PRs can't write `main`'s cache, but this guards it anyway.
- The throwaway signing certificate and keychain live only under `$RUNNER_TEMP`.
- CI holds no secrets in v1. A future publish job is a separate workflow started only by a version tag, behind a GitHub environment with the owner as required reviewer, using environment-only secrets and restoring no cache.
- **OpenSSF Scorecard** runs weekly on `main` in its own workflow, for information only. It will mark down "code review" and "branch protection" because the owner commits straight to `main`; that is accepted.

Repo and account settings that back these rules are in `docs/repo-settings.md`.

## Considered Options

- **npm:** npm 12 blocks install scripts too, but skips unreviewed ones quietly instead of failing, has its release cooldown off by default and no trust-downgrade check. **Bun** still runs scripts for a built-in list of popular packages.
- **Actions pinned by tag (`@v4`):** a tag can be moved to malicious code; a SHA can't.
- **CODEOWNERS on `.github/`:** the only owner would approve themself. **Path-based push rules:** only in paid private repos.
- **Requiring PRs on `main`:** the owner commits straight to `main`; the ruleset blocks force-push and deletion instead.

## Consequences

- A new dependency release waits at least 7 days before it can be installed, urgent fixes included.
- Adding a secret to CI is an ADR-worthy change and must go through an environment.
