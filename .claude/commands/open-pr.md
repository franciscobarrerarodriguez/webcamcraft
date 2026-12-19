Commit the current work and open a pull request following the webcamcraft Git Flow. Run the CI gate first.

Arguments: $ARGUMENTS (optional free-text describing the change; if omitted, infer from the diff)

Git Flow rules:

- Branch from an up-to-date `dev`. Naming: `feature/...` (features), `bugfix/...` (non-prod fixes).
  Production bugs are the only exception: `hotfix/...` branched from `main`.
- PRs target `dev`. The only exception is `hotfix/...`, which targets `main`.
- Commit subjects use gitmoji: `:sparkles:` feature, `:bug:` fix, `:recycle:` refactor,
  `:white_check_mark:` tests, `:memo:` docs, `:lipstick:` style, `:zap:` perf, `:wrench:` config,
  `:heavy_plus_sign:` / `:heavy_minus_sign:` add / remove a dependency.

Steps:

1. Inspect state: `git status`, `git branch --show-current`, `git diff` (staged + unstaged).
2. Determine the base branch:
   - On a `hotfix/...` branch → base is `main`.
   - Otherwise → base is `dev`.
3. If currently on `dev` or `main` (i.e. no working branch yet):
   - `git fetch origin` and fast-forward the base.
   - Ask the user for the branch type (feature/bugfix/hotfix) and a short slug if it is not obvious from the change,
     then create `git switch -c {type}/{slug}` from the correct base.
4. Run the CI gate locally and STOP if any fails — fix or report, do not open the PR.
   webcamcraft is a cargo-only repo:
   - `cargo fmt --all -- --check`
   - `cargo clippy --all-targets --locked -- -D warnings`
   - `cargo test --locked`
5. Stage and commit:
   - `git add -A` (or only the relevant files if the tree has unrelated changes — confirm with the user).
     Never stage anything built by `tools/capture/` (binaries, dylibs, captured traffic dumps).
   - One gitmoji commit with a concise imperative subject and, if useful, a short body. No co-author trailer
     (the empty `attribution` in `.claude/settings.json` already enforces this).
6. Push: `git push -u origin HEAD`.
7. Open the PR with `gh pr create --base {base}`. Keep it SHORT:
   - Title: gitmoji + max ~60 characters, plain words, says WHAT changes. No "—" clause, no
     version number. Good: `:sparkles: Zoom slider drives the camera`.
   - Body: max ~5 short bullets — what changed · why (one line) · new dependency / entitlement / camera
     permission (one line each, only if any) · gates with real counts. No diff restating, no file list, no history.
     Use the shape of `.github/pull_request_template.md`.
8. Print the PR URL.

Do not push or open the PR if the gate is red. Do not target `main` unless this is a `hotfix/...`.
