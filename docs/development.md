# Vetorim | Development log

Maintainer action — optional Cargo fetch for macOS Metal dependencies. Other development continues.  
Desktop priority — Windows first, then native macOS, Debian and Ubuntu checks. Mobile deferred.  
Current work — Synchronize the reviewed desktop sources with GitHub at the maintainer’s request.  
Last approval — S15, independent workspace, source ZIP and authoring kit activity.
Latest approved Windows kit — target/VetorimPreview-S15/START.md.  
Functional review — APPROVED. Integrity review — APPROVED.  
Latest workspace verification — 131 quick tests and 98 assertions from thirteen retrieved workflows, build, formatting, Clippy, package graph and retrieval corpus passed.  
Public baseline — [c839fd7](https://github.com/AndreMurtaX/vetorim/commit/c839fd7add75f70ba0bfa71594791be4aa740f7c). This is the initial baseline. Consult GitHub for the current revision.

## Protocol

The continuous development request covers V01–V07. Proceed without a new confirmation between approved increments. Keep this summary current for Status.cmd. Planned work alone does not mean an agent is running.

1. Before editing, define the intended workflow, observable acceptance criteria and negative cases. Choose a small useful increment. Check for concurrent changes.
2. Run short, targeted tests, then build applications and check formatting, Clippy, the quick suite, package graph and retrieval corpus. See [README](../README.md). Investigate failures or timeouts without unbounded retries.
3. Two independent reviewers inspect the same revision in read-only mode. The functional reviewer tries to break workflows through input sequences, edge cases and integration. The integrity reviewer checks data loss, compatibility, persistence, coupling and violations of V01–V07. Each reports APPROVED or REJECTED with evidence and limitations. Keep verdicts independent.
4. Require both approvals and passing checks. Record failures, add regression coverage, correct defects and repeat both reviews. A missing vote is pending. Do not weaken acceptance criteria to obtain approval.
5. Update documentation, examples and retrieval material in English. Proceed immediately to the next eligible item. Record external blockers and work on independent items. Stop for essential decisions, a general blocker or completion. No publication, spending, destructive operations or security changes without applicable authorization.

## Current platform priorities

The maintainer prioritizes desktop development. Use Windows for the current implementation. Prepare native macOS, Debian and Ubuntu checks when the desktop backend is ready. Defer mobile development. Web playback remains a later acceptance target.

## Product acceptance

Author, save, reopen, edit and distribute an original playable 2D game and an interactive animation through Studio and CLI. Demonstrate comparable preview and Player behavior on desktop and web, with wgpu, lyon, Stage, Sprite, MovieClip, timelines, events, compiler and VM. Verify clean setup, authoring instructions and retrievable examples. Record platforms actually tested.

## Review history — 2026-12-25

### H — Editing history and close protection

Both reviewers approved by inspection. One drag equals one undo step. History is bounded to 50 edits and failed edits preserve redo. Only a successful source save updates the clean state. Pending inputs are processed before the close decision. Discard requires an explicit choice. Thirteen tests passed, including a hidden window and temporary saves. The discard prompt was not tested manually. Forced termination was outside H.

### E — Duplication and layer order

Criteria included unique IDs, remapped self-references, preserved external targets, consistent picking and selection, no empty operations at layer limits, the 512-object limit, valid coordinates, persistence and history. Both reviewers approved after 16 tests. The compiler took ownership of remapping references in J.

### T — Motion paths and timing

Tests covered endpoint dragging, visible handles, period limits, paused playback, saving, round trips and undo. The functional reviewer approved the first revision. The integrity reviewer rejected a drag split by pressing Shift. Ignore non-action keys before finalizing a gesture. The modifier regression covers Shift and Ctrl. Both approved after 19 tests. No manual GUI review.

### R — Recovery

Preserve the latest valid snapshot, never overwrite the original, handle invalid data and failed writes, isolate projects and never automatically restore discarded edits. The functional reviewer approved the first revision. The integrity reviewer found that unrelated JSON and leftover partial writes could affect recovery. Restrict filenames to positive 20-digit sequences and clean up only temporary files created by the operation. Both approved after 23 tests covering isolation, invalid snapshots, failed writes, cleanup and simulated interruption. No physical disk failure was simulated.

### J — Collectible game

Author targets in Studio and JSON. Compile an original game with score, elapsed time, victory and restart. Each target awards one point and stops intercepting clicks. Reject collection of other objects. Preserve old actions and source documents. Compare preview, saved content and exported playback. Cover overlap, pause and restart.

A test directory collision exposed the limitations of PID and clock-based names. Recovery tests now add an atomic counter and create each directory exclusively. The first review rejected two issues. Save notices obscured victory, and the fixture test did not export an edited scene. The status bar now prioritizes the game. A regression compares an edited preview, reopened JSON and fresh export through six collections, victory and restart with notices visible. Both reviewers approved by inspection after 28 tests. Manual GUI testing remains outstanding.

### EN — Standing language policy

The maintainer requested English throughout the project. The sole exception is direct interactive conversation. Preserve previous decisions and review history. Check English examples and IDs, generated exports, identifiers, comments, diagnostics, status display, documentation links and retrieval queries. Retain compatibility with saved scene data and recovery keys. Do not rewrite published history.

EN approved by both reviewers. All 28 tests passed, the three earlier JSON scenes passed CLI validation, the two example exports matched fresh builds byte for byte, and all nine retrieval records were verified. Old documentation paths link to the English pages. The old recovery key and draft ignore rule are retained.

### P — Desktop test preparation

Maintainer priorities include macOS on Apple Silicon and Intel and Linux on Debian and Ubuntu. Check all installed Rust targets without inferring native support. Provide one repeatable native test command to build and exercise CLI and Player without a graphics device, including a fresh export, a failed overwrite, a full game, restart and missing input. Report the actual host and include manual graphics checks as pending. Do not require a Windows shell on Unix hosts.

Both reviewers approved P for Windows headless verification. Windows ran a fresh build and export with 14 replay assertions. The full suite passed with 30 tests. The Apple Silicon, Intel macOS and GNU Linux Rust targets passed cargo check only. Native macOS, Debian and Ubuntu tests are deferred while Windows is the project focus. Consider pinning the bundled replay assertion count.

### H2 — Stage and nested motion

Support optional parent IDs with local translations and independent MovieClip clocks. Keep layer order separate from transform order. Reject missing parents, cycles and collectible parents. Preserve world positions when attaching and detaching in Studio. Verify nested motion, hit testing, click fallback to ancestors, drag and trajectory handles, undo, invalid deletion, round-trip source and exported playback. Keep legacy flat scenes compatible.

H2 first review. Integrity approved. Functional review found that duplicating a child near the stage edge used the local coordinate instead of the world coordinate. The editor now calculates a visible offset in stage space and applies it in parent space. A regression verifies selection, picking and undo at the lower-right corner.

H2 accepted after both reviewers approved by inspection. The first fix broke the existing fully offstage limit test. Restoring the inward step for offstage objects fixed the regression. Oversized shapes may remain clipped. All 36 tests and technical checks passed on Windows.

### P2 — Desktop animation replay

Verify nested motion in an exported animation using signed stage coordinates by object ID. Exercise independent pause, ancestor interaction, restart and negative coordinates. Reject missing or collected objects, malformed coordinates and incorrect positions with the line number. Check both the bundled example and a fresh CLI export on Windows. Preserve the existing game replay and dependency graph.

Both reviewers approved by inspection. The initial negative test used escaped text instead of a line break. After fixing the fixture, all 38 tests and all technical checks passed. The Windows native script verified 14 Fireflies assertions and 10 Balloon assertions on fresh exports. Both macOS targets and the shared GNU/Linux target passed cargo check from Windows. Native non-Windows execution and visible graphics checks remain pending. No publication.

### T2 — Multi-point motion

Keep existing round trips unchanged. Add up to 15 optional waypoints after delta with equal time per eased segment and an automatic return. Verify boundaries, pause, parent motion, one undo per right drag, cancel, removal, redo, timing changes, preview, source and export round trips, validation limits and a fresh replay. Show the path only while editing. Keep V07 unchanged. Check the Windows build, quick suite and corpus.

T2 initial review. Integrity approved. Functional review rejected undo during right-drag because a pending mouse move could start another edit and clear redo. The window now distinguishes a right press from continued motion. Studio ignores continuations after a shortcut ends the gesture. A regression checks source restoration, redo and the next press.

Both reviewers approved T2 after correction. Windows passed all 43 tests, the five checks and fresh CLI exports with 33 assertions across three replays. All three cross-target checks passed. Interactive mouse use on a visible window remains unverified.

### I — Author click controls in Studio

Bind a selected shape to toggle, play, pause or reset a moving object with keys 4 through 7 and a target click. Clear explicitly with 0. Preserve existing actions until explicitly cleared. Reject missing or static targets. Escape and preview changes cancel the operation. Check source selection, redo after a failed choice, preview and a reopened export. Preserve G, hierarchy, scripts and V07.

The maintainer requested an English GitHub landing page for the next commit. The root README was already in English locally. It now introduces Studio, Player and CLI, links to example sources and documents action assignment. Use the workspace root for the next commit. The ignored target directory holds a historical upload snapshot that predates the English edition.

Both independent reviews approved I by inspection. Windows passed 45 tests and all five technical checks. Verified all 15 README links, including two heading anchors, and validated six source scenes through the CLI. No interactive window test or publication was performed for this increment.

### A1 — Repeatable Studio authoring

Add a bounded text recipe to drive Studio edits without opening a window. Use the existing edit handlers. Accept only explicit actions and stage coordinates. Never let recipe text name files or invoke the shell. Write one new JSON only after successful edits. Refuse overwrite, invalid selections, malformed input, no changes and over-limit files. Start a two-target game and an interactive animation from empty.json, reopen and edit both, compile through the CLI and run Player replays. Check edit failures, preview parity, Windows native executables, cross-target compilation, documentation and retrieval.

Both reviewers approved A1 by inspection. Windows passed 49 tests, five technical checks and 42 native replay assertions, including both projects authored from scratch. All three cross-target checks passed. The outputs use exclusive creation. A storage failure during writing can leave a partial new file. Registry hostname resolution still prevents downloading wgpu and lyon.

### S1 — Ordered click programs

Support 1 to 16 sequential motion commands per click in source and precompiled scenes. Preserve legacy single-instruction JSON and the V05 and V07 boundaries. Keep collection a standalone action. Validate every instruction before playback. Reject empty statements, missing or static targets, mixed collection, nested instructions and excess length. Remap all self references on duplicate. Verify order, timing, preview and Player parity, old examples, source and compiled failures, and a fresh CLI export and replay.

Both independent reviewers approved S1 by inspection. Windows passed 52 tests, 5 technical checks and 50 replay assertions on six fresh exports. macOS Apple Silicon, macOS Intel and GNU/Linux passed workspace cross-checks from Windows. The new programs require a matching Player. Native non-Windows graphics and web playback remain unverified. No publication.

### S2 — Compose action sequences in Studio

Extend the existing assignment controls with an explicit append mode. Protect collection, reject missing or static targets and the 17th instruction, and preserve the entire previous program on cancellation or failed edits. Test undo, redo, duplication, preview, source persistence and Player execution. Provide matching recipe commands and update the English guide.

GPU dependency check. The session still cannot resolve index.crates.io. An isolated fetch manifest in the ignored target directory requests wgpu 27, lyon 1 and supporting Windows renderer crates. This is a provisional dependency selection. No workspace manifests or security settings changed.

S2 approved by both reviewers. Windows passed 54 tests and 53 replay assertions, including restart from an edited Signal scene. All three cross-checks passed. Physical Shift key input remains unverified. The maintainer ran the isolated Cargo fetch outside the session. Offline fetching with its lockfile now succeeds locally.

### G1 — Vector mesh and offscreen graphics

Use lyon in vector and wgpu in render, preserving V07. Render a native Windows offscreen stage with a background, ellipse, rectangle and triangle in paint order. Verify mesh indices, finite positions, shape bounds, empty scenes, stable colors, clipping and pixel overlap. Report actual adapter type. Keep the desktop GDI path intact until the renderer passes review. No web or other native platform claims.

G1 approved by both reviewers. Cargo resolved dependencies offline using the isolated lockfile as a seed, including pin-project-lite 0.2.19. The first offline resolution encountered a withdrawn older version. Clippy requested fixed-size chunks in the mesh test. After correction, Windows passed all five checks, 55 quick tests and the separate GPU test on NVIDIA GeForce RTX 3080 via Vulkan. Workspace checks passed for both macOS targets and GNU/Linux. Only Windows builds the wgpu backend.

### G2 — Desktop stage presentation

Share the GPU path between Studio and Player, retain GDI overlays and support explicit GDI mode. Prefer hardware and fall back on initialization, rendering or pixel transfer failure. Keep edits and input independent of renderer choice. Verify top-down transfer, colors, overlays, failure behavior, hidden desktop window and actual GPU rendering. Document the copy cost and avoid claims of direct presentation.

G2 approved by both reviewers. Windows passed 55 quick tests and both explicit graphics checks, including hidden-window input, top-down transfer, overlay drawing and a synthetic failure that triggered a same-frame GDI redraw. The adapter reported NVIDIA GeForce RTX 3080 via Vulkan. Four bundled replays passed 41 assertions after linking the new renderer. Both macOS and the GNU/Linux cross-checks passed. No physical display inspection, device loss test, performance claim or publication.

### G3 — Verify rendered scenes

Render actual exported animation and game frames through the Windows GPU path. Check interior pixels before and after time changes, interaction, collection and restart. Verify background, frontmost order and stage dimensions. Keep adapter-specific checks separate from the short offline suite and document reproducible commands.

G3 will expose pixel checks in Player replays. Keep normal replays adapter-free. Limit graphical replays to 64 rendered frames and reject malformed colors and out-of-stage coordinates before adapter initialization. Report mismatches with the line and actual color.

G3 approved by both reviewers. The 56 quick tests and technical checks passed. The explicit rendered_projects test and both executable replays passed on the RTX 3080 via Vulkan. There were 16 pixel checks and one score assertion. Both Apple targets and GNU/Linux passed cross-checks. These results cover stage output before overlays.

### G4 — Reuse geometry and static stage pixels

Keep at most one stage readback in the window renderer. Redraw overlays independently. Reuse local triangles when positions or colors change. Bound the geometry cache and validate size and shape before reuse. Check hits and misses, layer changes, collection, background changes, recovery from invalid geometry, equality with uncached rendering, overlay refresh and rendered projects. Report measured work avoided without assuming a frame rate.

G4 approved by both reviewers. Windows passed 57 quick tests, the five renderer tests including three explicit hardware tests, and the 17 rendered project assertions. All three cross-checks passed. Static stage requests drew once for 20 frames. Geometry tests built two meshes for two objects across 20 position and color updates. Frame rate is unmeasured.

### U1 — Studio command menus

Provide mouse access to common file, edit, shape, motion, click and playback commands using native Windows menus. Studio owns labels and mappings. Reuse the same input handlers and preserve the Player window and fixed stage dimensions. Verify a hidden menu window, command dispatch, invalid IDs, preview protections, assignment, undo and menu lifetime. Keep non-Windows builds working.

U1 first review. Integrity approved. Functional review rejected the elapsed time accumulated while the native menu blocks the window thread. WM_EXITMENULOOP now resets the time baseline for selection or cancellation. The hidden window simulates a five-second interval and verifies zero elapsed time on dispatch. A clock test verifies normal timing resumes immediately.

Both reviewers approved U1 after the timer correction. All five technical checks passed, including 60 quick tests. All seven renderer tests passed with hardware checks enabled. The hidden menu window verified command routing, lifetime and 900 x 582 client dimensions including the status bar. Physical mouse operation and high DPI remain unverified.

### C1 — Clean Windows build and distribution checks

Build from a fresh local source tree without reusing target artifacts, using the existing Cargo dependency cache. Verify real CLI and Studio authoring and standalone playback for an animation and game from working directories without the repository. Reject missing or stale files and avoid copying private drafts, recovery data or credentials. Record prerequisites, elapsed time, scope and limitations. Keep all preparation local.

The initial temporary path contained braces which Cargo interpreted as variables. Using the normal per-user Windows temporary directory for this process resolved the error. The offline cold build took 33.8 seconds with cached crate sources. Five bundled exports matched fresh CLI output. Copies of Studio and CLI authored and re-edited Catch and Signal. Isolated Player copies rejected missing scenes and then passed five and four assertions. The tests used the existing Windows host without opening a visible window.

C1 first review. Functional approved. Integrity rejected Python object equality because true and 1 compare equal. The export check now compares bytes normalized only for CRLF and surrounding JSON whitespace. Quick regressions cover boolean versus integer, integer versus decimal and line endings. Recoloring checks now compare sorted JSON serialization. The guide uses explicit PowerShell executable paths.

C1 approved by both reviewers on re-review. The second cold build took 32.0 seconds. All five strict export comparisons, nine standalone replay assertions, three export comparison regressions and 60 quick tests passed. The host retained its installed toolchain and cached crate sources.

### C2 — Portable Windows project folders

Add a local Player command to bundle a validated compiled project in a new directory with Play.exe and project.vplay only. A double click resolves the scene relative to the executable. Preserve the default Lake demo for the standard Player and explicit scene arguments. Test game and animation bundles, relocation, unrelated working directory, invalid inputs, missing sidecar, existing destinations and automatic replay. No publication or installation. Document the preview scope and matching Windows runtime requirements.

Both reviewers approved C2. The fresh Windows build and all three non-native cross-checks passed. The relocation test passed both project replays and explicit overrides. Two local previews in target/WindowsPreview passed 23 gameplay and position assertions and 17 additional rendering and score assertions on RTX 3080 Vulkan. The ignored target directory contains generated files only and is not a permanent installation. Neither Explorer launch nor another Windows host was tested. No publication.

### U2 — Select crowded layers

Make covered and offstage objects selectable in Studio without moving other layers. Expose forward and reverse selection through menus and shortcuts, provide clear selection feedback, and support exact ID selection in recipes. Verify empty scenes, wrapping, hidden objects, preview isolation and continuity of undo and redo.

U2 approved by both reviewers. All 64 quick tests, technical checks and all three cross-checks passed. The offstage indicator describes the bounding box. Physical keyboard and menu use were not tested.

### U3 — Position selected layers precisely

Add Home to center a selection and Shift+arrow keys to move by one stage pixel. Keep unmodified period controls. Add a recipe command to position a selected object by its top left on stage. Respect hierarchy, relative motion, layer order and coordinate limits. Reject impossible moves without losing redo. Check preview isolation, offstage recovery, duplicates, nested coordinates, save and reopen.

Both reviewers approved U3. Windows passed 67 quick tests, the three adapter-specific renderer checks, and cross-checks for three targets. Standalone Studio selected the Balloon badge by ID and placed it at (310, 260). The CLI compiled the edit. The actual Player verified three positions and two interior colors before motion, at 4100 ms and after restart on NVIDIA GeForce RTX 3080 via Vulkan. No physical keyboard or visible menu test.

### U4 — Edit a chosen motion destination

Allow a user to select and adjust an earlier motion destination without rebuilding the remaining path. Keep default right-drag behavior for existing users. Clearly indicate the active point and preserve neighboring points, duration and parent-relative placement. Test selection changes, cancel, append, undo and redo, out-of-range recipe input, preview and exported playback. Keep selection state outside source and compiled scenes.

U4 approved by both reviewers. Windows passed 70 quick tests, seven renderer tests including the marker checks, 57 replay assertions across eight fresh exports and all three cross-target checks. Physical mouse use remains unverified. Review identified a usability issue where placement of the current layer resets the chosen stop.

### U4b — Preserve destination focus

Keep the chosen stop when the same layer is nudged or centered. Check marker translation, a subsequent edit to that stop, switching to another layer and undo. Do not persist focus.

Both reviewers approved U4b. All 71 quick tests and the five technical checks passed. The status line identifies the selected stop even when its translated marker falls outside the stage. Clicking the shape again still starts a new selection. Keyboard and menu behavior were tested through input handlers, without manual interaction.

### T3 — Motion segment durations

Allow custom relative durations per leg including return while keeping the full period editable. Preserve old files and exact legacy sampling with no custom durations. Reject invalid counts, zero values and out-of-range data. Check boundaries, pause, restart, time scaling, authoring and undo, append and removal, export, replay and the retrieval guide.

T3 approved by both reviewers. Windows passed all 76 quick tests, the five checks and 63 native assertions across nine exports. All three cross-target checks passed. The RTX 3080 via Vulkan passed Orbit and Fireflies checks and four additional color assertions at the boundaries of the newly timed Tempo export. Short legs can fall between displayed frames. No manual keyboard test.

### T4 — Pause and step Studio previews

Add keyboard and menu controls to freeze preview, advance by exactly 100 ms and resume. Block scene clicks and elapsed time while paused. Stepping should always leave playback paused. Show elapsed preview time, keep the game score visible, and stop at victory. Restart and edit transitions must clear pause and reset elapsed time. Check preview-only behavior, history, saved state, weighted motion and game timing. Do not change Player controls.

T4 first review — functional REJECTED, integrity APPROVED. A recovery error could replace the pause indicator and animation clock. The revised warning preserves preview state, elapsed time and game score. Added a regression for dirty games and animations.

T4 revised review — both APPROVED. All 79 quick tests, five technical checks and three cross-checks passed. Seven explicit renderer tests passed on Windows with RTX 3080 Vulkan during the first review. Visible status width and manual input remain unchecked.

### T5 — Inspect from time zero

Enable a repeatable start for stepping. In preview, B or Playback must reset all clocks and game state to zero and hold there even after victory. Ignore B in edit mode. Preserve normal restart behavior, undo, source and Player. Verify dirty and clean documents, game replay, weighted boundaries and batched commands.

T5 approved by both reviewers. All 80 quick tests, five technical checks and three cross-target checks passed. Windows headless Studio, CLI and Player passed all nine export workflows including Tempo. No physical keyboard or visible window check.

### U5 — Native preview input verification

Exercise the Windows event path for preview shortcuts and menu dispatch using a hidden test window. Check the order of commands, key repeat suppression, menu clock handling and window cleanup. Avoid visible UI, real input injection, user file writes and production-only test switches. Keep native GPU and fallback checks passing.

U5 approved by both reviewers. The final mixed sequence passed with distinct adjacent commands. All 81 quick tests, seven explicit renderer tests including RTX 3080 Vulkan and GDI fallback, five technical checks and three cross-checks passed. The hidden-window fixture uses synthetic messages. Visible popup and physical keyboard checks remain open.

### U6 — Scene and object colors

Support exact #RRGGBB object and background colors through Studio recipes. Preserve existing color cycling and add a background palette shortcut and menu command usable on an empty stage. Check invalid syntax, missing selection, undo/redo, no-op history, preview isolation and source/export fidelity. Verify both colors as interior pixels on Windows. Update English examples, docs and retrieval data.

U6 approved by both reviewers. Windows passed 82 quick tests, five technical checks, all three cross-checks, 63 native replay assertions and the Dusk source and export comparisons. Two interior pixels from the exported Dusk scene matched on RTX 3080 Vulkan. Recipes use bare RRGGBB as # already introduces a comment. No new scene fields.

### U7 — Exact color entry in the graphical editor

Let creators choose precise stage and selection colors through the Windows UI. Reuse Studio's checked RGB edit and history path. Require a selection for fill. Cancel and preview must leave the document unchanged. Verify RGB channel order, initialization, errors, cancellation, no-op, undo and redo without opening visible dialogs during automated tests. Preserve the package graph and document manual checks.

U7 approved by both reviewers. Windows passed 84 quick tests, eight renderer tests including GPU and GDI, five technical checks and all three cross-target checks. Simulated picker responses covered cancellation, failure and exact RGB edits. Manual dialog interaction is pending. The existing windows-sys dependency enables common dialogs.

### U8 — Named source saves and exports

Offer Windows Save As and Export As commands while keeping S and E quick drafts unchanged. Use create-new semantics, no overwrite even after races, correct extensions, Unicode paths and no process working directory change. Cancel, invalid path, export and write failure must preserve dirty state. Only successful source saves clear dirty state. Reopen and validate source and compiled output. Use simulated dialog results and temporary paths in tests. Update instructions and manual checks.

U8 approved by both reviewers. Windows passed 86 quick tests, nine renderer tests, all five technical checks and all three cross-checks. A 33.5 s cold build reproduced five exports. Standalone Catch and Signal replays passed nine assertions. Windows file dialogs were simulated. Manual folder behavior remains unverified. A failed write can leave a partial new file.

### P2 — Linux offscreen GPU checks

Reuse the wgpu and lyon offscreen path and Player pixel assertions on GNU/Linux with Vulkan. Keep Windows backends and macOS headless checks working. Verify locked offline workspace checks for all four targets plus Windows GPU and replay tests. Document exact native checks and distinguish target compilation from actual device and window support. No external machine access.

P2 approved by both reviewers. The first Linux cross-check found unused Windows presentation cache code. Scoped that cache to Windows and tests. Linux Clippy with warnings denied and all three cross-checks passed. Windows passed 86 quick tests, five technical checks, nine explicit renderer checks and 17 Player assertions with RTX 3080 Vulkan. No native Linux execution.

### P3 — Experimental Linux Player window

Use X11 or XWayland for Linux Player presentation with the existing offscreen Vulkan stage. Support click, pause, restart, status and clean close. Check image layout, bounds, request size limits, key translation and repeat handling. Preserve Windows, macOS and headless commands. Require Linux cross-check and Clippy, quick tests and Windows replay regression checks. Document supported layouts and pending native checks. No external device access or production readiness claim.

P3 approved by both reviewers for experimental use. The initial offline dependency resolution attempted to select a withdrawn cached pin-project-lite version. Seeded the lock with Cargo-generated offline X11 entries, retaining every prior external version and checksum. Six external packages were added and the internal graph is unchanged. Moved the tests after implementation to satisfy Clippy. Linux Clippy, all three cross-checks, 88 Windows quick tests, five technical checks, eleven explicit renderer tests and 17 Player assertions passed. Native Linux input, window cleanup and display remain unverified.

### P4 — Native Linux hidden-window test

Provide an explicit Linux-only test of the actual Player window loop with a private unmapped window. Exercise stage pixels across upload boundaries, the status bar, click, key repeat, restart and close. Send synthetic events to the test window only. Bound test frames and avoid production test flags. Compile it under Linux Clippy, retain ordinary headless tests and record the native run as pending until executed.

P4 approved by both reviewers. Replaced fixed-size chunks with array chunks after Clippy feedback. Linux Clippy, 88 quick tests, all five technical checks and all three cross-checks passed. The local WSL inventory returned Wsl/E_ACCESSDENIED. No external machine was accessed. The Linux-only hidden test is compiled, not executed.

### P5 — Linux Studio guide overlays

Prepare selection rectangles, dotted motion paths and destination handles for the Linux host without changing Player pixels, source data or the cached stage. Clip at stage bounds and bound work for offstage shapes and long segments. Test channel order, clipping, overlay order, empty paths and buffer reuse on Windows. Check Linux compilation and update docs. Studio input and close handling follow separately.

P5 approved by both reviewers. The two overlay tests, all 90 quick tests, five technical checks, Linux Clippy, three cross-checks and 17 Windows Player assertions passed. The updated native test still requires Linux with X11 and Vulkan.

### P6 — Experimental Linux Studio input and close handling

Enable Studio on Linux with stage selection, left and right drags, keyboard editing, preview and numbered saves and exports. Preserve the shared authoring logic. Handle focus loss, status strip clicks, control and shift modifiers and repeated keys. Closing must consider the latest edits in the batch and require explicit discard for unsaved work. Unexpected destruction must not finish a recovery session. Test the portable input and close logic and cross-check Linux. Document missing menus, dialogs, keyboard layout assumptions and native validation steps.

P6 first review — functional APPROVED, integrity REJECTED. Extra modifiers could trigger discard. Now the full X11 state must be Shift alone except for conventional Lock and Mod2 toggles. Added negative checks for control, alternate modifiers and pointer buttons plus Ctrl and Alt combinations in the optional hidden test.

P6 revised review — both APPROVED. Windows passed 92 quick tests, five technical checks, all three cross-checks and Linux Clippy. The first revision also passed 15 explicit renderer tests and 17 Player assertions. The Linux-only hidden tests remain pending. Linux uses the base keyboard group, ASCII status text and keyboard commands without Windows dialogs or menus. The discard prompt pauses preview and recovery timers.

### P7 — Native graphics verification and macOS dependency check

Provide a single opt-in command to run native GPU, pixel and hidden-window checks on Windows or Linux. Fail on missing tests, missing display, unsupported hosts or unsuccessful commands. Prevent false passes when Cargo selects zero tests. Preserve the default headless runner. Record device evidence without treating software Vulkan as hardware acceleration. Probe Metal dependency availability outside the workspace manifests and proceed independently if unavailable.

P7 approved by both reviewers. Windows passed three runner tests and 15 renderer plus nine Player tests, reporting RTX 3080 DiscreteGpu Vulkan. All 92 quick tests, five checks and three cross-checks passed. Native Linux validation remains pending. The local cache lacks wgpu-core-deps-apple. The isolated Metal probe under target/macos-deps failed to resolve index.crates.io. An external Cargo fetch for aarch64-apple-darwin and x86_64-apple-darwin would unblock it.

### P8 — Native Linux Player bundles

Extend --bundle to Linux. Keep Windows naming and behavior. Create a new executable Play and adjacent project.vplay, never overwrite, apply executable creation mode only to the new copy and respect umask. Validate invalid input, names, relocation, missing sidecars, explicit overrides and both game and animation replays. Cross-check Linux, run Windows bundle tests and document native limitations.

P8 approved by both reviewers. All 92 quick tests, five technical checks, Linux Clippy and three cross-checks passed. On Windows relocated Fireflies and Orbit bundles passed 14 and nine assertions, respectively, plus both explicit overrides. Native Linux launcher execution, umask and filesystem behavior are pending.

### T6 — Exact motion timing and autoplay in Studio recipes

Add period and autoplay commands for the selected animated layer. Accept only decimal milliseconds within the existing range and explicit on or off. Preserve timing weights, stops, actions and history. Reject absent selection, static layers and malformed values. Test preview, restart, undo, no-op and source/export parity with an interactive example built from an empty stage. Update README and retrieval examples.

T6 approved by both reviewers. Windows passed all 12 recipe tests, 94 quick tests, five technical checks and 71 native replay assertions including eight Launch positions. Three cross-checks passed. Launch source and export timing matched. Native Linux and macOS remain pending.

### A1 — Rename layers and update references

Enable recipe rename on the selected layer. Reject invalid and duplicate IDs atomically, update exact parent and script references including self collection and multi-action programs, preserve unrelated IDs, ordering and geometry, and keep a single undoable step. Verify no-op, undo, redo, compilation, source and Player replay with named objects. Preserve the existing duplication API.

A1 approved by both reviewers. All 97 quick tests, five technical checks, three cross-checks and 77 native replay assertions passed. The renamed Orbit export retained nested motion and forwarded lens clicks. Only the edited source is updated. External replays require the new IDs.

### A2 — Direct recipe references by layer ID

Enable parent-id, bind-id and then-id for exact, case-sensitive targeting of covered and offstage layers without changing coordinate commands. Reuse editor validation and history, including cycle, target, collector and program limits. Test missing IDs, invalid actions, undo/redo, preserved stage position, export and replay. Update agent examples and documentation.

A2 approved by both reviewers. Windows passed all 16 recipe tests, 99 quick tests, five technical checks and 83 native replay assertions including six Relay checks. Three cross-checks passed. ID lookup affects authoring only. Runtime clicks still use the visible stage.

### R2 — Searchable recipe and replay examples

Extend the English offline retrieval corpus with curated executable recipes and matching replays, including source dependencies, without indexing drafts or generated output. Preserve the existing record schema and top-three search. Ensure focused queries retrieve the corresponding examples and existing queries remain useful. Verify every added workflow from the documented base source through Studio, CLI and Player with short tests and unique IDs. Keep the generated JSONL reproducible.

R2 approved by both reviewers. The 24-record corpus regenerated byte-for-byte. Seven retrieved workflows passed 39 assertions using the actual indexed snippets and project examples. All six technical checks, 99 quick tests and three cross-checks passed. The workflow records reference the required base scenes in examples. Orbit must be available alongside the index.

### G1 — Keyboard activation for interactive scenes

Provide a bounded optional keyboard binding on an object with a click program. Start with the four arrow keys. Use the existing compiled program without duplicating script text or changing the package graph. Preserve previous files and click behavior, reject ambiguous bindings, prevent repeated activation while held, and block activation while paused or after victory. Support Studio preview, recipes, Player and headless replay. Test authoring, duplication, clearing, restart, collection, save, export and legacy examples. Document compatibility and add a verified keyboard-controlled example.

G1 approved by both reviewers. Windows passed 102 quick tests, six technical checks, 48 assertions from eight indexed workflows, 16 renderer checks and nine Compass replay checks. Linux Clippy and three cross-target checks passed. The local target/WindowsPreview/Compass/Play.exe bundle passed the replay plus four additional Vulkan pixel checks on RTX 3080 for keyboard collection, restart and pause. The editable source is target/WindowsPreview/Compass.json. Physical keys and native Linux remain unverified.

### G2 — Timed collection challenges

Add an optional time limit for collection games, with an exact deadline in milliseconds. Keep untimed games and animation behavior intact. Show remaining time and distinguish victory from timeout. Freeze elapsed time, motion and click and keyboard input at timeout. Pause and Studio stepping must respect the deadline. Restart must restore the whole round. Include authoring and replay commands, validation of bounds and game applicability, compatibility checks and a playable example with winning and losing tests.

G2 first review — functional APPROVED, integrity REJECTED. Enabling a limit and starting preview in the same batch could charge editing time against the deadline. The final tick now checks the resulting source. Added coverage for the T shortcut, undo and redo followed by Space and the last millisecond around a pause.

G2 revised review — both APPROVED. All 106 quick tests, six technical checks, Linux Clippy and three cross-target checks passed. Nine retrieval workflows passed 66 assertions. The Windows Rush bundle passed 18 replay assertions and four additional RTX 3080 Vulkan pixel checks for start, timeout, blocked collection and restart. Source and launcher are under target/WindowsPreview. No physical input or visible graphics verification.

### A3 — Independent width and height controls

Allow exact width and height in Studio recipes and independent resizing by keyboard in both desktop editors. Keep existing uniform shortcuts. Preserve top-left position, child offsets, motion vectors, actions and history. Enforce existing scene bounds with no silent clamping for recipes. Test geometry, hit testing, undo, preview isolation and rendered pixels using a new example with non-square shapes.

A3 approved by both reviewers. All 107 quick tests, six technical checks, Linux Clippy and three cross-checks passed. Native Windows exports passed 116 replay assertions. Ten indexed workflows passed 72 assertions. The local target/WindowsPreview/Skiff/Play.exe bundle passed six replay assertions and seven Vulkan color samples. The editable source is target/WindowsPreview/Skiff.json. Physical shortcut input and native Linux remain unverified.

### V8 — Reusable polygon geometry for diamonds and stars

Add diamond and five-point star primitives. Use the same normalized vertices for picking, tessellation and GDI fallback. Preserve old formats and existing triangle behavior. Provide Studio controls and recipes. Check interior and exterior points including concave notches, non-square sizes, tiny sizes, nested translation, layer order, mesh reuse, source and export round trips and rendered pixels on Windows. Include interactive examples, RAG and platform notes. Keep the internal dependency graph unchanged.

V8 functional review rejected the Windows Ctrl+X and Ctrl+V shortcut collision. The host now suppresses both combinations including Ctrl+Shift. Regression checks cover plain, repeated and modified keys. First run passed 109 quick tests, 16 renderer tests, 122 Windows replay assertions and three cross-checks. Both reviewers must inspect the correction.

V8 approved independently by both reviewers after correction. All 110 quick tests, six checks, 17 renderer tests including hidden GPU and GDI windows, 122 Windows replay assertions, 78 assertions from eleven indexed recipes and three platform cross-checks passed. Beacon passed six interaction checks and seven pixel checks on RTX 3080 Vulkan. The local target/WindowsPreview/Beacon/Play.exe bundle passed six assertions before the Studio shortcut correction. Physical input and native Linux remain unverified.

### T7 — Selectable interpolation

Add per-track smooth and linear interpolation to recipes and Studio. Preserve exact legacy smooth sampling and omit the default from serialized data. Apply linear interpolation to every leg including return and preserve weighted timing, child translation, pause, reset and loop boundaries. Test malformed choices, selection, history, export, interactive playback and different positions at quarter-leg samples. Update English guidance, example and retrieval tests. Require the offline suite, Windows replay checks, cross-checks and both reviews.

T7 functional review approved. Integrity review rejected object-shaped easing values accepted by derived enum decoding. Reproduced the failure in motion_easing_format. Require a string and check both malformed object forms. Strengthened the independent smooth-path reference across 337 samples per path. Repeat both reviews and all checks.

T7 approved independently after correction. The reproduced malformed input test now passes. All 113 quick tests, six checks, 88 assertions from twelve indexed workflows, 132 Windows replay assertions and three cross-checks passed. The local target/WindowsPreview/Pace/Play.exe bundle passed ten interaction and seven RTX 3080 Vulkan pixel checks. Its editable source is target/WindowsPreview/Pace.json. Native Linux, macOS and physical shortcuts remain unverified.

### A4 — Open editable projects from Studio

Add a Windows File menu command and Ctrl+O to open an existing JSON scene without starting another terminal. Keep the current document intact on cancellation, invalid source, preview, unsaved or recovered changes. Validate before switching. Keep the process working directory stable. Reset history and selection on success and associate subsequent recovery snapshots only with the new project. Preserve existing CLI and non-Windows behavior. Use injected choices and temporary data for focused tests, verify shortcut and menu dispatch, run offline checks and cross-checks and update documentation and retrieval guidance.

A4 first review — integrity approved. Functional review rejected relying on OFN_NOCHANGEDIR for Open. The file dialog wrapper now restores and verifies the original directory after all outcomes. An isolated subprocess simulates folder changes for success, cancellation and failure in both dialogs. Studio keeps absolute startup paths for numbered drafts and recovery even if restoration fails. Repeat both reviews.

A4 approved independently after correction. All 116 quick tests, six checks, 19 renderer tests including hidden windows, and three cross-checks passed. Recovery isolation and simulated working directory changes passed. Physical dialog interaction remains unverified.

### A5 — New blank projects

Allow authors to start from the embedded empty scene via File → New, Ctrl+N and --new. Keep default startup and N preview stepping intact. Support --recover --new with its own recovery key. Reuse A4 protections for unsaved work and preview, clear history and queued edits on success and preserve the launch folder. Test a new document through authoring, save, reopen, export and simulated recovery. Check menu, keyboard routing on Windows and Linux, invalid arguments, English documentation, RAG, quick checks, isolated build and cross-checks.

A5 approved independently. All 118 quick tests, six checks, Linux Clippy and three cross-checks passed. The Windows isolated offline build took 33.1 seconds, reproduced five bundled exports and passed nine standalone assertions and three negative startup cases. Physical shortcuts and native non-Windows execution remain unverified. The integrity review identified a separate POSIX executable copy issue in the isolated runner.

### P8 — Portable isolated execution checks

Preserve executable modes when relocating the three freshly built desktop binaries. Reject non-executable inputs and destinations before launch, leave ordinary data copies unchanged and avoid permission changes to originals. Exercise positive and negative cases with temporary files, verify Windows isolation and bundles and describe POSIX host prerequisites without claiming native verification.

P8 approved independently. Simulated permission and collision tests passed. Windows relocated bundles passed 23 replay assertions plus override checks. Windows isolated offline build took 33.2 seconds and passed five export comparisons and nine standalone replay assertions. Native POSIX permissions still require verification.

### P9 — Local Windows authoring kit

Prepare a fresh local folder with Studio, CLI and Player, an English quick start, curated editable game and animation sources, companion replays, exports and the validated offline retrieval corpus. Run the copied tools away from the source tree. Recreate, reopen, modify, check, compile and play both examples and verify their packaged launchers. Use exclusive output creation, include no drafts or private files, refuse existing paths, use no shell command interpolation, avoid publication and distinguish a local debug preview from a release. Document use and check the complete inventory.

P9 approved independently. The local Windows debug kit is target/VetorimPreview with START.md, three authoring and playback tools, two editable scenes, two launchers, companion files and 31 offline retrieval records. Initial target/AuthorKit run passed. Reusing its destination failed without changing Rush.json. A second run after adjusting the guide path passed all 65 inventory entries and 56 edited and bundled replay assertions. The packaged Pace launcher also passed seven Vulkan pixels on RTX 3080. Searching the packaged guide returned workflow-pace. All six checks and 118 quick tests passed. Visible dialogs and execution on a separate computer remain unverified. No publication.

### P10 — Desktop preview and Player parity

Exercise the same Rush and Pace scenarios through Studio preview input and Player replay. Compare expected positions, timed victory and timeout, pause, restart, keyboard and click behavior. Preserve the editable scene, history and saved state. Keep Player and Studio independent, avoid changes to shipping dependencies, include regression cases for command timing and verify the fresh exports on Windows. Document the test boundary and update the isolated source inventory for any additional compile-time inputs.

P10 regression — an untimed Player resume consumed a paused interval, showing 1130 ms instead of 230 ms in the focused test. Discard elapsed time in untimed updates containing pause, resume or restart, matching Studio. Preserve the timed host rule that applies an elapsed interval before newly delivered gameplay input.

P10 approved by both reviewers. All 121 quick tests and six checks passed. Studio and freshly exported Player scenes matched all 28 shared Rush and Pace assertions. The 132 native Windows replay assertions passed. Linux and both macOS cross-checks passed. The new target/VetorimPreview-P10 local debug kit passed 65 file checks, 56 edited and bundled assertions and seven RTX 3080 Vulkan pixel checks for Pace. Previous kits remain unchanged. Physical interaction, visible presentation and native non-Windows runs remain unverified.

### P11 — Graphics verification for the Windows kit

Add a timed Rush pixel replay covering motion, collection, pause, timeout, restart and victory. Run both Rush and Pace pixel scripts against the copied launchers in an opt-in graphics check. Check adapter evidence, assertion counts and failure on a mismatched expectation. Keep the normal build headless and portable. Document logical versus visual coverage and update the kit guide, inventory and retrieval material. Preserve existing kit folders.

P11 approved independently. Both the default and graphics-enabled builds passed the 66-file inventory and 56 logical checks. The new target/VetorimPreview-P11 launchers passed 22 Rush pixels, four game states and seven Pace pixels on NVIDIA GeForce RTX 3080 DiscreteGpu Vulkan. The intentional wrong color was rejected with the exact coordinate and RGB diagnostic. All 121 quick tests and six checks passed. This does not measure visible presentation. An independent offline Metal probe still cannot resolve its dependencies. The local index rejected pin-project-lite 0.2.17 as yanked. No workspace dependency changes.

### P12 — Native Linux authoring kit preparation

Allow the local kit script to build on Debian and Ubuntu using the installed native Rust host. Reject unsupported or mismatched hosts and avoid collecting stale binaries from the default target directory. Preserve Windows filenames, use case-sensitive Play on Linux and provide Linux-specific startup, recovery and verification instructions. Check both layouts and failure cases on Windows, run the native Windows kit with graphics, cross-check Linux Rust targets and keep actual Linux execution explicitly pending. Preserve standalone bundles, offline RAG checks and fresh-folder protections.

P12 approved independently. Windows built for the explicit x86_64-pc-windows-msvc host, verified 66 files, 56 replay assertions, 29 pixels and four game checks plus a rejected wrong pixel in target/VetorimPreview-P12. The six technical checks, 121 quick tests, Linux Clippy and simulated layout and rejection tests passed. Native GNU/Linux execution remains pending.

### T8 — Reverse motion through the VM

Add a reverse instruction for an animated target. Preserve current position and pause state at dispatch. Reverse the track clock modulo the full period, including weighted legs and wraparound. Repeating reverse restores forward playback. Reset stops at time zero facing forward and restart restores original autoplay. Keep game time monotonic, preserve the 16-instruction bound and reject missing or static targets. Support Studio binding and append via Q and Shift+Q, recipes, remapping and arrow activation. Test nested movement, pause, reset, double reversal, large time intervals, serialized output, legacy scenes, fresh playback, RAG and cross-platform checks. Maintain all 28 package edges.

T8 first run passed the Rewind playback and focused reverse tests. Clippy rejected a redundant constant modulo in the large-interval test. Replaced the expression with its independently calculated expected phase of 2385 ms. No lint exceptions.

T8 approved by both independent reviewers. All 126 quick tests, six checks, 98 assertions from thirteen indexed recipes, 142 Windows replay assertions, Linux Clippy and three cross-checks passed. The target/VetorimPreview-T8 kit verified 68 files, 56 logical assertions, 29 pixels and four game states on RTX 3080 Vulkan, plus the intentional color failure. A separate target/WindowsPreview/Rewind/Play.exe bundle passed ten assertions. Its editable source is target/WindowsPreview/Rewind.json. Older Players cannot load the new instruction. Physical shortcut and native Linux verification remain pending.

### P13 — Capture a replay frame

Provide a Player command to save the final 900 × 540 stage of a successful replay as a new BMP on Windows and experimental Linux. Reuse the existing GPU stage path. Require an explicit output argument outside the replay language. Fail on an invalid replay, an existing output or an unsupported extension without overwriting data. Exclude status overlays. Check size, orientation, color channels, frame freshness after input and motion, source and output protection and unsupported host behavior. Verify fresh Rush and Rewind exports with the Windows adapter. Include a short English workflow and RAG guidance. Keep ordinary logical replay headless and the package graph unchanged.

P13 first graphics run passed both bitmap checks. Windows and Linux Clippy rejected constant chunks_exact calls in the encoder. Use fixed-size as_chunks views without lint exceptions. Added a regression checking that a cached last frame remains readable at the budget while advancing beyond that frame requires a new render.

P13 approved independently after the lint correction. All 127 quick tests, six checks, three platform cross-checks and Linux Clippy passed. Windows target/VetorimPreview-P13 passed 70 file checks, 56 logical assertions, 29 pixel probes, four game state checks and a rejected incorrect pixel. Rush and Rewind BMPs from freshly built scenes passed header, row orientation, channel, final-state, collision and input-preservation checks. Retained samples in target/Frames-P13 are 1,458,054 bytes each on RTX 3080 Vulkan. Native Linux capture and unsupported-host execution remain unverified.

### P14 — Save the paused Studio stage

Expose a Windows Studio File menu command and Ctrl+B for saving the stage while preview is paused or finished. Leave plain B inspection intact. Keep editing and running previews free of accidental captures. Reuse the renderer and the same BMP encoding and file protections as Player without an application dependency. No guide overlays. Handle cancellation, unsupported adapters, failure and existing names without changing scene, preview clock, score, selection, history, saved state or recovery. Verify injected dialog choices, frame bytes and shared output behavior, a GPU test on Windows, the portable checks, CLI regression, documentation and retrieval.

P14 initial integrity review approved. Functional review rejected an unhandled GPU panic during capture, particularly after a window fallback to GDI. Catch unwinding around the temporary renderer before opening any output. Inject a panic and check unchanged editor state, no file and successful retry. Both reviewers must inspect the corrected code. The initial target/VetorimPreview-P14 folder predates this fix.

P14 corrected revision approved by both reviewers. The final run passed 129 quick tests, six checks, three cross-checks, Linux Clippy and two focused Studio capture tests including a real RTX 3080 Vulkan render. The first integrated run passed 23 renderer, 11 Player and 80 Studio tests. The corrected target/VetorimPreview-P14b Windows kit verified 70 files, 56 logical checks, 29 pixels and four game states, the intended mismatch and two BMP exports. Native dialogs used injected choices. Unwinding panics are caught but process aborts and native driver crashes are outside that guarantee. No blanket protection against partial new files on disk failure.

### P15 — Isolated desktop source handoff

Prepare a local, explicitly inventoried source ZIP for native desktop checks on another computer. Include the 15 packages, lockfile, source, shader, build instructions, examples, guides, retrieval material and test scripts required for the desktop workflow. Exclude every unlisted path, draft, recovery directory, VCS metadata, registry cache, executable and credential. Reject redirected inputs and existing destinations. Validate safe relative paths and exact ZIP bytes, then extract to a temporary folder and run the offline quick checks there with the available Windows toolchain. Include concise native Linux and macOS headless instructions, graphics limitations, host prerequisites and a digest. Do not publish, transfer files to another device or claim native results without testing.

P15 first pass approved independently. The first source snapshot contained 130 files and passed all six checks in an isolated offline Windows extraction, including 131 quick tests and 98 assertions from thirteen retrieved examples. The functional reviewer identified a gap in the Linux handoff. START.md now gives the native kit build command and working directory before the Linux walkthrough. Rebuild the corrected snapshot and verify its digest.

P15 approved independently, including the corrected Linux instructions. The final target/Vetorim-Desktop-P15.zip contained 130 inventoried files, 216992 bytes. Fresh extraction passed all 129 quick tests, six checks and 98 retrieved assertions offline on Windows. Its bytes matched a second in-memory snapshot. Python and PowerShell agreed on SHA-256 4635f68e1402f6fc39e75163781e69f8013efe0f579b0cf00d51d0c5dbf4fbfc, also recorded in target/Vetorim-Desktop-P15.zip.sha256. The ZIP is a point-in-time source snapshot. No transfer or native non-Windows run occurred.

### CLI1 — Machine-readable scene inspection

Provide a read-only vetorim-cli inspect command emitting one versioned JSON document for validated .json source or .vplay export. Show layers in paint order with stable IDs, parent, local and world rest coordinates, dimensions, shape, color, motion, ordered actions and arrow binding. Include background, deadline and aggregate counts. Reject invalid inputs before emitting any report. Require identical results for a source and its freshly built export, including nested children before parents, motion and multi-action targets. Verify empty scenes, unknown extensions, malformed inputs and byte preservation. Keep CLI independent of engine and renderer, 15 packages and 28 internal edges. Update guide, corpus, authoring kit and native checks.

CLI1 first review — integrity approved. Functional review rejected object-shaped values for shape, key and op. Reproduced all three with Rush. Each incorrectly emitted 2139 bytes and exited successfully. Require strings in the shared enum readers, including secondary instructions, and reuse the bytecode opcode parser in the compiler. Regression checks require an error with empty stdout and unchanged files. The first target/VetorimPreview-CLI1 kit predates this correction.

CLI1 approved independently after correction. Each malformed Rush input now exits 1 with empty stdout. All 131 quick tests, six checks, 98 retrieved assertions, 142 Windows playback assertions, three cross-checks and Linux Clippy passed. The target/VetorimPreview-CLI1b Windows kit passed the 70-file inventory, source and export inspection comparisons, 56 logical assertions, 29 pixels and four game checks, the expected negative color test and the two BMP capture cases. The only Cargo.lock change is the direct use of the already locked serde_json by the CLI. Refresh the source archive in a fresh path to include the approved command and strict readers. Require all 130 files, the normal isolated offline checks and independent digest verification.

The refreshed source snapshot target/Vetorim-Desktop-CLI1b.zip passed 131 quick tests, all six offline checks and 98 retrieved assertions after extraction. All 130 files matched an independent snapshot. SHA-256 c3093fa624da55f4ea1160bc128c39c58d8be998597ecf9f9c2eb333b843bde9 is recorded beside the archive. The original P15 ZIP is unchanged. No remote transfer.

### S15 — Show separate verification activity

During isolated source checks the original workspace dashboard displayed only the preceding validation result. Report live progress and final pass or failure for source archive and authoring kit commands separately from normal workspace checks. Use bounded state files in target, distinguish a live worker from stale records and avoid implying continuous agent execution. Keep output English, never enumerate unrelated processes or expose user paths in reports, preserve ordinary validation and exclude reports from the ZIP and kit. Test active, interrupted, failure and success states, including a real source build and kit run.

Initial functional review APPROVED. Integrity REJECTED raw filesystem errors in the dashboard and both reviewers identified a Windows-only Studio filename. Use a fixed English diagnostic and select the native executable suffix. Cover simulated errors and both paths before repeating both reviews.

Repeat functional and integrity reviews APPROVED the corrected dashboard. Five dashboard tests and two archive tests passed. Each task was observed running independently. Workspace and fresh offline extraction passed all six checks with 131 quick tests and 98 assertions across 13 examples. The 70-file Windows kit passed 56 logical assertions, 29 pixels and four game checks on RTX 3080 Vulkan, two BMP checks and the wrong-color rejection. The local 132-file source ZIP matched a second snapshot before this entry. SHA-256 46cf7bd3c3a0350cb72436ac4bedc94ec3a6028bedd9a7325cb6c084667bc9f1. Reports are local only. Native Linux and macOS execution remains pending.
