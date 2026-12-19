---
name: qa
description: QA orchestrator. Run AFTER implementing a feature to drive the full quality pass in one shot — proposes/checks cargo tests, reviews the diff, then runs the Definition of Done gate and prints ONE consolidated report keyed by acceptance criterion. Use when the user says "QA this", "verify this feature", or before opening a PR.
---

# /qa — QA orchestrator

The glue that runs the QA lifecycle end-to-end. You stay the lightweight orchestrator: you
sequence the specialists, keep their noise out of the main thread, and synthesize. You do not
review/test inline — you delegate to the subagents, each with its own context.

This is a **desktop app driving real hardware**: `cargo test` asserts the pure logic with no camera
attached; behaviour only the camera can prove is a manual check recorded in the spec's Evidence section.

## Preconditions

- A feature spec exists at `resources/qa/specs/<slug>.md` with numbered `AC-n`. If it's missing, run `/dor` first to scaffold it — `/qa` needs the AC list to key everything.
- The code is implemented (this runs against the working diff).

## Sequence

Run these as subagents (Agent/Task tool). Stages 1–2 are independent — launch them concurrently; stage 3 consumes their results.

1. **`qa-test-proposer`** — map every `AC-n` to concrete `cargo test` cases or a manual hardware check (which exist, which are missing, exact file paths + the assertion). Optionally scaffold the missing failing tests if the user asked. Includes an Assertion-Quality audit so smoke-only/tautology tests don't count as coverage.
2. **`rust-reviewer`** — multi-lens + adversarial review of the diff (`unsafe`/FFI soundness, IOKit release, panics, UI-thread blocking, cold-start cost, the research-harness boundary, test-coverage-vs-AC). Collect Blockers/Warnings/Nits.
3. **`/dod`** — feed it the results above; it runs `cargo fmt --all -- --check` / `cargo clippy --all-targets --locked -- -D warnings` / `cargo test --locked` and emits GO/NO-GO per AC. Do not re-run the agents inside DOD; reuse what stages 1–2 produced.

## Consolidated report

Merge everything into one table the user can act on:

```
# QA — <feature>   (spec: resources/qa/specs/<slug>.md)

| AC   | kind    | test                    | review     | DOD        |
| AC-1 | unit    | ✅ <path::name>          | clean      | COMPLIANT  |
| AC-2 | state   | ❌ missing               | clean      | UNTESTED   |
| AC-3 | manual  | ✅ spec § Evidence       | ⛔ Blocker  | FAILING    |

## Reviewer Blockers
- <file>:<line> — <…>

## Gaps to close before PR
1. AC-2: add test at <path> asserting <…>
2. AC-3: fix <blocker>; re-run the manual check and record it

## Verdict: GO | NO-GO
```

Be terse. Surface only what blocks shipping. If everything is green, say GO and stop — the
report plus a clean `/dod` is the signal the feature is ready for a PR.
