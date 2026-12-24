## Summary

Describe what this pull request changes and why.

## Related issue / ADR / spec

- Closes #
- Spec / ADR:

## How it was verified

- [ ] `cargo fmt --all --check`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo test --workspace`
- [ ] `pwsh -File scripts/check_repo_hygiene.ps1`
- [ ] Additional checks (describe: real-data tests, launcher smoke check, screenshots with non-asset test data, etc.)

## Clean-room and legal checklist

- [ ] No game assets, saves, binaries or extracted files are added.
- [ ] No original Terraria C# code or mechanically translated code is added.
- [ ] New behaviour is documented in `docs/specs/` or `docs/reference/` when applicable.
- [ ] Documentation and comments are in English.
- [ ] New dependencies have permissive licenses and are justified if applicable.
- [ ] A checkpoint was added to `docs/LEDGER.md` for significant stages.
