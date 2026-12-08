# Shell Release Checklist

> The release shell owns pins, cache, and the workspace pointer. This rule covers the shell-specific
> checks. Family projects are `3rdparty/` submodules wired manually (R10); the gitlink is the version
> authority.

1. **Freeze the pointers.** `git submodule status` must show the intended commits for every
   `3rdparty/*` submodule; both the parent and each submodule working tree must be clean.
2. **Run the shell gates.** `bash scripts/check.sh` green; then the full set if a heavy change.
3. **Verify pinned inputs.** No drifted archive or checksum; no ad-hoc download.
4. **Verify the artifact.** Build from the tagged pointer; check the embedded version and output paths;
   never tag from a dirty tree.
5. **Record the release.** Add the changelog entry, the product decision id if one exists, and the
   rollback pointer (previous tag + artifact location).
6. **Rollback.** Check out the previous tag, restore the pointers, rebuild, re-run `check.sh`; never
   debug forward on a broken release.
7. **Bump discipline.** Each submodule bump is a standalone `chore(deps): bump <sub> <old>..<new>`
   gitlink-only commit (N13a); an unrelated in-flight change is never folded in.