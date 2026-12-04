# Enforce mechanical rules with Clippy and CI, not with review

Any rule a tool can check is a lint, so `CODING_STANDARDS.md` keeps only judgement calls. When the Cargo workspace is created, the root `Cargo.toml` gets the block below and every member crate adds `[lints] workspace = true`. Lint names were checked against Clippy 1.99 (edition 2024); the reasoning for each is in `docs/research/coding-principles.md` §9.

```toml
[workspace.lints.rust]
unsafe_op_in_unsafe_fn = "deny"   # FFI crates must scope every unsafe op
unreachable_pub = "warn"          # pub that no other crate can reach -> pub(crate)
let_underscore_drop = "warn"      # `let _ = guard;` drops immediately

[workspace.lints.clippy]
pedantic = { level = "warn", priority = -1 }
# pedantic carve-outs for an unpublished app workspace
missing_errors_doc = "allow"
missing_panics_doc = "allow"
must_use_candidate = "allow"

# panics
unwrap_used = "deny"
todo = "warn"
unimplemented = "warn"
exit = "warn"

# unsafe / FFI
undocumented_unsafe_blocks = "deny"
multiple_unsafe_ops_per_block = "warn"
unnecessary_safety_comment = "warn"
unnecessary_safety_doc = "warn"

# resources and ownership
mem_forget = "warn"
clone_on_ref_ptr = "warn"

# suppressions explain themselves
allow_attributes = "warn"
allow_attributes_without_reason = "warn"

# privacy / debugging remnants
dbg_macro = "warn"
print_stdout = "warn"
print_stderr = "warn"

# dependencies
wildcard_dependencies = "deny"
```

`clippy.toml` at the workspace root:

```toml
allow-unwrap-in-tests = true
allow-print-in-tests = true
allow-dbg-in-tests = true
```

CI runs on every push and pull request:

- `cargo fmt --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `talkr-dictation` has no OS-specific, Runtime, Tokio or Tauri dependency (enforces **Point inward**).
- `anyhow` appears only in `talkr-app`'s `Cargo.toml` (enforces **Typed errors at crate boundaries**).

## Considered Options

- **`#![deny(warnings)]` in source:** rejected; a new compiler release would break the build. CI's `-D warnings` gives the same gate without that.
- **Default Clippy only:** rejected; it leaves `unwrap`, undocumented `unsafe` and stray `println!` to the reviewer.

## Consequences

- Warnings stay warnings locally and fail only in CI, except the lints denied by name above.
- Suppressions are written `#[expect(lint, reason = "...")]`; a bare `#[allow]` warns. Every suppression carries its reason and warns once it's no longer needed.
- A new mechanical rule found in review or by `/retro` is added here, not to `CODING_STANDARDS.md`.
