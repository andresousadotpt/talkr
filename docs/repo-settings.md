# Repository and account settings

Settings GitHub doesn't keep in the repo, so they are applied by hand. Why each exists: `docs/adr/0006-supply-chain-and-ci-hardening.md` and `docs/research/github-actions-security.md`. Re-check this list when CI changes.

## Repository (Settings on github.com/andresousadotpt/talkr)

- [ ] **Actions → General → Actions permissions:** allow actions created by GitHub plus a named list (only the actions the workflows use), and tick **Require actions to be pinned to a full-length commit SHA**.
- [ ] **Actions → General → Fork pull request workflows:** **Require approval for all external contributors**.
- [ ] **Actions → General → Workflow permissions:** **Read repository contents and packages permissions**; **Allow GitHub Actions to create and approve pull requests** off.
- [ ] **Advanced Security:** **Secret scanning** and **Push protection** on (free for public repos).
- [ ] **Advanced Security:** **Dependabot alerts** and **Dependabot security updates** on.
- [ ] **Rules → Rulesets:** a ruleset on `main` that blocks **force pushes** and **deletion**, and does **not** require pull requests.

## Account

- [ ] A **passkey** (or another phishing-resistant second factor) on the GitHub account.
- [ ] No personal access token with the **`workflow`** permission. Check what the `gh` CLI token holds: `gh auth status`.
- [ ] **Signed commits:** an SSH signing key (the key already used to push), `git config commit.gpgsign true`, `gpg.format ssh`, and the key added on GitHub as a *Signing key*.
