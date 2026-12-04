# GitHub Actions security for a public repo, secret hygiene, and workflow-file hijack

Research for talkr's planned CI: one workflow on `macos-15`, triggered on `push` and `pull_request`, running Rust fmt/clippy/test, cargo-deny, pnpm + Biome + tsc + Vitest, a privacy check that downloads a ~0.7 GB Model from Hugging Face and caches it with `actions/cache`, and a signed `.app` build using a throwaway self-signed certificate made inside the job. Dependabot (cargo, npm, github-actions, 7-day cooldown) opens PRs. No secrets and no publish job in v1. Researched 2026-12-04.

**Method.** Claims come from GitHub Docs, the GitHub changelog and blog, GitHub Security Lab, GitHub Security Advisories, CISA alerts, the zizmor / actionlint / OpenSSF Scorecard docs, and the GitHub and crates.io APIs (release versions and assets read 2026-12-04). Incident write-ups by security vendors are used only where no first-party source exists and are labelled. Items marked **[inference]** are my reading, not a source's statement. Items marked **[unverified]** could not be confirmed against a primary source.

---

## 1. What a workflow can see, by trigger

| Trigger | Code that runs | Secrets | `GITHUB_TOKEN` | Cache |
|---|---|---|---|---|
| `pull_request` from a fork | The PR's merge commit (attacker-controlled) | **None** ("secrets are not passed to the runner when a workflow is triggered from a forked repository") | **Read-only** | Reads base-branch caches; writes only to `refs/pull/N/merge` scope |
| `pull_request` from Dependabot | Dependabot's branch | **Only Dependabot secrets**, never Actions secrets | **Read-only** | Same as fork PRs |
| `pull_request_target` | Workflow file from the **default branch** (since 2025-12-08), but runs privileged | **Yes** | Read/write by default | Read-only on default-branch cache since 2026-06-26 |
| `workflow_run` | Default branch workflow, triggered by another run | **Yes**, "even if the previous workflow was not" | Write | Read-only for fork-PR cascades since 2026-06-26 |
| `push` (by you) | Your commit | Yes | Whatever `permissions:` grants | Read/write its own branch scope; `push` to `main` writes the default-branch scope |

Sources:
- Fork `pull_request`: no secrets, read-only token; Dependabot PRs "are treated as though they are from a forked repository"; `workflow_run` "is able to access secrets and write tokens, even if the previous workflow was not": <https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows>.
- Dependabot: "By default, GitHub Actions workflows triggered by Dependabot get a `GITHUB_TOKEN` with read-only permissions" and "the only secrets available to the workflow are Dependabot secrets"; applies to `push`, `pull_request`, `pull_request_review`, `pull_request_review_comment`; a manual re-run "will run with the same privileges as before even if the user who initiated the rerun has different privileges": <https://docs.github.com/en/code-security/reference/supply-chain-security/troubleshoot-dependabot/dependabot-on-actions>.
- `pull_request_target` and `workflow_run` are privileged ("write permission to the target repository and access to repository secrets"); the "pwn request" is checking out and building PR code inside them; safe pattern is unprivileged `pull_request` + artifacts + privileged `workflow_run`, and "Artifacts resulting from untrusted PR data are themselves untrusted": GitHub Security Lab, <https://securitylab.github.com/resources/github-actions-preventing-pwn-requests/>.
- `pull_request_target` takes the workflow file and checkout commit from the default branch since 2025-12-08 (closing the "old vulnerable workflow on a stale base branch" hole): <https://github.blog/changelog/2025-11-07-actions-pull_request_target-and-environment-branch-protections-changes/>.

### 2026 platform changes that matter

- **`actions/checkout` v7 refuses pwn-request checkouts.** It "refuses to fetch fork pull request code in `pull_request_target` and `workflow_run` workflows"; opt-out is `allow-unsafe-pr-checkout: true`. Backported to all supported majors except v1 on 2026-07-20. Same-repo PRs and `pull_request` are unaffected. <https://github.blog/changelog/2026-06-18-safer-pull_request_target-defaults-for-github-actions-checkout/>. Latest is v7.0.1 (2026-07-20, GitHub API).
- **`pull_request_target` blocked by default in public repos from 2026-12-02** (i.e. now in force), unless an Actions event policy explicitly allows it. <https://github.blog/changelog/2026-11-02-pull_request_target-blocked-by-default-december-2/>.
- **Workflow execution protections** (public preview since 2026-06-18): rulesets-based **actor rules** (who can trigger workflows) and **event rules** (which triggers are allowed), with an Evaluate mode. Settings > Actions > Policies. The docs cover repositories but do not say whether personal-account repos get it **[unverified for talkr]**. <https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/actions-policies/workflow-execution-protections>, <https://docs.github.com/en/actions/how-tos/administer/control-workflow-execution>.
- **Read-only cache for untrusted triggers** (2026-06-26) and **`cache-mode`** (2026-09-10, values `read` / `write` / `write-only`, at workflow or job level; declaring write for low-trust events re-opens poisoning and draws a warning annotation). <https://github.blog/changelog/2026-06-26-read-only-actions-cache-for-untrusted-triggers/>, <https://github.blog/changelog/2026-09-10-control-github-actions-cache-access-with-cache-mode> (cache-mode details from search snippet of the changelog plus the caching docs below).
- **Workflow lockfiles GA** (2026-10-28, Free plan included): `.github/workflows/actions.lock`, generated with `gh extension install github/gh-actions-lock` then `gh actions-lock`; pins every action including transitive ones; Dependabot regenerates the lock entry in the same PR; a "Require lockfile" policy exists. Docs say lockfiles "supersede SHA pinning for repositories that adopt it". Caveat: after onboarding, allowlist entries are matched against locked SHAs, so tag allowlist entries stop matching. <https://github.blog/changelog/2026-10-28-github-actions-workflow-lockfiles-are-generally-available/>, <https://docs.github.com/en/actions/how-tos/secure-your-work/lock-workflow-dependencies>, <https://docs.github.com/en/actions/reference/security/secure-use>. Whether zizmor's `unpinned-uses` or Scorecard's Pinned-Dependencies understand `actions.lock` was not found in their docs **[unverified]**.
- **Dependabot default cooldown is now 3 days** for version updates (security updates open immediately): <https://github.blog/security/supply-chain-security/disrupting-supply-chain-attacks-on-npm-and-github-actions/> (2026-07-28). talkr's 7 days is stricter and matches zizmor's `dependabot-cooldown` threshold (7 days).

**What this means for talkr [inference].** With only `push` and `pull_request`, a fork PR runs attacker code but with no secrets, a read-only token, and no write path into `main`'s cache. That holds automatically for any secret added later, *as long as nobody adds `pull_request_target`, `workflow_run`, `issue_comment`, or `secrets: inherit`*, and a future publish job never runs on a PR event. Those are the rules to enforce mechanically.

---

## 2. `permissions:`

- Docs: set the token default to read-only and raise per job; "make sure that the `GITHUB_TOKEN` is granted the minimum required permissions": <https://docs.github.com/en/actions/reference/security/secure-use>.
- Repo setting default: **Restricted** (read for `contents` and `packages`) is the default for new personal-account repos; "Allow GitHub Actions to create and approve pull requests" is off by default: <https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/enabling-features-for-your-repository/managing-github-actions-settings-for-a-repository>.
- Scorecard Token-Permissions wants read-only top-level permissions and write declared per job: <https://github.com/ossf/scorecard/blob/main/docs/checks.md>.

For talkr: top-level `permissions: {}` (nothing) or `contents: read`, and each job declares only `contents: read`. Nothing in the v1 job list needs write. **[inference]** `permissions: {}` at top plus `contents: read` per job is the tightest form zizmor's `excessive-permissions` accepts without noise.

## 3. `persist-credentials: false`

`actions/checkout` defaults `persist-credentials: true`, writing the token where later steps can read it (since v6 in a separate file under `$RUNNER_TEMP`, no longer `.git/config`); it is removed in post-job cleanup: <https://github.com/actions/checkout>. Security Lab: even without secrets, "the read/write repository token in memory ... is potentially available to any running program". zizmor's `artipacked` audit flags it. talkr never pushes from CI, so set `persist-credentials: false` on every checkout.

## 4. Script injection

Any `${{ github.event.* }}` (PR title, branch name, commit message, issue body) expanded inside `run:` is pasted into the shell script before it runs. Mitigation from the docs: pass it through `env:` and reference `"$VAR"`, which "doesn't interact with the script generation process", or use an action that takes it as an input: <https://docs.github.com/en/actions/reference/security/secure-use>. Real case: Nx (s1ngularity, 2025-08) had a `pull_request_target` workflow that "interpolated the PR title directly into a shell command"; the attacker used it to alter `publish.yml` and steal the npm token: <https://github.com/nrwl/nx/security/advisories/GHSA-cxm3-wv7p-598c>. Caught by zizmor `template-injection` and Scorecard Dangerous-Workflow.

## 5. Cache poisoning

From <https://docs.github.com/en/actions/reference/workflows-and-actions/dependency-caching>:
- Runs restore from their own branch and the default branch; PR runs also from the base branch. They cannot restore from sibling or child branches.
- `pull_request` caches are scoped to `refs/pull/.../merge` and "cannot be restored by the base branch or other pull requests". So **a fork PR cannot write a cache that `main` later reads.**
- Only `push`, `workflow_dispatch`, `repository_dispatch`, `delete`, `registry_package`, `page_build`, `schedule` can write the default branch's scope; low-trust triggers get read-only. Overriding with `cache-mode: write` re-introduces the risk.
- 10 GB per repo by default; entries unused for 7 days are evicted.

For talkr **[inference]**: the Model cache is safe from forks as designed. Defence in depth: key the cache on the Model's expected SHA-256 and verify that hash after restore *and* after download, so a poisoned or truncated cache fails the privacy check instead of being trusted. Never set `cache-mode: write`; zizmor's `cache-poisoning` audit flags cache use in release workflows, so a future publish job should not restore caches.

## 6. Environments for a future publish job

From <https://docs.github.com/en/actions/reference/workflows-and-actions/deployments-and-environments>: environment secrets are "only available to workflow jobs that reference the environment"; with required reviewers, "a job cannot access environment secrets until one of the required reviewers approves it"; up to six reviewers; optional wait timer; deployment branches/tags can be limited to selected patterns (e.g. `v*` tags); on GitHub Free these work in public repos. "Prevent self-review" would block a solo owner from approving their own run, so leave it off **[inference]**. zizmor has `secrets-outside-env` (auditor persona) that flags secrets used outside an environment.

Rules for any future publish job: separate workflow triggered only by `push` of a tag (or `workflow_dispatch`), `environment: release` with you as required reviewer and tag pattern restriction, secrets only as environment secrets (never repo-level), no `actions/cache` restore, `persist-credentials: false`, job-level `permissions:` only for what publishing needs, and prefer OIDC/trusted publishing over long-lived tokens (GitHub's "number one thing you can do": <https://github.blog/security/supply-chain-security/disrupting-supply-chain-attacks-on-npm-and-github-actions/>).

## 7. Repo settings (Settings > Actions > General)

Options and defaults from <https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/enabling-features-for-your-repository/managing-github-actions-settings-for-a-repository>:

- **Actions permissions**: "Allow *OWNER*, and select non-*OWNER*, actions and reusable workflows", tick "Allow actions created by GitHub", and list the third-party actions you use under "Allow or block specified actions and reusable workflows". Tick **"Require actions to be pinned to a full-length commit SHA"** (added 2025-08-15, unpinned actions then fail: <https://github.blog/changelog/2025-08-15-github-actions-policy-now-supports-blocking-and-sha-pinning-actions/>).
- **Approval for running fork pull request workflows from contributors**: three options: first-time contributors who are new to GitHub; first-time contributors (default); **all external contributors**. For a solo repo pick **"Require approval for all external contributors"** **[inference]**: every outside PR is code that runs on a macOS runner; you have no trusted contributors to exempt, and the cost is one click per PR. The Nx advisory lists this exact step for maintainers.
- **Workflow permissions**: "Read repository contents and packages permissions" (restricted). Leave **"Allow GitHub Actions to create and approve pull requests" unchecked**.
- **Actions > Policies**: leave the default `pull_request_target` block in place.

## 8. Never committing secrets

**GitHub side.** Secret scanning "runs automatically for free" on public repos and scans "your entire Git history on all branches", plus issues, PRs, discussions and wikis: <https://docs.github.com/en/code-security/secret-scanning/introduction/about-secret-scanning>. **Push protection for users** "is enabled by default" and "stops you from pushing secrets to public repositories on GitHub"; bypass requires a reason: <https://docs.github.com/en/code-security/secret-scanning/introduction/about-push-protection>. Also turn on repository-level push protection in Settings > Code security (free for public repos per the docs' public-repo rule **[inference]**) so bypasses create alerts. These only cover known token patterns; a self-signed `.p12` or a random password is not guaranteed to match.

**Local scanner comparison** (none is a Rust crate; all are Go static binaries):

| Tool | Latest (2026-12-04) | Status | Release verification | Notes |
|---|---|---|---|---|
| gitleaks | v8.30.1 (2026-03-21) | "feature complete ... security patches only"; author moved to Betterleaks | `checksums.txt` only, no signature | Hook: `gitleaks git --pre-commit --redact --staged --verbose` |
| **betterleaks** | v1.10.1 stable (2026-11-12); v2.0.0-rc.16 pre-release | Active, by gitleaks' original author; MIT | `checksums.txt` + `checksums.txt.sigstore.json` (Sigstore-signed) | v2 hook: `git diff --cached ... \| betterleaks stdin --git-diff --redact`; validation is opt-in, offline by default |
| trufflehog | v3.100.1 (2026-11-23) | Active; **AGPL-3.0** | checksums + cosign `.sig`/`.pem` | Strength is live credential verification (network calls); heavier for a pre-commit hook |
| ripsecrets (Rust, `cargo install`) | 0.1.11 (2025-05-27) | Low activity | crates.io | Only Rust option found; small rule set |

Sources: <https://github.com/gitleaks/gitleaks> (README and `.pre-commit-hooks.yaml`), <https://github.com/betterleaks/betterleaks> (README and `.pre-commit-hooks.yaml`), release assets from the GitHub releases API for all three, crates.io API for ripsecrets. Noseyparker (Rust) was archived 2026-02 (GitHub API).

Recommendation **[inference]**: **betterleaks v1.10.1** as a pinned release binary, verified against the Sigstore-signed checksum file, run in prek on staged changes and in `scripts/check.sh` over the full history; move to v2 when it goes stable. The exact v1 staged-scan subcommand should be confirmed with `betterleaks --help` at install time (the repo's hook file shows v2 syntax). gitleaks 8.30.1 is the fallback (stable, but frozen and unsigned).

**`.gitignore` [inference, no primary source prescribes a list]:** `.env`, `.env.*` (with `!.env.example`), `*.p12`, `*.pfx`, `*.pem`, `*.key`, `*.cer`, `*.certSigningRequest`, `*.keychain`, `*.keychain-db`, `*.mobileprovision`, `*.provisionprofile`. The CI self-signed cert should be created under `$RUNNER_TEMP`, never inside the checkout.

## 9. Workflow-file hijack: how it happened and what stops it

Incidents:
- **tj-actions/changed-files (2025-03-14/15, CVE-2025-30066).** Attackers "retroactively" moved existing version tags to a malicious commit that dumped Runner memory, base64-encoded, into logs, so secrets were public in public repos; 23,000+ repos used it. Linked to the reviewdog/action-setup@v1 compromise (CVE-2025-30154). <https://github.com/advisories/GHSA-mrrh-fwg8-r2c3>. SHA pins were immune to the moved tags.
- **Nx / s1ngularity (2025-08):** script injection in a `pull_request_target` workflow, then a commit altering `publish.yml` to send the npm token out. <https://github.com/nrwl/nx/security/advisories/GHSA-cxm3-wv7p-598c>.
- **GhostAction (2025-09):** compromised accounts **pushed directly** a commit titled "Add Github Actions Security workflow" that ran on `push`/`workflow_dispatch` and exfiltrated 3,325 secrets. Vendor source: <https://blog.gitguardian.com/ghostaction-campaign-3-325-secrets-stolen/>.
- **Shai-Hulud (2025-09 and 2.0 in 2025-11):** stolen GitHub tokens used to add workflows such as `.github/workflows/shai-hulud-workflow.yml` / `discussion.yaml` that dumped secrets; 2.0 also registered victims as self-hosted runners. GitHub's write-up: <https://github.blog/security/supply-chain-security/strengthening-supply-chain-security-preparing-for-the-next-malware-campaign/>; file names from vendor reports (e.g. <https://www.wiz.io/blog/shai-hulud-npm-supply-chain-attack>).
- **"Megalodon" and Nx Console (CISA, 2026-05-28):** malicious workflows injected into public repos, including direct commits from automated-looking accounts (`build-bot`, `ci-bot`, ...). <https://www.cisa.gov/news-events/alerts/2026/05/28/supply-chain-compromises-impact-nx-console-and-github-repositories>.

The common thread for a solo repo **[inference]**: the realistic hijack is not a malicious PR (you review those) but **your own credentials** (browser session, `gh` token, PAT, SSH key on a machine infected via an npm/VS Code package) pushing straight to `main`. Defences, ranked for talkr:

| Defence | Worth it? | Why |
|---|---|---|
| Passkey / phishing-resistant 2FA on GitHub (and email) | **Yes** | GitHub's first recommendation after Shai-Hulud. |
| No long-lived PATs; if one is needed, fine-grained, single repo, expiry, no Workflows permission | **Yes** | The classic `workflow` scope "Grants the ability to add and update GitHub Actions workflow files" (<https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/scopes-for-oauth-apps>). Check `gh auth status` for which scopes your `gh` token holds; Nx's advice was to revoke the gh CLI app token after compromise. |
| No secrets in CI at all (current plan) | **Yes** | Nothing to exfiltrate is the strongest control; a hijacked workflow then only gets a read-only token. |
| Branch ruleset on `main`: Restrict deletions + Block force pushes, no "Require a pull request" | **Yes** | Keeps direct pushes; stops history rewrites that hide a malicious commit. <https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/available-rules-for-rulesets> |
| Require signed commits (SSH signing key, ideally in Secure Enclave / 1Password) | **Optional, good value** | A stolen token or `gh` session alone then cannot push to `main` via git; costs a one-time signing setup. Web-UI commits are still signed by GitHub, so it does not stop a hijacked browser session **[inference]**. |
| Push ruleset "Restrict file paths" on `.github/**` | **Not available** | Push rulesets are for private/internal repos on Team plans (<https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/about-rulesets>). |
| CODEOWNERS on `.github/` | **No** | Only bites with required PR reviews, and you would be the only owner. |
| Actions "create and approve pull requests" off | **Yes** (default) | Stops a compromised workflow from opening and self-approving PRs. |
| Workflow execution protections (actor rule: only you + `dependabot[bot]`) | **Later** | Public preview; personal-repo availability unverified. Mostly guards against collaborators, which talkr has none of. |
| Alerting on workflow changes | **Cheap version: yes** | `zizmor` + `actionlint` in CI fail on new dangerous patterns; Scorecard weekly flags regressions. Beyond that, watch your own push notifications / audit log **[inference]**. |

## 10. Tooling

- **zizmor** (Rust, MIT): `cargo install --locked zizmor` is an official, documented install path; the docs "strongly recommend" `--locked`. Latest 1.33.1 (2026-11-22, crates.io). Release binaries for `aarch64-apple-darwin` exist but are "best-effort" and unsigned (no checksum/signature assets). Runs **offline by default** with no token (no network); with `GH_TOKEN` it also runs online audits (`impostor-commit`, `known-vulnerable-actions`, `ref-confusion`, `stale-action-refs`). Exit codes 11–14 mean findings, so it gates a script directly. Personas: regular (default), pedantic, auditor. Also audits `.github/dependabot.yml` (`dependabot-cooldown`, `dependabot-execution`). The official pre-commit hook is `language: python`, so for talkr use a prek `language: system` hook calling the cargo-installed binary. In CI: `zizmorcore/zizmor-action` (v0.9.2), SARIF needs `security-events: write`; with SARIF it always exits 0, so use `--format=github` if you want CI to fail. Sources: <https://docs.zizmor.sh/installation/>, <https://docs.zizmor.sh/usage/>, <https://docs.zizmor.sh/audits/>, <https://docs.zizmor.sh/integrations/>.
- **actionlint** (Go): syntax/type checks for workflows, complements zizmor. v1.7.12 (2026-03-30). Not on crates.io; install via Homebrew or a release binary verified with `gh attestation verify` (attestations since v1.7.11); macOS binary is unsigned. <https://github.com/rhysd/actionlint/blob/main/docs/install.md>.
- **OpenSSF Scorecard**: checks Token-Permissions, Dangerous-Workflow (untrusted checkout, script injection), Pinned-Dependencies, Branch-Protection, Code-Review, SAST, Signed-Releases: <https://github.com/ossf/scorecard/blob/main/docs/checks.md>. Run as `ossf/scorecard-action` in a **separate** workflow on `push` to `main` + `schedule`; `pull_request` is experimental; publishing needs `id-token: write` and allows only a fixed set of actions: <https://github.com/ossf/scorecard-action>. Expect low Code-Review and Branch-Protection scores for a solo, direct-to-main repo; that is by design. **[inference]** Scorecard is a periodic report, not a pre-commit check.

---

## Checklist for talkr

### Workflow YAML rules
1. Triggers only `push` and `pull_request` (plus `schedule` for Scorecard). Never `pull_request_target`, `workflow_run`, `issue_comment`.
2. Top-level `permissions: {}`; each job `permissions: contents: read`. No `write-all`, no `secrets: inherit`, no `toJSON(secrets)`.
3. Every `uses:` pinned to a full 40-char SHA with a `# vX.Y.Z` comment (Dependabot keeps both updated). Revisit `actions.lock` once zizmor/Scorecard support is confirmed.
4. Every `actions/checkout`: `persist-credentials: false`; never `allow-unsafe-pr-checkout`.
5. No `${{ github.event.* }}`, `${{ github.head_ref }}` or other user-controlled context inside `run:`; route through `env:`.
6. `actions/cache` for the Model: key on its pinned SHA-256; verify the hash after restore/download; never set `cache-mode: write`.
7. Self-signed signing cert and temporary keychain under `$RUNNER_TEMP`; delete the keychain in an `if: always()` step.
8. `timeout-minutes` on every job; `concurrency` with `cancel-in-progress` for PRs (zizmor pedantic `concurrency-limits`).
9. Future publish job: separate workflow, tag-push or `workflow_dispatch` only, `environment:` with required reviewer and tag filter, environment secrets only, no cache restore, OIDC/trusted publishing preferred.

### Repo settings to click
- Settings > Actions > General: allow GitHub-owned + listed actions only; **Require actions to be pinned to a full-length commit SHA**; **Require approval for all external contributors**; Workflow permissions **Read**; **Allow GitHub Actions to create and approve pull requests: off**.
- Settings > Actions > Policies: keep the default `pull_request_target` block.
- Settings > Code security: secret scanning + push protection on; Dependabot alerts on.
- Settings > Rules > Rulesets: branch ruleset on `main`: Restrict deletions, Block force pushes; optionally Require signed commits. No PR requirement, empty bypass list.
- Account: passkey/2FA; audit PATs and `gh auth status` scopes; no PAT with `workflow` scope.

### `scripts/check.sh` additions (also as prek `language: system` hooks)
```sh
zizmor --offline .github/            # or `--persona=pedantic`; exit >=11 fails
actionlint                            # workflow syntax/type errors
betterleaks <staged-scan>             # prek: staged diff; check.sh: full repo/history
```
In CI, run the same `scripts/check.sh` (zizmor online with the job's read-only `GITHUB_TOKEN` adds `known-vulnerable-actions` and `impostor-commit`), plus a separate Scorecard workflow on `main`.
