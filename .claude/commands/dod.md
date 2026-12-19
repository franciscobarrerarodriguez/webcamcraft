---
name: dod
description: Definition of Done gate. Run BEFORE committing/opening a PR to decide GO/NO-GO. Default-to-rejection — a feature is NOT done until the full CI gate is green, every acceptance criterion maps to a passing cargo test (or a recorded manual hardware check), and the reviewer reports no Blockers. Use when the user asks "is this done?", "can I ship this?", or before a PR.
---

# /dod — Definition of Done

The final gate. **Default-to-rejection**: assume NOT done and demand runtime evidence to flip each
criterion to done. No green evidence → NO-GO. This skill runs checks and reports; it does not
fix code (hand failures back for fixing, then re-run).

## Inputs

- The feature spec at `resources/qa/specs/<slug>.md` (its `AC-n` list is the checklist).
- The working diff (`git diff --stat main...HEAD` plus uncommitted) to know what changed.
- If invoked by `/qa`, the `rust-reviewer` results are already available — reuse them instead of re-running.

## Automated gate (must ALL pass)

Run exactly what CI runs (`.github/workflows/ci.yml`) — cargo only:

| Check  | Command                                               | Autofix                                   |
| ------ | ----------------------------------------------------- | ----------------------------------------- |
| format | `cargo fmt --all -- --check`                          | `cargo fmt --all`                         |
| lint   | `cargo clippy --all-targets --locked -- -D warnings`  | `cargo clippy --fix --all-targets` (review the diff) |
| test   | `cargo test --locked`                                 | —                                         |

> `--locked` fails if `Cargo.lock` is out of date with `Cargo.toml`. That is a NO-GO, not a flake: run
> `cargo build`, commit the regenerated lockfile, and re-run the gate.

## Per-criterion gate (runtime-evidence-based)

For each `AC-n`, all must hold to mark it **COMPLIANT**:

1. **A covering test exists AND PASSED at runtime** in the `cargo test --locked` run above. No covering test → **UNTESTED** → NO-GO for that AC. A failing covering test → **FAILING** → NO-GO. (Use `qa-test-proposer` first if tests are missing.) A **hardware-only** AC is COMPLIANT only when the spec's Evidence section records the manual check (steps, camera firmware, observed result) for this build.
2. **The assertion is real** (see Assertion-Quality below) — a tautology / smoke-only test does not flip an AC to COMPLIANT.
3. **No Blockers from review.** The `rust-reviewer` run for this diff reports zero Blockers touching this AC.

A fix doesn't count until the suite is **re-run** and the covering test passes again. Never mark COMPLIANT from reasoning alone.

## Assertion-Quality reject list

An AC stays UNTESTED if its only "test" is one of these (a trivial test is worse than a missing one):

- **Smoke-only** — calls the function but only asserts `is_ok()`/`is_some()`, never the value.
- **Tautology** — asserts a value it just built, or expected bytes produced by the encoder under test (expected bytes come from `resources/research/obsbot-protocol.md`).
- **Mock-heavy** — asserts the fake device's setup, not the requests the code issued or the state it produced.
- **Implementation-coupled** — reaches into private fields instead of asserting the public result.

## Project-convention gate (not caught by linters)

- Every new or changed `unsafe` block has a `// SAFETY:` comment; every IOKit/CF object is released through a `Drop` wrapper.
- No `unwrap`/`expect` in non-test code beyond documented invariants; no blocking device I/O in the egui `update` loop.
- Nothing under `src/`, `Cargo.toml` or `build.rs` references `libdev`, `tools/` or the OBSBOT Center bundle.
- No new startup work, network call or analytics; any new dependency is justified in the PR body.

## Output

```
# DOD — <feature>

## Automated gate
- format  PASS|FAIL
- lint    PASS|FAIL
- test    PASS|FAIL   (<N> passed)

## Acceptance criteria
- AC-1  COMPLIANT — test: <path::name>  (passed at runtime)
- AC-2  COMPLIANT — manual: spec § Evidence (<date>, firmware <x>)
- AC-3  UNTESTED  — no covering test
- AC-4  FAILING   — <path::name> red: <reason>
- AC-5  PARTIAL   — covers the happy path; missing the unplugged / bad-payload case

## Convention audit
- unsafe/IOKit/boundary: <issue> | clean
- reviewer Blockers: <N>

## Verdict: GO | NO-GO
<one-line reason; list exactly what must change to flip NO-GO → GO>
```

Verdict is **GO** only when every automated check is PASS **and** every AC is `COMPLIANT`. Anything
else is **NO-GO**. Never soften a NO-GO; list the precise blockers so the fix is mechanical.
