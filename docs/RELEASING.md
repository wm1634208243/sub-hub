# Releasing SubHub

Short checklist for cutting a GitHub Release from `main`. Users install via `install.sh` or the panel updater; both expect tagged Release assets with GitHub `sha256` digests.

## Regular release

1. **Land the change on `main`** via PR. Wait for the `CI` workflow (fmt, Clippy, tests, release build) to pass.
2. **Bump versions together** in the release PR or commit:
   - `Cargo.toml` / `Cargo.lock` `version`
   - README version badge / title if present
   - `.github/release-notes/vX.Y.Z.md` (required; non-empty)
3. **Write release notes** before tagging. First line becomes the GitHub Release title (markdown H1). Include a compare link, e.g. `https://github.com/wm1634208243/sub-hub/compare/vA.B.C...vX.Y.Z`.
4. **Tag after merge** (annotated preferred):
   ```bash
   git checkout main && git pull
   git tag -a vX.Y.Z -m "vX.Y.Z"
   git push origin vX.Y.Z
   ```
   The tag must match `Cargo.toml` (`v2.6.13` ↔ `version = "2.6.13"`). Release CI fails fast if notes are missing or the version mismatches.
5. **Watch** [Rust Release CI/CD](https://github.com/wm1634208243/sub-hub/actions/workflows/release.yml) until green (~10–15 minutes).
6. **Verify the GitHub Release**:
   - Four binaries: `subhub-linux-amd64`, `subhub-linux-arm64`, `subhub-darwin-arm64`, `subhub-darwin-amd64`
   - `SHA256SUMS` attached
   - Each asset has a `sha256` digest in the API
7. **Smoke a canary host**: `bash install.sh update` or panel in-place upgrade; confirm `/api/health` (or the UI) reports the new version.

## Hotfix (patch)

Use a patch bump (`vX.Y.Z` → `vX.Y.Z+1`) for urgent production fixes (example: `v2.6.12` region false-grouping).

1. Minimal PR: fix + regression test in the failing module; avoid unrelated README or UI churn.
2. Notes focused on the fix, impact, and compare link to the previous tag.
3. Same tag → CI → asset verification steps as a regular release.
4. Prefer canary `install.sh update vX.Y.Z` before broad announcement.

## Dry-run / tooling notes

- `workflow_dispatch` on Release CI runs test + matrix builds **without** publishing (no tag).
- Source builds via `install.sh` are opt-in only: `FORCE_SOURCE_BUILD=1` (tagged installs fail closed if the Release download or digest check fails).
- Intel macOS builds use the `macos-15-intel` runner pin; if GitHub retires it, update the matrix in `.github/workflows/release.yml` before the next tag.
- Do not leave long-lived **draft** releases in the repo; they clutter `GET /releases` and confuse updaters that do not filter drafts.
