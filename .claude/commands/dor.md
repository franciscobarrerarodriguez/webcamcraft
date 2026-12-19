---
name: dor
description: Definition of Ready gate. Run BEFORE building a feature to confirm it is ready to implement — scaffolds/validates the feature spec, checks acceptance criteria are concrete and testable, confirms the protocol facts it depends on are recorded, identifies existing modules to reuse, and surfaces ambiguities. Use when starting a new request/ticket, or when the user asks "is this ready to build?".
---

# /dor — Definition of Ready

A readiness gate, run **before** code. It does not write feature code. Its job is to make sure
the work is well-formed enough that `/qa` and `/dod` can later prove it done. The spec, not the
prose, is the contract.

## Steps

1. **Locate or scaffold the spec.**
   - Look for a feature spec for the current branch under `resources/qa/specs/<slug>.md` (create the folder if missing).
   - If none exists, copy `.claude/qa/feature-spec.template.md` to `resources/qa/specs/<slug>.md` (derive `<slug>` from the branch name) and fill in everything you can infer from the request. Tell the user what you scaffolded and what they must complete.
   - The spec is the artifact every later step keys off — never skip it.

2. **Check each acceptance criterion is testable.** For every `AC-n`:
   - Concrete and observable (a `cargo test` call + an assertion someone could write, or exact manual hardware steps + the expected observation), not a vibe ("feels fast").
   - Tagged with a kind (`unit` / `state` / `device-fake` / `manual`).
   - Independent enough to verify on its own.
   - Performance ACs carry a number and how it is measured (e.g. "window visible ≤ 300 ms after launch, release build, measured with `time`").
   - If an AC is too vague to become a test, mark it **NOT-READY** and propose a sharper rewrite.

3. **Confirm the protocol facts.**
   - Every control the feature touches (selector, payload layout, range, units) is recorded in `resources/research/obsbot-protocol.md` with how it was verified. A fact that is missing or marked unverified is a blocking question — capture it with the `tools/capture/` harness first (research only; nothing from it is linked into the app).

4. **Identify reuse before any new code is written.**
   - Name the existing module(s) the feature extends — the device layer, the protocol encode/decode, the state type, the UI panel — and the closest existing control to mirror. Copy that shape, don't reinvent.
   - Grep `src/` for an existing type or encoder covering the same control before adding one.

5. **Scope & blast radius.** Confirm the spec lists out-of-scope items and rollback. Flag changes to the IOKit/FFI layer, startup path (cold start), new dependencies, or anything that writes persistent camera settings as higher risk.

6. **Ambiguities.** List every open question that would change the implementation. If any is blocking, the verdict is NOT-READY.

## Output

```
# DOR — <feature>

Spec: resources/qa/specs/<slug>.md  (scaffolded | existing)

## Acceptance criteria
- AC-1  READY    <kind>  — <one-line note>
- AC-2  NOT-READY <kind> — too vague: <why> → suggested rewrite: <…>

## Protocol facts
- <control>: recorded & verified | ⛔ missing / unverified

## Reuse
- Extends: <module> — mirrors <existing control>

## Open questions (blocking marked ⛔)
- ⛔ <question>
- <question>

## Verdict: READY | NOT-READY
<one-line reason>
```

Be terse. Verdict is **NOT-READY** if any AC is untestable, any protocol fact it needs is missing,
or any blocking question is open. When NOT-READY, stop and let the user resolve — do not start implementing.
