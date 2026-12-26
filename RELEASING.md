# Releasing

1. The version in `Cargo.toml` (`cargo check` writes it to `Cargo.lock`),
   `scripts/notices`, which names it too, and
   the entry in `CHANGELOG.md`, `## VERSION (DATE)`. Merge.
2. A rehearsal, which builds everything and publishes nothing:
   `gh workflow run release.yml`.
3. `git tag vVERSION && git push origin vVERSION`: the release workflow runs
   CI, builds the archives and makes the GitHub release.
4. The conda package: the version and the checksums (`SHA256SUMS`) in
   `recipes/pandoc-xref` of
   [pandoc-forge/filters](https://github.com/pandoc-forge/filters).

It is not on crates.io: it takes panir by commit, and waits for a release of
it there.
