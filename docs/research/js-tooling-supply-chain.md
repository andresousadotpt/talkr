# JS tooling: package manager vs supply-chain attacks, and tauri-specta status

Research for choosing talkr's frontend package manager and its Rust-to-TypeScript bindings generator. Researched 2026-12-04.

**Method.** Claims were taken from official docs, changelogs, GitHub repos and the npm and crates.io registry APIs. Release dates come from the registry `time` field (npm) or `created_at` (crates.io), not from blog posts. Install-script and provenance facts about specific packages were read from `https://registry.npmjs.org/<pkg>/latest` on 2026-12-04. Items marked **[inference]** are my reading, not a source's statement.

**Versions current on 2026-12-04.** npm 12.2.3 (2026-11-18), pnpm 12.26.0 (2026-12-02), Bun 1.4.5 (2026-11-19), `@tauri-apps/cli` 2.13.0 (2026-11-28), Vite 8.4.1 (2026-12-02), `tauri` crate 2.13.0 (2026-11-28).

---

## 1. npm vs pnpm vs Bun against supply-chain attacks

### Threat recap

CISA's alert of 2025-09-23 describes "Shai-Hulud" as a self-replicating worm that compromised over 500 npm packages, stole credentials (GitHub tokens, cloud keys) and republished tainted versions of other packages under the victim maintainer's identity (<https://www.cisa.gov/news-events/alerts/2025/09/23/widespread-supply-chain-compromise-impacting-npm-ecosystem>). GitHub's write-up says the first wave ran through malicious post-install scripts, and "Shai-Hulud 2.0" targeted CI environments (<https://github.blog/security/supply-chain-security/strengthening-supply-chain-security-preparing-for-the-next-malware-campaign/>). CISA has since issued alerts for compromised `axios` (2026-04-20) and Nx Console (2026-05-28) (<https://www.cisa.gov/news-events/alerts/2026/04/20/supply-chain-compromise-impacts-axios-node-package-manager>, <https://www.cisa.gov/news-events/alerts/2026/05/28/supply-chain-compromises-impact-nx-console-and-github-repositories>).

The two defences that address these attacks directly are (a) not running dependency install scripts and (b) a **cooldown** (minimum release age): refusing versions published in the last N days, so a hijacked release is usually caught and unpublished before you install it.

### Comparison table

| Protection | npm 12 | pnpm 12 | Bun 1.4 |
|---|---|---|---|
| Dependency install scripts | **Blocked by default** since npm 12; allowlist in `package.json` `allowScripts`, managed with `npm approve-scripts` (pins `pkg@version` by default). Unreviewed scripts are skipped, not fatal, unless `strict-allow-scripts=true`. | **Blocked by default**; allowlist `allowBuilds` (replaced `onlyBuiltDependencies` in v11). `strictDepBuilds` defaults to `true`, so an unreviewed build script **fails the install**. | Blocked **except a built-in allowlist of popular packages**; `trustedDependencies` in `package.json` replaces that list (`[]` = nothing runs). |
| Cooldown / minimum release age | `min-release-age` (days), **off by default** (`null`). Since 11.10.0. | `minimumReleaseAge`, **on by default: 1440 min (1 day)** since v11. | `install.minimumReleaseAge` in `bunfig.toml`, **off by default**. Since 1.3; human units ("3d") since 1.4.4. |
| Git / URL tarball dependencies | `allow-git` and `allow-remote` default to `none` since npm 12. | `blockExoticSubdeps` defaults to `true` (blocks git/tarball **transitive** deps). | No equivalent found. |
| Provenance / trust check at install | `npm audit signatures` verifies registry signatures (separate command). | `trustPolicy: no-downgrade` (opt-in) fails install if a version has less trust evidence (trusted publisher / provenance) than an earlier one. | None documented. Pluggable `install.security.scanner` (bring your own scanner package). |
| Frozen lockfile install | `npm ci` (fails on mismatch, never writes lock). | `--frozen-lockfile`, **automatic in CI**. Integrity mismatch is a hard error (`ERR_PNPM_TARBALL_INTEGRITY`). | `bun ci` = `bun install --frozen-lockfile`; not automatic in CI. Integrity verified unless `--no-verify`. |
| Vulnerability audit | `npm audit` | `pnpm audit` | `bun audit` (same database as `npm audit`) |
| Tauri 2 `create-tauri-app` | Supported | Supported | Supported |

Sources per row:

- **npm.** Config defaults (`min-release-age`, `allow-scripts`, `strict-allow-scripts`, `allow-git`, `allow-remote`, `ignore-scripts`): <https://docs.npmjs.com/cli/v12/using-npm/config>. Install scripts "blocked by default", `allowScripts`, `approve-scripts`, pinning: <https://docs.npmjs.com/cli/v12/commands/npm-install-scripts>. GitHub changelog (2026-06-24) announcing npm 12: "`allowScripts` defaults to off", native node-gyp builds and git `prepare` scripts are also blocked, `--allow-git` and `--allow-remote` default to `none`: <https://github.blog/changelog/2026-06-24-upcoming-breaking-changes-for-npm-v12/>. npm 12.0.0 published 2026-07-08 and 11.10.0 on 2026-02-11 (registry). `min-release-age` landing in 11.10.0 is from secondary write-ups (e.g. <https://dev.classmethod.jp/articles/npm-v11-min-release-age/>) **[unverified against npm's own changelog]**. `npm ci`: <https://docs.npmjs.com/cli/v12/commands/npm-ci>. `npm audit signatures`: <https://docs.npmjs.com/verifying-registry-signatures>.
- **pnpm.** Overview: <https://pnpm.io/supply-chain-security>. `allowBuilds`, `strictDepBuilds` (default `true`), `dangerouslyAllowAllBuilds` (default `false`), "`onlyBuiltDependencies` removed in v11 and replaced by `allowBuilds`": <https://pnpm.io/settings/build>. `minimumReleaseAge` (default 1440), `blockExoticSubdeps` (default `true`), `trustPolicy` (default `off`): <https://pnpm.io/settings/dependency-resolution>. v11 flipped these defaults and requires Node.js 22+: <https://pnpm.io/blog/releases/11.0> (pnpm 11.0.0 published 2026-04-28; `minimumReleaseAge` first added in 10.16, published 2025-09-12 per the registry; the 10.16 attribution comes from Socket's write-up <https://socket.dev/blog/pnpm-10-16-adds-new-setting-for-delayed-dependency-updates> **[unverified against pnpm's changelog]**). Frozen lockfile and integrity: <https://pnpm.io/cli/install>.
- **Bun.** Lifecycle scripts, default allowlist, `trustedDependencies` semantics: <https://bun.com/docs/pm/lifecycle>. `minimumReleaseAge` (default `null`), `security.scanner`: <https://bun.com/docs/runtime/bunfig>. `bun ci`, `--no-verify`: <https://bun.com/docs/pm/cli/install>. Introduced in 1.3 (2025-10-10): <https://bun.com/blog/bun-v1.3>. Units and `bunx` gate in 1.4.4: <https://bun.com/blog/bun-v1.4.4>. Note: the install docs' "default values" `bunfig.toml` block shows `259200`, which contradicts the bunfig reference (`null`); treat it as off and set it explicitly.
- **Tauri.** `create-tauri-app` lists npm, pnpm, yarn and bun: <https://v2.tauri.app/start/create-project/>.

### What talkr's own dependencies need

Registry metadata for the latest versions (read 2026-12-04):

| Package | Version | Install script? | npm provenance? |
|---|---|---|---|
| `@tauri-apps/cli` | 2.13.0 | none (ships prebuilt binaries as platform packages) | yes |
| `@tauri-apps/api` | 2.13.0 | none | yes |
| `vite` | 8.4.1 | none; depends on `rolldown`, no direct `esbuild` | yes |
| `@vitejs/plugin-react` | 6.3.1 | none | (not checked) |
| `react`, `react-dom` | 19.3.1 | none | (not checked) |
| `typescript` | 7.0.2 | none (native binaries as platform packages) | (not checked) |
| `esbuild` (only if something pulls it in) | 0.28.2 | `postinstall: node install.js` | yes |

So a Tauri 2 + Vite 8 + React frontend **needs no dependency install scripts at all** **[inference from the table]**. With pnpm the `allowBuilds` list can stay empty, and `strictDepBuilds` will fail the install the day any dependency adds one. All three managers work with this toolchain; nothing in the Tauri or Vite docs requires a particular one.

### Other cheap mitigations for a tiny project

1. **Few direct dependencies.** Every package is a maintainer account that can be hijacked. Prefer the platform (Tauri APIs, browser APIs) over small utility packages.
2. **Commit the lockfile and install frozen in CI** (`pnpm install` is frozen automatically in CI; otherwise `npm ci` / `bun ci`).
3. **Cooldown on the update bot too.** Dependabot `cooldown` (`default-days`, `semver-major-days`, ...) delays *version* updates; it does not apply to security updates. Dependabot docs list npm/Yarn, Bun and Cargo as supported for `cooldown`; pnpm was not listed on the page read (<https://docs.github.com/en/code-security/dependabot/working-with-dependabot/dependabot-options-reference>) **[unverified for pnpm]**. Renovate's `minimumReleaseAge` does the same; security updates bypass it, and the package manager's own cooldown still applies when Renovate regenerates the lockfile (<https://docs.renovatebot.com/key-concepts/minimum-release-age/>). Set the bot's cooldown ≥ the package manager's, or the bot opens PRs that fail to install.
4. **Audit in CI**: `pnpm audit` / `npm audit` / `bun audit` for known CVEs, plus `npm audit signatures` if on npm.
5. **Behaviour scanner** (optional): Socket.dev-style tools flag new install scripts, network or filesystem access in a release; Bun can call one at install via `install.security.scanner`. Worth it only if the dependency list grows.
6. **Keep secrets away from installs.** Shai-Hulud harvested tokens from the machine and CI it ran in; don't expose publish or cloud tokens to the job that runs `install`.

### Recommendation

**Use pnpm (v12)** with explicit settings in `pnpm-workspace.yaml`:

```yaml
minimumReleaseAge: 10080     # 7 days, up from the 1-day default
trustPolicy: no-downgrade    # fail if a package loses trusted-publishing/provenance
# allowBuilds: {}            # leave empty; strictDepBuilds (default true) fails on any new build script
# blockExoticSubdeps defaults to true
```

Why pnpm over the others, as of today:

- It is the only one where **all three** main defences are on by default (scripts blocked *and fatal*, 1-day cooldown, exotic transitive deps blocked), and the only one with an install-time **trust downgrade** check, which targets the hijacked-maintainer case: a stolen npm token can publish, but cannot publish with the project's trusted-publisher provenance.
- **npm 12 is now close**: scripts blocked, git/URL deps off. It needs `min-release-age=7` in `.npmrc` and `strict-allow-scripts=true` to match, and has no trust-downgrade check. A fine choice if you'd rather have zero extra tools.
- **Bun** still runs scripts for a built-in list of popular packages unless you set `"trustedDependencies": []`, has its cooldown off by default, and has no provenance check. It also asks you to adopt a second JS runtime for no gain in this project.

Plus: Dependabot or Renovate with a 7-day cooldown, frozen install and `pnpm audit` in CI.

---

## 2. tauri-specta status

### Facts

- **Latest version:** `tauri-specta` **2.0.0-rc.29**, published 2026-11-13. Latest *stable* is 1.0.2 (2023-05-18, Tauri 1 only). Its core `specta` is **2.0.0-rc.28** (2026-11-05); `specta-typescript` is 0.0.15 (2026-11-05). Source: crates.io API (`https://crates.io/api/v1/crates/tauri-specta`, `.../specta`, `.../specta-typescript`).
- **How long in RC:** 2.0.0-rc.1 was published 2023-10-04, so it has been a release candidate for over three years (crates.io).
- **Tauri 2 support:** yes, it is the default target. The README pins `tauri-specta = { version = "=2.0.0-rc.29", features = ["derive", "typescript"] }` with `tauri = "2"`; Tauri v3 alpha support is experimental (<https://github.com/specta-rs/tauri-specta>).
- **Commands and events:** both. README: "Tauri Specta v2 also comes with support for generating types for events"; the generated file exports `commands`, `events` and `tauriEvents`, and events need `builder.mount_events(app)` (<https://github.com/specta-rs/tauri-specta>).
- **Maintenance:** active. Last commit on `main` 2026-12-02; `specta` repo last commit 2026-12-01; 4 open issues; ~1.09M downloads in the last 90 days (GitHub API, crates.io).
- **Maintainer's stance on production use** (issue #247, closed 2026-07; <https://github.com/specta-rs/tauri-specta/issues/247>): "the RC is being used in production, and the API surface is close to what 2.0 will be, but it is not frozen". Remaining breaking changes are tracked on the 2.0.0 milestone (#166 default `ErrorHandlingMode`, #169, #170 `tauri::ipc::Request`/`Response`, #220 API cleanup). Advice: "pin exactly (`=2.0.0-rc.X`) ... and expect to adjust on the 2.0 upgrade". The main blocker is that Specta v2 itself is still RC.

### "Bindings are up to date" CI check

The README exports bindings from `main` under `#[cfg(debug_assertions)]`, so `tauri dev` regenerates `src/bindings.ts` (<https://github.com/specta-rs/tauri-specta>). It gives no CI recipe. The usual shape is **[inference, no single primary source]**:

1. Move the `Builder` construction into a function, and call `builder.export(Typescript::default(), "../src/bindings.ts")` from a `#[test]` as well.
2. In CI: `cargo test` then `git diff --exit-code src/bindings.ts`. A non-empty diff means someone changed a command or event without regenerating the file.

ts-rs builds this in: `#[ts(export)]` generates a test, and `cargo test` writes the files (<https://github.com/Aleph-Alpha/ts-rs>), so the same `git diff --exit-code` step works.

### Alternatives

| Option | Version / status | Commands | Events | Notes |
|---|---|---|---|---|
| `tauri-specta` | 2.0.0-rc.29, RC, active | yes | yes | Pin exactly. |
| `taurpc` | 0.8.2 (2026-07-03), 0.x, ~2.9k downloads in 90 days, repo last pushed 2026-07-03 | yes | yes | Trait-based RPC on top of **specta `=2.0.0-rc.25`**, so it shares the Specta RC dependency, lags it, and is much less used (<https://github.com/MatsDK/TauRPC>, crates.io). |
| `ts-rs` | 12.0.1 (2026-01-31), stable | no | no | Types only (structs/enums). You still hand-write `invoke<T>('name', args)` wrappers, and nothing checks the command name or argument names (<https://github.com/Aleph-Alpha/ts-rs>). |
| Tauri itself | n/a | no | no | No type generation. `invoke()` is untyped; docs show manual typing, e.g. `listen<DownloadStarted>(...)` (<https://v2.tauri.app/develop/calling-rust/>). |

### Recommendation

**Use `tauri-specta` pinned to `=2.0.0-rc.29`** (with the matching exact `specta`/`specta-typescript` versions it requires), export bindings from a test, and gate CI on `git diff --exit-code`. It is the only actively maintained option that types both commands and events, and the maintainer says the RC is used in production. Accept one breaking upgrade at 2.0 (the milestone items above). If an RC dependency is unacceptable, the fallback is `ts-rs` for types plus a small hand-written `commands.ts` wrapper; that is stable but leaves command names and event payloads unchecked. `taurpc` gives no stability advantage (same Specta RC, older pin) and has far fewer users.

If adopted, `tauri-specta`, `specta` and "bindings" need `GLOSSARY.md` entries before the code relies on them (per `AGENTS.md`).
