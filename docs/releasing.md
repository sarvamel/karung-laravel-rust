# Releasing

`karung-laravel` is published to crates.io and also works as a path dependency during
development.

## Before tagging

1. Choose the next semantic version. While the crate is `0.x`, a breaking change bumps the minor
   version.
2. Update `version` in `Cargo.toml` and add a `CHANGELOG.md` entry with the date.
3. Review the `laravel-rust` requirement. The crate targets `laravel-rust = "0.3"`; raise the floor
   only after testing against the new release.
4. Run the full checks:

   ```sh
   cargo fmt --all -- --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test -p karung-laravel --all-targets --features sqlite
   cargo test -p karung-laravel --doc --features sqlite
   cargo test -p playground
   RUSTDOCFLAGS="-D warnings" cargo doc --no-deps -p karung-laravel --features sqlite
   cargo publish -p karung-laravel --dry-run --features sqlite
   ```

   With Docker available, also run `just test-pg` and `just test-mysql`.

5. Inspect `cargo package -p karung-laravel --list`. The archive must contain `src/`,
   `database/migrations/`, `docs/`, `assets/`, `README.md`, `LICENSE.md`, `CHANGELOG.md`, and
   `build.rs`. It
   must not contain `target/`, `.env`, or `playground/`.
6. Commit the version and changelog changes.

## Tagging and automation

`.github/workflows/release.yml` runs when a `v*` tag is pushed. It verifies that the tag matches the
`Cargo.toml` version, runs the tests and docs, creates a GitHub release, and optionally publishes to
crates.io.

To enable crates.io publishing:

1. Add a repository secret named `CARGO_REGISTRY_TOKEN` with a crates.io API token that can publish
   the crate.
2. Add a repository variable named `PUBLISH_CRATE` with the value `true`.

Without the variable, the workflow still creates the GitHub release and never uploads to crates.io.

```sh
git tag v0.2.0
git push origin v0.2.0
```

A manual `cargo publish -p karung-laravel --features sqlite` works too. The `--features` flag is
required because the crate has no default database driver; it enables a driver only for the
verification build. It does not change what applications install.

## After publishing

- Check the crates.io page and the docs.rs build. docs.rs uses the `sqlite` feature from
  `[package.metadata.docs.rs]`.
- Verify the install snippet in a clean application, including `laravel migrate`.
- Keep the `CHANGELOG.md` entry and the Git tag in sync.

## Versioning notes

- `Cargo.lock` stays committed so the workspace resolves reproducibly.
- The package uses a caret requirement for `laravel-rust`, so applications can use later compatible
  `0.3.x` releases. Raise the floor deliberately.
- The playground is `publish = false` and is not part of the crate archive.
- Do not tag a version that has not passed the dry run; crates.io versions cannot be replaced.
