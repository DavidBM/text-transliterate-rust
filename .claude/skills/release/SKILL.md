---
name: release
description: Release the text-transliterate crate - choose the version from the output-stability policy, finish the changelog, run every check, commit, push, tag, and publish to crates.io from the tagged commit. Use this whenever the maintainer asks to release, publish, cut or tag a version, bump the version number, or "ship" the crate, and before changing the version in Cargo.toml for any reason.
---

# Releasing text-transliterate

People pin exact versions of this crate and store its output. A release is
therefore a promise about what changed, and a version that is published
cannot be taken back. Work through the steps in order and stop at the first
one that fails. Publish only when the maintainer has asked for this release
in this conversation.

## 1. Decide the version

Compare with the last tag (`git describe --tags --abbrev=0`):

| What changed since the last tag | Version |
| --- | --- |
| `tests/data/output-digests.tsv` differs, or a public item or Cargo feature was removed or changed | major |
| New API, or characters that had no mapping now have one, with no digest of an existing profile changed otherwise | minor |
| Neither | patch |

```sh
git diff "$(git describe --tags --abbrev=0)" --stat -- tests/data/output-digests.tsv
```

The digest file is the evidence for the Output section of the changelog. If
it changed and the changelog does not say what changed, find out before you
go on (`DUMP_OUTPUT`, described in `tests/snapshot.rs`).

Tell the maintainer which version you chose and why, in one sentence.

## 2. Finish the changelog and the version strings

- In `CHANGELOG.md`, turn `## Unreleased` into `## X.Y.Z (YYYY-MM-DD)` with
  today's date. Remove the line that announces the next version. Every
  release has an **Output** section, and it says `No change.` when nothing
  moved.
- Set `version` in `Cargo.toml`.
- On a major release, update `version = "N"` in the dependency snippets of
  `README.md` and `src/lib.rs`, and add an "Upgrading to N.0" section to the
  README.
- Refresh the two lock files that name the crate:

```sh
cargo metadata --format-version 1 --manifest-path benchmarks/compare/Cargo.toml > /dev/null
cargo metadata --format-version 1 --manifest-path proofs/no-panic/Cargo.toml > /dev/null
```

## 3. Check everything

```sh
tools/check.sh
cargo publish --dry-run --allow-dirty
```

Every line of `tools/check.sh` has to say `ok`. A check that could not run
counts as failed: install what it asks for. If the conversion loop or the
tables changed since the README's figures were measured, run
`benchmarks/measure.sh` first (see `AGENTS.md`, "Measuring speed").

## 4. Commit

Keep the work and the version change apart, so the history shows what the
release contains:

1. Commits for the work, each with a message that says what changed and why.
2. One last commit, `Prepare text-transliterate X.Y.Z`, with `Cargo.toml`,
   the two lock files, the changelog heading, and the version strings.

Stage files by name with `git add <paths>`. Do not use `git stash` to split
a working tree: with a rename staged it once wrote conflict markers into a
source file. Build before each commit (`cargo build && cargo test`).

## 5. Push and wait for CI

The default branch is `master`.

```sh
git push origin master
```

If `origin` is an HTTPS remote without credentials, push to the SSH address
and then update the remote-tracking branch:

```sh
git push git@github.com:DavidBM/text-transliterate-rust.git master
git fetch origin
```

Wait for the CI run of the pushed commit and read its result:

```sh
gh run list --repo DavidBM/text-transliterate-rust --limit 1
gh run watch <run id> --repo DavidBM/text-transliterate-rust --exit-status
```

Do not tag or publish until every job has passed. If one fails, fix it with
a new commit and start again from step 3.

## 6. Tag, then publish from the tag

The published crate records the commit it was built from, in
`.cargo_vcs_info.json`. Reviewers compare that with the tag, so the two have
to name the same commit. That holds when the tag exists first and the
working tree is exactly that commit.

```sh
git tag -a vX.Y.Z -m "text-transliterate X.Y.Z"
git push git@github.com:DavidBM/text-transliterate-rust.git vX.Y.Z

test -z "$(git status --porcelain)"          # nothing uncommitted
git describe --exact-match --tags HEAD        # prints vX.Y.Z
cargo publish                                 # never with --allow-dirty
```

## 7. Verify what was published

```sh
cargo search text-transliterate --limit 1    # shows X.Y.Z
git rev-parse "vX.Y.Z^{commit}"
curl -sL https://static.crates.io/crates/text-transliterate/text-transliterate-X.Y.Z.crate \
  | tar -xzO text-transliterate-X.Y.Z/.cargo_vcs_info.json
```

The `sha1` in the last output has to equal the commit of the tag.

## 8. Report

Tell the maintainer the version, the commit, that CI passed, that the crate
is on crates.io, and that the tag and the published crate name the same
commit. If any step did not happen, say which and why.

## If something goes wrong

- **CI fails after the push:** nothing is published yet. Fix forward.
- **The tag is pushed and `cargo publish` fails:** fix the cause. If the fix
  needs a new commit, delete the tag locally and on the remote, and tag the
  new commit, because nothing was published under the old one.
- **A published version is wrong:** it cannot be replaced. Release the next
  patch or major version with the fix, and say in the changelog what was
  wrong. `cargo yank` only when the maintainer asks for it.
