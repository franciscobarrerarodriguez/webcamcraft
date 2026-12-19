# WebcamCraft

WebcamCraft (crate and folder `webcamcraft`) is a minimal, fast-cold-start native macOS replacement for OBSBOT Center: controls an OBSBOT Tiny 2 webcam over USB/UVC. It opens, finds the camera and connects — no sign-in, no device picker, no analytics.

## Response Format

- A personal reply style may be loaded from a git-ignored skill by hooks in `.claude/settings.local.json` (also git-ignored). It changes how replies are written, never what is built or any rule here.
- Verify information before making changes. Preserve existing code structures.

## Tech Stack

- Rust (edition 2024, stable toolchain), one cargo crate. Use `cargo` for everything, never `npm`/`npx`/`pnpm`/`yarn`/`bun` (the `enforce-cargo.sh` `PreToolUse` hook blocks them).
- eframe/egui for the GUI, IOKit through FFI for USB/UVC control, the `log` facade for logging.
- `tray-icon` + `winit` for the menu bar helper. It is the same binary, copied into `WebcamCraft.app/Contents/Library/LoginItems/WebcamCraft Menu.app` as `webcamcraft-menu`; that name (or `--menu-bar`) selects menu bar mode. The window app starts it after its first frame, and a LaunchAgent (`~/Library/LaunchAgents/local.webcamcraft.menu.plist`) starts it at login unless the user unticks "Start at login".
- Icons are drawn in Rust (`src/artwork/`), not imported: the menu bar glyph at runtime, the app icon by an ignored test that writes `resources/img/app-icon.png`.

## Architecture

- `proto` encodes and decodes bytes, `usb` talks to IOKit, `camera` runs the device on a worker thread, `ui` draws the window, `menu_bar` draws the status menu, `artwork` draws icons.
- Camera logic depends on the `usb::ControlTransport` and `usb::Connector` traits, never on `UvcInterface` directly. Unit tests drive `Session` and `Worker` with `test_support::FakeTransport`, which answers with captured camera bytes.

## Commands

- Run: `cargo run` (release build: `cargo run --release`)
- Tests: `cargo test --locked`
- Lint: `cargo clippy --all-targets --locked -- -D warnings`
- Format: `cargo fmt --all -- --check` (fix: `cargo fmt --all`)
- Hardware check (camera on USB; moves it, then restores it): `cargo test hardware -- --ignored --test-threads=1`
- App bundle with the menu bar helper and icon: `sh tools/make-app.sh` → `dist/WebcamCraft.app`
- Redraw the icon images: `cargo test renders_the_icons -- --ignored`
- Benchmark against OBSBOT Center (launches both apps 5 times each; needs the camera and `dist/WebcamCraft.app`): `python3 tools/benchmark/benchmark.py`, then `python3 tools/benchmark/chart.py` → `resources/img/benchmark.svg`
- **The CI gate** = `cargo fmt --all -- --check` · `cargo clippy --all-targets --locked -- -D warnings` · `cargo test --locked`. This list is the single source referenced by Git Flow, `/dod`, `/open-pr` and the PR template; all three must pass before every commit. CI runs it on `macos-latest` (`.github/workflows/ci.yml`).
- The `PostToolUse` hook `.claude/hooks/lint-after-edit.sh` runs `rustfmt` on every edited `.rs` file and then clippy with `-D warnings`; a red result comes back as a hook error to fix before moving on.

## Hardware protocol

- Protocol facts (USB ids, UVC extension-unit GUIDs and selectors, payload layouts, what each control does) live in `resources/research/obsbot-protocol.md`. Read it before touching device code. A newly learned fact goes there with how it was verified — never only in a code comment.
- `tools/capture/` is a research-only harness. It loads OBSBOT's proprietary `libdev.dylib` from the installed OBSBOT Center app to observe the traffic it sends. It must never be shipped, bundled or linked into the app: nothing under `src/`, `Cargo.toml` or `build.rs` may reference `libdev`, `tools/` or the OBSBOT Center bundle. The app talks to the camera only through its own IOKit code.

## Resources folder (never a docs folder)

- **Never create a folder named `docs`, `doc` or `documentation`, at any depth** (`resources/docs/` included). Every non-code file (feature specs, research, guides and runbooks, images, video, design files) lives under `resources/` at the repo root.
- Layout: QA feature specs in `resources/qa/specs/<slug>.md`; one guide or runbook as `resources/<slug>.md`; images in `resources/img/`; video in `resources/video/`; research in `resources/research/` (a bundle as `resources/research/<slug>/`).
- `.claude/hooks/block-docs-folder.sh` (`PreToolUse`) blocks a Write/Edit/MultiEdit/NotebookEdit into such a folder and a `mkdir` of one. cargo's own `target/doc/` is exempt. Its regression test: `bash .claude/hooks/block-docs-folder.test.sh`.

## Conventions

- **Cold start is the product.** Nothing runs at launch beyond opening the window and finding the camera: no network, no telemetry, no update check, no eager loading of features the user has not opened. Every new dependency must justify its cost in startup time and binary size in the PR body.
- **`unsafe`** only at the FFI boundary, each block with a `// SAFETY:` comment naming the invariant it relies on. Wrap every IOKit/CoreFoundation object in a type whose `Drop` releases it — never a bare `IOObjectRelease`/`CFRelease` on one path only.
- **No `unwrap`/`expect` outside tests**, except on an invariant the code just established, with an `expect("…")` message that states it. Device and IOKit failures are `Result`s surfaced in the UI, never panics. No panic may cross an `extern "C"` boundary.
- **Never block the UI thread.** USB/IOKit I/O runs off the egui `update` loop; the UI reads state and sends commands.
- Do not `#[allow(...)]` a clippy lint without a `reason = "…"` saying why; prefer fixing the code.

## Comments

**No comments in code**: Rust, C/C++, shell, TOML and YAML alike, doc comments (`///`, `//!`) included. A full-word name, a type and a small function carry the meaning.

- The only exception is the `// SAFETY:` comment on each `unsafe` block. clippy (`undocumented_unsafe_blocks`) fails the build without it.
- A camera fact goes in `resources/research/obsbot-protocol.md`, with how it was verified. The history of a change goes in the commit message or the PR body.
- A test function's name is its documentation.
- A lint exception carries its reason in the attribute: `#[allow(lint, reason = "…")]`.

## Rust declaration conventions

House declaration conventions for Rust. Only what clippy or rustfmt enforce is lint-enforced — this section is the source of truth for the rest.

1. **One public type per module file** where reasonable: a `pub`/`pub(crate)` `struct`, `enum` or `trait` gets its own file named after it in snake_case (`CameraState` → `camera_state.rs`). Its `impl` blocks, private helpers and small private supporting types stay beside it; a module's own error enum may stay in that module. `usb/ffi.rs` keeps its `#[repr(C)]` copies of Apple's header types together.
2. **Smallest visibility that works**: private by default, `pub(crate)` before `pub` (this is a binary crate).
3. **Function parameters**: at most 3 besides `self`, ordered alphabetically. Beyond 3, collapse them into one params struct (`SetZoomParams`) with fields ordered alphabetically. Exempt: signatures mandated by a trait (`eframe::App::update`, `Drop::drop`) and `extern "C"` declarations, which must match the C ABI.
4. **Alphabetical ordering where it does not fight rustfmt or meaning**: struct fields, enum variants, items inside an `impl` or `trait` (lint-enforced by `clippy::arbitrary_source_item_ordering`, which skips `#[repr]` types), plus struct literal fields and match arms whose order does not matter (by review). `use` order is rustfmt's job. **Never reorder** a `#[repr(C)]`/`#[repr(u8)]` type, explicit discriminants, or anything that mirrors a wire or ABI layout — byte order is the contract.
5. **Getters have no `get_` prefix**: `fn zoom(&self) -> u16`, not `fn get_zoom(&self)` (Rust API guidelines C-GETTER).
6. **Tests live next to the code** in a `#[cfg(test)] mod tests` at the bottom of the file they test. Cross-module tests go in `tests/`. Protocol encode/decode is pure and fully unit-tested without a camera attached.
7. **Full-word names, never shortened**: `context`, not `ctx`; `sequence`, not `seq`; `status`, not `s`; `REMO_ADDRESS_AI`, not `REMO_ADDR_AI`. Lint-enforced in part: `clippy::min_ident_chars` rejects one- and two-letter names (`id` and `ui` allowed), and `disallowed-names` in `clippy.toml` lists common short forms. Acronyms count as words (`crc`, `fov`, `hdr`, `usb`, `uvc`). A name copied from an outside spec or API keeps its spelling, so it can be searched there: Apple's IOKit/CoreFoundation symbols and struct fields (`p_data`, `w_len_done`), UVC constants (`CT_ZOOM_ABSOLUTE`, `PU_GAIN`, `SET_CUR`).

## Logging

- Never `println!`, `eprintln!`, `print!`, `eprint!` or `dbg!` in app code — clippy denies `print_stdout`, `print_stderr` and `dbg_macro`.
- Use the `log` facade (`log::debug!`, `info!`, `warn!`, `error!`). The log target already carries the module path, so a message never repeats it.
- Nothing above `debug!` inside per-frame code (the egui `update` loop, polling).

## Git Flow

1. Start every branch from an up-to-date `dev`: `git fetch origin`, then `git pull` `dev` before branching.
2. Branch naming: `feature/...` for features, `bugfix/...` for non-production fixes. Production bugs are the only exception — branch as `hotfix/...` extracted from `main`.
3. PRs target `dev`. The only exception is `hotfix/...`, which branches from `main` and PRs into `main`.
4. Commit per completed task, then squash the branch into a single commit before pushing. Commit subjects use gitmoji (`:sparkles:` feature, `:bug:` fix, `:recycle:` refactor, `:white_check_mark:` tests, `:zap:` perf, `:wrench:` config — full list in `/open-pr`).
5. Before opening a PR, run the CI gate (see **Commands**) and open it only once all pass.

## QA lifecycle

Three slash commands wrap a spec-driven quality flow. This is a desktop app driving real hardware: `cargo test` covers the pure logic (protocol encode/decode, state, parsing) with no camera attached, and CI has no camera. Behaviour that needs the device is verified by hand and recorded as evidence in the spec.

- **`/dor`** — Definition of Ready. Run **before** building: scaffolds/validates the feature spec, checks every `AC-n` is concrete and testable, and confirms which protocol facts and existing modules it builds on. Spec template: `.claude/qa/feature-spec.template.md`; specs live at `resources/qa/specs/<slug>.md`.
- **`/qa`** — orchestrator. Run **after** building: sequences `qa-test-proposer` (maps each AC → a `cargo test` case or a recorded manual hardware check) and `rust-reviewer` (multi-lens adversarial diff review), then runs `/dod`. Prints one report keyed by AC.
- **`/dod`** — Definition of Done. The GO/NO-GO gate, default-to-rejection: an AC is COMPLIANT only when a real covering test **passed at runtime** (or, for a hardware-only AC, the manual check is recorded in the spec). Runs the CI gate (see **Commands**).

Agents: `.claude/agents/rust-reviewer.md` (read-only reviewer; `unsafe`/FFI soundness, IOKit release, panics, UI-thread blocking, cold-start cost, the research-harness boundary) and `.claude/agents/qa-test-proposer.md` (read-only test planner with an assertion-quality audit). The QA lifecycle is **local only** — `rust-reviewer` runs when you invoke `/qa`, never automatically on a PR. GitHub Actions runs `ci.yml` and nothing else. PR checklist: `.github/pull_request_template.md`.

<!-- CODEGRAPH_START -->

## CodeGraph

In repositories indexed by CodeGraph (a `.codegraph/` directory exists at the repo root), reach for it BEFORE grep/find or reading files when you need to understand or locate code:

- **MCP tool** (when available): `codegraph_explore` answers most code questions in one call — the relevant symbols' verbatim source plus the call paths between them, including dynamic-dispatch hops grep can't follow. Name a file or symbol in the query to read its current line-numbered source. If it's listed but deferred, load it by name via tool search.
- **Shell** (always works): `codegraph explore "<symbol names or question>"` prints the same output.

If there is no `.codegraph/` directory, skip CodeGraph entirely — indexing is the user's decision.

<!-- CODEGRAPH_END -->
