# Feature spec — <feature name>

> The single source of truth for this feature. `/dor` validates it before build,
> `qa-test-proposer` maps every AC to a `cargo test` case (or a manual hardware check),
> `rust-reviewer` reviews the diff against it, and `/dod` refuses to pass any AC that lacks
> a test that PASSED at runtime or a recorded manual check. Keep it short. One file per feature.
> Lives on the feature branch.

- **Branch:** `feature/<slug>`
- **Issue / ticket:** <link or n/a>

## Problem

<1–3 sentences: what's broken or missing, and for whom. The "why", not the "how".>

## Acceptance criteria

> Numbered, concrete, independently testable. Each becomes ≥1 `cargo test` case, or — only when
> the camera alone can prove it — a manual check with exact steps. Prefer the form
> "**Given** <state> **When** <action> **Then** <observable result>". A criterion you can't
> turn into a call + an assertion (or steps + an observation) is too vague — split or sharpen it.
> A performance AC carries a number and how it is measured.

- **AC-1:** Given <…> when <…> then <…>. _(kind: unit | state | device-fake | manual)_
- **AC-2:** …
- **AC-3:** …

## Out of scope

- <explicitly excluded so review/tests don't chase it>

## Device surface (if any)

> The camera controls this feature reads or writes. Every fact here must already be recorded
> and verified in `resources/research/obsbot-protocol.md` — link the section, don't restate it.

- **Control(s):** <name> — UVC <standard control | extension unit selector>, <get | set>, range <…> (protocol doc § <…>)
- **Persistence:** <does the camera keep the value across power cycles? y/n>
- **UI:** <panel / widget that drives it; must not block the egui `update` loop>
- **Startup cost:** <none | what runs at launch and why it can't be lazy>

## Evidence (manual hardware checks)

> Filled in after building, for every `manual` AC. `/dod` reads this section.

- **AC-n:** <date> · camera firmware <x> · macOS <x> · steps <…> · observed <…>

## Risk & rollback

- **Blast radius:** <what could this break — the IOKit/FFI layer, cold start, persistent camera settings?>
- **Rollback:** <revert PR / reset the camera control to its default / n/a>

## Notes for reviewers

- <anything non-obvious: a firmware quirk, a deliberate trade-off, a known follow-up, a pattern reused from an existing control>
