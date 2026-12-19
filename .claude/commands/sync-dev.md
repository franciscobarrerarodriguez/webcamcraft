---
description: Reconcile dev with main after hotfixes (merge main into a dev-up-to-main branch, PR into dev with a merge commit).
---

# /sync-dev — bring `dev` up to date with `main`

Use after hotfixes have been merged directly into `main` and `dev` has fallen behind.

## Steps

1. Ensure `dev` is current: `git fetch origin --prune`, then `git switch dev && git pull --ff-only origin dev`.
2. Delete any prior reconciliation branch:
   - local: `git branch -D dev-up-to-main` (ignore if absent)
   - remote: `git push origin --delete dev-up-to-main` (ignore if absent)
3. Create the branch from `dev`: `git switch -c dev-up-to-main`.
4. Merge `main` with a real merge commit (NEVER squash): `git merge --no-ff origin/main`. Resolve any conflicts preserving BOTH dev's features and main's hotfixes; commit the merge.
5. Push and open a PR into `dev`: `git push -u origin dev-up-to-main`, then `gh pr create --base dev --title ":twisted_rightwards_arrows: Sync dev with main"`.
6. Verify every GitHub Action passes: `gh pr checks <pr> --watch`.
7. Once all green, merge into `dev` with a MERGE COMMIT (not squash): `gh pr merge <pr> --merge`.

## Rules

- Always a merge commit, never squash — preserve the hotfix history on `dev`.
- Never force-resolve conflicts blindly; keep both sides' intent.
