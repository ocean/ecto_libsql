# Release Process

## 1. Prepare

Bump `@version` in `mix.exs` and `version` in `native/ecto_libsql/Cargo.toml`, update `CHANGELOG.md` and the install snippet in `README.md`, then run the checks.

No precompiled NIF exists for the new version yet, so the tests must build it from source:

```bash
export ECTO_LIBSQL_BUILD=1
MIX_ENV=test mix compile --force
ERL_FLAGS="+sssdio 8192" mix test
cd native/ecto_libsql && cargo test && cargo deny check licenses advisories && cd ../..
mix format --check-formatted && cd native/ecto_libsql && cargo fmt --check && cd ../..
```

Commit on a branch, PR it into `dev`, then PR `dev` into `main`. Wait for CI to pass on both.

## 2. Create the draft release, then push the tag (triggers CI)

The CI workflow triggers on tags matching `*.*.*`. The tag must match the version in `mix.exs` exactly - no `v` prefix, as the `base_url` in `native.ex` uses the raw version string.

```bash
git checkout main && git pull
gh release create X.Y.Z --target main --title "vX.Y.Z" --draft --generate-notes
git tag X.Y.Z && git push origin X.Y.Z
```

`gh release create --draft` does not create the tag: the draft shows up as `untagged-...` and no build starts. Pushing the tag fires the `on: push: tags:` trigger, and CI builds all 6 NIF targets and uploads each artefact to the draft with `gh release upload`.

**Order matters**: create the draft *before* pushing the tag. If the tag goes first, CI fails at the upload step because no release exists yet to attach artefacts to.

## 3. Wait for all CI jobs to finish

```bash
gh run list --workflow=release.yml
gh release view X.Y.Z --json assets --jq '.assets[].name'
```

All 6 matrix jobs must succeed and all 6 artefacts must be on the release:

- `aarch64-apple-darwin`, `x86_64-apple-darwin`
- `aarch64-unknown-linux-gnu`, `aarch64-unknown-linux-musl`
- `x86_64-unknown-linux-gnu`, `x86_64-unknown-linux-musl`

## 4. Publish the GitHub release

```bash
gh release edit X.Y.Z --draft=false
```

This has to happen before the checksum step: assets on a draft release are not public, so `mix rustler_precompiled.download` gets `404 Not Found` for every artefact. Publishing on GitHub first is safe, because Hex users cannot install the version until step 7.

## 5. Regenerate the checksum file

```bash
MIX_ENV=prod mix rustler_precompiled.download EctoLibSql.Native --all --no-config
```

This downloads every artefact from the GitHub release and regenerates `checksum-Elixir.EctoLibSql.Native.exs`. Check that the file has 6 entries, all for the new version.

## 6. Commit the checksum and merge it into `main`

```bash
git checkout -b chore-checksums-X.Y.Z
git add checksum-Elixir.EctoLibSql.Native.exs
git commit -m "chore: update checksums for vX.Y.Z"
git push -u origin chore-checksums-X.Y.Z
gh pr create --base main --title "chore: update checksums for vX.Y.Z" --body "Checksums for the X.Y.Z NIF artefacts."
```

Merge the PR, then merge `main` back into `dev` so the checksum file stays in sync.

The checksum file must be in the package so Hex.pm users can verify the downloaded NIFs.

## 7. Publish to Hex.pm

From an up-to-date `main` that includes the checksum commit:

```bash
git checkout main && git pull
mix hex.publish
```

---

## Key gotchas

- **Tag format**: Use `0.9.1` not `v0.9.1` - the `base_url` in `native.ex` is `releases/download/#{version}`, so the tag and version must match exactly.
- **Checksum before publish**: Always regenerate and commit the checksum file *before* `mix hex.publish`. Without it, users get integrity errors when installing.
- **`--ignore-unavailable`**: Avoid it on the download task. It turns a missing artefact into a silently incomplete checksum file.
- **Test run option**: The `workflow_dispatch` trigger on the release workflow has a `test_only` input that skips the `gh release upload` step, useful for testing the build matrix without creating a real release.
