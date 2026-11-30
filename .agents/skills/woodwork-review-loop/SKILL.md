---
name: woodwork-review-loop
description: Use after pushing a Woodwork pull request - waiting for CI and CodeRabbit, fixing failures, answering every review thread, until the maintainer merges.
---

# CI and review until it is merged

## CI
- Two workflows run on a PR: `PR checks` (base branch, issue line, picture line: fix the
  description, not the code) and `build` (fmt, clippy, unit tests, wasm build, end-to-end tests
  against the SolidCraft CLI named in `.github/workflows/build.yml`).
- Wait with `gh pr checks <N> --watch`, not your own fast polling loop.
- A red check: read the log (`gh run view <id> --log-failed`), reproduce it locally, fix the
  cause. Never loosen a test or an expected value to get green.
- Batch fixes into one push: every push restarts CI.

## CodeRabbit
- It reviews when the PR is opened or marked ready (not on every push; ask again with a
  comment `@coderabbitai review`). Its pre-merge checks (docs updated, test for the change,
  fulfils the issue, help links) are warnings worth fixing.
- Answer every thread: fix it, or reply in one line why not (it learns from the reply). Check
  each finding against the current code yourself; a push doesn't resolve an old one.
- Fix wrong results, crashes and missing tests. Decline extras the issue doesn't need and say
  they can be a follow-up.
- Post replies from a file (`gh api ... --input reply.json`), then read the post back.

## Conflicts
Merge the latest `origin/develop` into the branch, or rebase and push with
`--force-with-lease`. Never force-push someone else's branch.

## Done
Green, every thread answered, description still true. Then stop: the maintainer merges.
Don't merge, don't approve your own PR, no "still waiting" comments.
