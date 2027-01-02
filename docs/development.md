# Vetorim | Development log

Maintainer action - None required for the 3D07 source changes.
Desktop priority — Windows first, then native macOS, Debian and Ubuntu checks. Mobile deferred.  
Current work - 3D07 direct manipulation and AppKit preview history.
Next - Evaluate a chooser for earlier 3D snapshots.
Last approval - 3D07 AppKit history correction for publication.
Workspace Studio — target/debug/vetorim-studio.exe. The portable VS66 copy predates VS68 and later language work.
Latest approved Windows kit — target/VS138-bf39f62b6ea64e5297aee90592bc394d/START.md.  
3D07 functional and integrity reviews - APPROVED by both reviewers.
Latest workspace verification - 438 Rust tests passed, six ignored and 22 separate Ember Run tests passed on Apple Silicon.
Public baseline - [5ef3423](https://github.com/AndreMurtaX/vetorim/commit/5ef34232b5a3359ada849f9d9dea5b9b1a377bb2) through 3D07 mouse controls. Hosted macOS is manual.

## MAC01-R1 - Physical Apple Silicon verification

The initial physical Mac run passed native, Ember Run, gallery and Chrome checks. Safari passed the replay and control checks but failed three display samples. The six retained PNGs show consistent display gamut clipping and one Starlock sample near a highlight at reduced scale. Color projection accounts for both Tidepost and Starlock flat colors. The original Starlock point still fails on all three reduced captures.

The physical rerun passed all five groups with input fingerprint 88f156cec44e938fdb2045c330de94e08ddbe5c788ead76db744c3cd167aeca9. All 38 Python tests, 419 native tests, 27 replays, three Metal checks, 22 Ember Run tests and 21 gallery captures passed. Chrome and Safari each passed 92 assertions and 24 digest comparisons. Safari 27.3.1 also passed 30 control states and 18 original file comparisons. All six Canvas colors and six display references matched exactly on the first native-size captures. Both reviewers independently APPROVED publication. Physical pointer delivery, audio and hosted Safari remain separate from this evidence.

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

The maintainer requested a one-time GitHub synchronization. Verified 132 source files in the desktop clone, pushed main without force and confirmed 5441a62 and the English README on GitHub. No builds or recovery files were included.

### T9 — Inspect a preview at a chosen time

Ctrl+0 through Ctrl+9 in Studio preview restart and pause the whole scene at 0–90 percent of the round deadline, otherwise the selected motion period or the longest period if the selection has no track. Round down to whole milliseconds. Without a duration leave the scene untouched. Recompute from the initial state without replaying input. Show the chosen time. Preserve editing, history, saved data and Player behavior. Check weighted motion against a fresh engine, a finished game, pause and resume, missing duration, input modifiers and repeated keys. Run focused tests, workspace validation and desktop cross-checks.

Both initial reviews REJECTED the missing exact elapsed time when a recovery warning replaced the paused game status. Share the paused game clock between normal and warning output. Require the warning, score, pause state and 4500 ms together after Ctrl+9, plus exact milliseconds in an untimed game.

Repeat functional and integrity reviews APPROVED. The six workspace checks passed with 134 quick tests and 98 retrieved assertions. Cargo checked both Darwin architectures and x86-64 GNU/Linux from Windows. The 70-file T9 Windows kit passed 56 logical assertions, 29 pixel checks and four game checks on RTX 3080 Vulkan, both BMP cases and the wrong-color negative control. Native Linux and macOS execution and live keyboard input remain unverified.

An isolated Metal dependency probe seeded with the reviewed lockfile resolved versions but still lacks objc 0.2.7 offline. The main manifests and lockfile are unchanged.

### L4 — Numbered Linux Studio captures

Enable Ctrl+B on the experimental Linux Studio host for paused or finished previews using the existing wgpu offscreen path. Offer the first free frame-1.bmp through frame-9999.bmp in the working folder without overwriting existing entries. Ignore modified or repeated input, preserve Windows file selection and keep Player independent. Test key mapping, seek then capture, collisions, exhaustion, failure before writing and unchanged scene state. Run focused tests, full workspace checks, Linux Clippy, desktop cross-checks and the Windows graphics suite. Native Linux remains unverified.

Both reviewers REJECTED Linux capture with extra modifier bits. The functional reviewer also found capture results outside the 120-character status strip. Require Control with only optional Lock and Mod2. Test extra Shift, Mod1, Mod3, Mod4, Mod5 and button bits. Put feedback first. The first visibility regression still clipped the milliseconds unit on a limit error. Move exact time ahead of the score and require the whole time, score, pause state and result within 120 characters.

Repeat functional and integrity reviews APPROVED. Five focused Rust tests and three graphics runner tests passed. All six workspace checks passed with 137 quick tests, plus three desktop target checks and Linux Clippy. The Windows graphics runner passed 25 renderer, 11 Player and 84 Studio tests including opt-in cases on RTX 3080 Vulkan. These counts overlap the quick suite. The Windows checks used hidden windows and offscreen output. Native Linux execution is pending. T9 and L4 remain local.

### V9 — Portable vector snapshots

The local VirtualBox inventory returned E_ACCESSDENIED. No guest was opened. Provide a desktop Player command to inspect the final stage of a replay as a static, standalone SVG without requiring a graphics adapter for logical scripts. Preserve the 900 by 540 viewport, opaque background, all five shape geometries, order, nested motion and collected-object visibility. Emit only fixed markup and numeric geometry or colors. Use shared contours. Accept only a new .svg destination. Reject wrong paths, failed assertions and existing files without replacing data. Keep BMP, Player execution, compiler isolation and the package graph intact. Check generated XML independently on fresh game and animation exports, run focused tests, workspace validation and desktop cross-checks. This is a static image, separate from V06 interactive web playback.

Both independent reviews APPROVED. Corrected a test fixture that used literal backslash-n separators after the replay parser rejected its first line. The Rust shape test, Windows desktop tests including independent XML checks, six workspace checks with 138 quick tests and 98 retrieved assertions, and three cross-checks passed. The 70-file Windows V9 kit passed logical replay, GPU pixel and BMP checks on RTX 3080 Vulkan. The packaged executables produced Skiff, Rush and Pace snapshots under target/Frames-V9. XML parsing confirmed 13, six and six stage elements including the background. Browser rendering and native non-Windows runs remain unverified.

### P16 — Self-contained desktop gallery

Include Skiff alongside Rush and Pace in the native authoring kit with editable JSON, matching export, independent launcher and working replay. Provide three static SVG samples and reproducible logical replay inputs. Require the copied tools to regenerate them without GPU access from an unrelated working folder. Check stage geometry, object paint order, exact visible layers, collected targets, valid XML and exclusive creation. Include an invalid sample regression. Retain Rush and Pace and exercise the packaged Skiff pixel replay when graphics are requested. Verify inventory, retrieval, guides and a source snapshot. No automatic publication.

Both independent reviews APPROVED. The Windows kit contains 80 files. All three projects passed 68 logical assertions across edited exports and bundled runs, 36 pixel checks and four game checks on RTX 3080 Vulkan. Both BMP cases and the wrong-color negative control passed. XML and exact gallery bytes matched. Substitute drawings were rejected. Workspace and isolated extraction passed all six checks with 138 quick tests and 98 assertions from 13 retrieved workflows. The 136-file source ZIP matched an independent snapshot before this entry. SHA-256 03de0ac50333ef9159d14bc24dcf28f33c5b0ded01de618865b8fdab7e1173e2. Native Linux and macOS remain pending. The gallery is static. Browser presentation remains unverified. No publication.

### M1 — Headless macOS desktop kit

Prepare a native command-line kit for Apple Silicon and Intel macOS using the existing Rust Studio recipe, CLI, Player replay and SVG paths. Reuse the exclusive Unix Play bundle with adjacent project.vplay, working independently of the current directory. Keep the native graphics switch unavailable on macOS and reject it before building or creating a destination. Require matching host OS and CPU, a dedicated English guide, inventory and RAG, all three example projects and gallery checks. Exercise layout rejection, source snapshot inclusion, Windows regression and locked offline Cargo checks for both Darwin targets and GNU/Linux. Do not claim native execution, GUI, Metal, universal binaries or release signing.

M1 functional and integrity reviews APPROVED. Windows passed six workspace checks and 138 quick tests, relocated bundle checks, two source inventory tests and the 80-file kit. Both Darwin checks and Clippy passed, plus the GNU/Linux check. The 137-file source snapshot contains the macOS guide. Adapting its CLI steps to Windows yielded matching SVG bytes and six Skiff and 18 Rush assertions. Native macOS execution and Metal remain unverified.

### D1 — Triangle hit geometry

The rendered triangle apex uses integer half width. The normalized picking equation instead centers odd widths between pixels. Require mathematical hits on the same closed triangle as the renderer, including the apex and sloped sides. Preserve even-width geometry and expose the underlying layer outside. Check one-unit, odd, even, translated and extreme coordinates without overflow. Include a real nested game click and verify that the intended layer collects. Preserve shape formats, rendering, layer order and existing workflows. Run focused tests, workspace checks and desktop cross-checks.

Reproduced the defect before editing the picking function. Both triangle_hits and triangle_nested_click selected the rear rectangle on the top vertex of a five-unit triangle. Use widened coordinate differences and bounded integer comparisons for the two edges.

D1 functional and integrity reviews APPROVED. Both focused regressions now pass. Six workspace checks passed with 140 quick tests and 98 assertions across 13 retrieved workflows. All three desktop cross-checks passed. The source format and renderer are unchanged. Refresh the existing reviewed kit and source outputs under fresh names, require all three graphics replays, gallery checks, isolated offline validation and a byte-identical second source snapshot.

The refreshed 80-file D1 kit passed all three launcher and gallery checks, 68 logical assertions, 36 pixel checks and four game checks on RTX 3080 Vulkan, both BMP cases and the wrong-pixel negative control. The 137-file target/Vetorim-Desktop-D1.zip passed isolated offline validation including 140 quick tests and all 98 retrieval assertions. Its bytes matched an independent snapshot before this entry. SHA-256 a928cc7727ce3b752e17a289b9857bee0e24378b81007098db7166dae5c0cfd6. An isolated writable Cargo cache confirmed that static.crates.io DNS resolution still prevents fetching missing Metal dependencies. The experimental macOS kit requires no Metal packages.

## A6 — Duplicate a layer hierarchy

Acceptance before implementation. Shift+D and Edit duplicate the selected subtree on Windows and Linux. Recipes accept duplicate-tree PREFIX. Append in paint order regardless of parent order, offset only the root like D, preserve external links and timing, remap internal parents and exact script targets, clear copied arrow bindings and select the new root. Keep ordinary D unchanged. Check one undo/redo, preview isolation and atomic rejection of missing selection, invalid names, collisions and overflow. Exercise a real exported scene, run quick validation, cross-check desktop targets and require both reviews.

The initial compiler refactor also touched single-layer duplication and failed to compile. Restored that path. The edge test expected a downward shift even though the parent placed the root against the stage bottom. Corrected the expectation and checked local and world positions. Both A6 reviews APPROVED. Six checks passed with 143 quick tests and 98 retrieval assertions. The native Windows suite passed 148 logical assertions including six from Fleet. Both macOS targets and Linux passed cross-checks and Linux Clippy passed. The new 82-file Windows kit passed three launcher, SVG and GPU workflows, two BMP checks and the incorrect pixel control on RTX 3080 Vulkan. Linux input still needs a native run.

## R6 — Self-contained Fleet retrieval and visible export

Require a single searchable Fleet record containing the exact Skiff and Fleet edits in sequence from empty.json, with explicit provenance and no dependency on a previously generated project. Execute its six Player assertions from retrieved text, keep the thirteen prior examples passing, verify both sail colors and positions on GPU after independent input with a negative control, and include the workflow in desktop kits. Verify the package graph and seek two independent verdicts.

Both R6 reviews APPROVED. Removed a repeated paragraph in the macOS instructions found during review. Six checks passed with 143 quick tests, 35 records and 104 assertions across 14 retrieved workflows. A separate run from the Windows kit produced byte-identical Fleet JSON, VPLAY and SVG from the merged recipe compared with the two separate Studio sessions. The 89-file kit passed 80 logical assertions, four pinned gallery images, 44 pixel samples and four game checks using RTX 3080 Vulkan, both BMP cases and deliberate Rush and Fleet color mismatches. The Fleet gallery digest was derived from the verified Skiff drawing plus four expected shapes at the paused positions. Native Linux and macOS execution and WebAssembly remain pending. No publication.

## A7 — Select relatives in nested scenes

Before implementation. From a selected layer use Shift+P for its parent, Shift+C for its frontmost direct child and Shift+N to cycle siblings toward the back with wraparound, including top-level layers. Provide Windows Edit commands, Linux shortcut mappings and matching select-parent, select-child and select-sibling recipe lines. Keep P, C, N and Ctrl+N intact. Ignore navigation in preview. Missing relatives must leave selection and history intact, report an error and reject invalid recipes without writing. Exercise interleaved order, covered and offstage layers, canceled modes, active stops, undo and redo, and an actual edit to a selected relative after reopening Fleet. Check Windows, cross-target compilation, RAG and both reviews.

Both A7 reviews APPROVED. Six checks passed with 145 quick tests and 104 retrieval assertions. Windows native headless tests passed 148 replay assertions. The Fleet recipe changed exactly two expected colors and its invalid variant created no file. A separate three-layer recipe selected both fully covered layers without modifying their cover. Both macOS targets and Linux passed compilation checks and Linux Clippy passed. Native macOS and Linux input remain unverified.

## P17 — Navigate a packaged Fleet scene

Before implementation. Add a short kit exercise to select covered relatives and recolor the mint sail through Studio. Require the copy of Studio to apply the documented recipe using Fleet.json, preserve every other property and original file, compile it with the packaged CLI and verify the new color and independent motion with the packaged Player. Keep all four prior launchers and gallery digests, GPU checks and negative controls. Require both reviews.

Both P17 reviews APPROVED. Windows verified 90 files, four standalone launchers, four pinned gallery images, 86 logical assertions including six from Lilac, 44 GPU pixel checks and four game assertions on RTX 3080 Vulkan, two BMP cases and both deliberate color errors. The Lilac edit preserved the original Fleet and changed only the intended sail, including under an opaque full-stage layer. Its SVG differed by one fill. Both reviewers noted that Lilac starts and ends on the same sail. Intermediate selections are tested separately by A7, including the two-color native recipe. All six workspace checks passed with 145 quick tests and 104 retrieved assertions. Earlier kits and the D1 source archive remain separate snapshots. Native Linux and macOS verification and the web host remain pending. No publication.

## T10 — Edit the order of a motion path

Before implementation. Shift+J and Shift+L move the active destination one place earlier or later without wrap. Shift+Backspace removes it, preserving at least one destination. Default to the last when no explicit stop is active. Keep each incoming weight with its destination, retain the closing weight and total period, and select the moved destination or the nearest successor after removal. Preserve unmodified Backspace and J/L. Expose Motion menu and Windows/Linux keys plus 1-based move-stop N earlier|later and remove-stop N recipes. Check first, middle, last, weighted, equal, preview, history and rejected boundaries. Require a real exported replay with exact positions, source preservation, RAG, quick checks, desktop cross-checks and both reviews.

Both T10 reviews APPROVED. Six checks passed with 148 quick tests and 109 assertions across 15 retrieved workflows. The native headless suite passed 153 replay assertions including five probe positions in Reroute and a full source comparison. Both macOS targets, Linux and Linux Clippy passed cross-checks. The new 92-file Windows kit passed all four launcher and gallery cases, Lilac, both captures, 44 pixel samples, four game checks and both color controls. The integrity review identified a Linux input risk. Mod3 and Mod5 could accompany Shift+Backspace and still remove a destination.

## L5 — Linux Studio modifier filtering

Before implementation. Reproduce the extra-modifier issue in portable X11 tests. Reject Studio commands when any of Mod1, Mod3, Mod4 or Mod5 is present, including combined masks. Preserve conventional Caps Lock and Num Lock, supported Shift and Ctrl commands, ordinary pointer state, strict capture rules, close prompt and Player behavior. Validate the complete core modifier range for representative destructive, editing and capture commands. Run short checks, Linux cross-checks and two reviews.

The portable test initially received ShiftKey(8) for mask 33 (Shift with Mod3). After filtering before Studio command dispatch, all 256 core modifier combinations passed. Six workspace checks passed with 149 quick tests and 109 retrieved assertions. Linux all-target Clippy passed. Both L5 reviews APPROVED. Actual X11 keyboard behavior still needs native verification. The Windows T10 kit also passed a separate five-position Reroute replay using its own Studio, CLI and Player. Its bundled guide predates the Linux-only modifier note. No publication.

## T11 — Insert a destination before an existing stop

Before implementation. Shift+K in Studio edit mode and the Windows Motion menu arm a right drag before the selected stop (last by default). Support Linux key mapping. Keep K append intact. Insert exactly once per gesture including before the first destination. Follow the new stop through the drag and record one undo. Preserve all original offsets, timing weights, period, scripts and parent links. Give the new leg weight 1. Check cancellation, preview isolation, history, selection changes and 16-stop limits. Add insert-stop N X Y for exact stage centers with 1-based N. Reject invalid numbers and unreachable centers without output. Validate nested positions, a weighted export and RAG replay, workspace checks, desktop cross-checks and two reviews.

Both T11 reviews APPROVED. Six checks passed with 152 quick tests and 115 assertions from 16 retrieved examples. Windows native tests passed 159 replay assertions, including six Flyby positions. The full source comparison preserved the original file, and the invalid insertion wrote no output. The 94-file Windows kit passed all four launcher and gallery cases, Lilac, 44 GPU pixels, four game checks, two captures and two intentional color mismatches. Both macOS targets and Linux passed cross-checks and Linux Clippy passed. Native execution outside Windows and the web host remain pending. Refresh the local source archive in a fresh location and verify a clean offline build, exact inventory and a second byte-identical snapshot.

The packaged T11 Studio, CLI and Player independently passed Flyby and sampled the yellow probe at (700, 103) on RTX 3080 Vulkan at 1600 ms. The 146-file local source archive target/Vetorim-Desktop-T11.zip passed isolated offline validation using the local Cargo cache including all 152 quick tests and 115 RAG assertions. Its bytes matched a second source snapshot before this entry. SHA-256 a2a13f147b615b1d7c1f19b02de81baaf5089ba83dc88adf6dd986296e1c2c75. No publication.

## T12 — Inspect destination timing from the editor

Before implementation. In edit mode, Shift+B or the Windows Playback menu opens a paused preview at the active destination of the selected autoplay track, defaulting to its last destination. Compute the cumulative share including the return in the denominator. Round to the nearest integer millisecond with half ties up. Reject times rounded to a loop edge, at or beyond a game deadline, missing motion and disabled autoplay without entering preview. Use the actual engine so ancestors and other tracks advance together. Ignore Shift+B during preview and preserve B, Ctrl+B, source, undo and redo. Verify weighted and equal timing, extreme periods, paused input, nested world positions, Windows/Linux key mapping, quick checks, cross-checks and two reviews.

Both T12 reviews APPROVED. Six workspace checks passed with 156 quick tests and 115 assertions across 16 retrieved workflows. The separate Studio capture test verified the weighted Orbit probe at (450, 78) in a paused 800 ms BMP on RTX 3080 Vulkan. All three desktop cross-checks and Linux Clippy passed. The 94-file Windows kit passed four launcher and gallery cases, 86 logical assertions, 44 pixel checks, four game checks, two BMP cases and both intentional color mismatches. The previous T11 source ZIP predates this feature. Native Linux and macOS execution and web playback remain unverified. No publication.

## T13 — Browse destinations during paused inspection

Before implementation. From a Shift+B inspection, J/L or the existing Motion commands must jump backward/forward through the selected track with wraparound, rebuild the initial autoplay scene at each weighted arrival and remain paused. Show the stop number and elapsed time. Space must return to editing with the inspected handle selected, ready for a right drag. Ordinary previews keep their existing behavior. Stepping, resuming, restarting, inspecting from zero or seeking by tenths ends destination browsing. Reject unreachable stops without moving the preview or the return handle. Check ignored clicks and edits, nested and weighted timing, single-stop tracks, deadlines, history and document changes, quick checks, desktop cross-checks and both reviews.

Both initial T13 reviews REJECTED. A recovery write failure replaced the normal preview status and hid the inspected stop number. Reproduced with a dirty Orbit scene. The warning showed PAUSED and 3200 ms without Stop 3. Preserve the number together with elapsed time and save guidance, test both directions and its removal on step, then repeat both reviews. The first target/VetorimPreview-T13 build predates this correction and is superseded.

Both repeat reviews APPROVED after the warning fix. Dirty Orbit now retains Stop 3, Stop 1 and Stop 3 again with their respective timestamps while browsing under a recovery failure. Stepping removes the label. Six workspace checks passed with 161 quick tests and 115 assertions from 16 workflows. All three cross-checks and Linux Clippy passed. Studio BMP samples confirmed the probe at 800 and 2400 ms on RTX 3080 Vulkan. The corrected 94-file T13b Windows kit passed four launcher and gallery cases, 86 logical assertions, 44 GPU samples, four game checks, two captures and both negative controls. Native macOS, Linux and web verification remain pending. No publication.

## G4 — Collection goals

Before implementation. Allow a game to require any N distinct collectibles out of M. Add optional collection_goal to source and exports, bounded to 1 through the current collectible count. Older scenes keep all-target behavior and omit the field. A fixed goal remains fixed across additions. Refuse invalid source and compiled data and edits that leave too few targets. Score shows collected versus required. Win freezes motion and input with remaining targets visible. Timeout still wins at the deadline. Restart resets progress. Test timed and untimed games, clicks, arrows, repeated activation, history and rejection. Expose Shift+G and the Action menu, goal N and goal all recipes, and the optional field in CLI inspection while preserving total collectible counts and existing reports. Exercise a new game through Studio, CLI, Player and retrieval, plus short checks, cross-checks and independent reviews.

Both initial reviews REJECTED. Explicit null selected the all-target default instead of failing. Reproduced with omitted_goal_is_distinct_from_null. Deserialize present values as unsigned integers, reserve the default for omitted fields and include null among the source and export rejection cases. Repeat all checks and reviews.

Both repeated G4 reviews APPROVED after explicit null rejection. Six workspace checks passed with 164 quick tests and 132 assertions across 17 retrieved workflows. Native Windows ran 176 replay assertions including 17 for Trio, compared source and export reports, and rejected null, zero, excessive, negative, fractional and string goals. All three desktop cross-checks and Linux Clippy passed. An experimental GPU replay checked nine pixels and two game states on RTX 3080 Vulkan.

## P18 — Play Trio in the desktop kit

Before implementation. Add the editable Trio source, compiled game and standalone launcher. Use the packaged tools to verify both edited and original replays. Require a gallery snapshot showing the single remaining star after victory and verify its geometry independently. Sample initial, winning, frozen and restarted colors on the GPU. Reject a deliberately wrong expectation that the remaining star disappeared. Keep all existing kit and retrieval checks passing, document launch and editing on each desktop host and require both reviews.

Both P18 reviews APPROVED. The Windows kit verified 103 files, five launchers and gallery images, 120 logical assertions, 53 pixel samples and six game checks on RTX 3080 Vulkan. Both BMP checks passed and all three deliberate pixel errors were rejected. The expected Trio image used a single 120 by 120 mint star translated to (390, 320) with independently scaled vertices. A separate packaged edit changed only collection_goal to 3, preserved Trio.json and passed four checks for victory on the third star. All six workspace checks passed. Native Linux and macOS execution and a web host remain pending. No publication.

## G5 — Inspect game rules and keyboard coverage

Before implementation. Show goal mode, required and available counts, exact deadline and collectible arrows in Studio with Shift+T and the Windows Action menu. Compute the minimum required pointer collections from distinct direct collectible bindings. Exclude animation controls. Offer Ctrl+G to restore all targets in one undoable edit. Preserve T, G, Shift+G, preview, scene data and history on inspection or redundant reset. Ignore unsupported modifiers. Include the same keyboard coverage in CLI inspect for games only, with parity for source and export. Verify Trio, Rush, no targets, binding changes, fixed versus dynamic goals, disabled timer, preview, history, bounded status length, both desktop key maps, quick checks, native tests, cross-checks and two reviews.

Both initial G5 reviews REJECTED. Reproduced a Windows Ctrl+Alt+G state yielding AllTargets in the key dispatch test. Reject Alt, either side of Alt including AltGr and either Windows key before mapping shortcuts. Verify both new commands with extra modifiers and plain Ctrl+G and Shift+T. The initial G5 kit predates this correction.

Both repeat G5 reviews APPROVED. The simulated Windows key states now reject both commands with Alt or Windows keys. Physical AltGr remains unverified. The native Windows suite checked 176 replay assertions and matching source and export coverage for Trio and Rush. Six checks passed on the correction with 168 quick tests and 132 retrieval assertions. All three cross-checks and Linux Clippy passed. The 29 renderer tests passed including hidden windows and fallback. The corrected 103-file G5b kit passed all five launchers and galleries, 120 logical assertions, 53 GPU samples and six game checks on RTX 3080 Vulkan, two BMP cases and three negative controls. Linux, macOS and web execution remain pending. No publication.

## G6 — Automatic arrow assignment

Before implementation. Studio Shift+W, the Windows Action menu and the auto-keys recipe command assign free arrows to unbound collectibles. Preserve every existing binding, including non-collection actions. Maximize the number of new bindings even with a fixed goal, then minimize the total squared stage distance from each target center at rest to the corresponding edge midpoint. Use stable layer and direction order for ties. Check a greedy counterexample, nested, overlapping and offstage targets, partial coverage, no-op history and redo, preview isolation, ordinary W and modifier guards. Report updated rules. Verify a game with a real keyboard-only win through Studio, CLI, Player and retrieval. Run quick checks, desktop cross-checks and both reviews.

Both G6 reviews APPROVED. Six checks passed with 171 quick tests and 146 assertions across 18 retrieved workflows. The Windows suite passed 190 replay assertions including 14 from Crosswind. All three cross-target checks and Linux Clippy passed. Independent enumeration of all 60 options for Rush confirmed minimum distance. The original Right binding remained unchanged and only three free arrows were added, reducing required clicks from five to two.

## P19 — Keyboard-only Crosswind kit

Before implementation. Package editable source, export, standalone game and a pinned gallery snapshot at the midpoint of the inward leg. Verify arrow mapping from rendered target disappearance and remaining colors, victory and restart, plus deliberate wrong-key rejection. Test auto-keys on packaged Rush against all 60 possibilities, preserving the source and existing bindings. Keep previous kit checks, update docs and retrieval, run workspace checks and require both reviews.

Both P19 reviews APPROVED. The 112-file Windows kit passed six launcher and gallery cases, 148 logical assertions, 65 GPU samples and nine game checks on RTX 3080 Vulkan, two BMP cases and four negative controls. The Crosswind SVG matched independently calculated positions and vertices at 800 ms. The packaged Rush assignment matched the optimum over all 60 options and preserved unrelated fields and source bytes. All six workspace checks passed. Refresh the source archive under a new name. Require the new bindings module, both new games, clean offline extraction, full validation and exact byte comparison before recording the digest. Native Linux and macOS execution and web support remain pending. No publication.

The 155-file local source archive target/Vetorim-Desktop-P19.zip includes the bindings module and both new game workflows. It passed isolated offline validation with the local Cargo cache including 171 quick tests and 146 retrieved assertions. A second snapshot matched its exact bytes before this entry. SHA-256 080b13b2bcc4961eee7d7e71bc9a11a6f60db4db4405f2469d7912b46a244ac1. No publication.

## V10 — Studio vector frame export

Acceptance before implementation. Shift+V and the Windows File menu save the paused or finished stage as static SVG, including world motion and current visibility, without GPU readback. Preserve plain V and Ctrl+B. Require exclusive new files, safe cancellation and extension checks, independent Linux numbering, unchanged history, recovery, score and inspection. Test rejected edit and running captures, paused orbit, victory, collisions, keyboards and menu routing. Run focused tests, workspace checks, cross-checks and independent reviews.

V10 functional review APPROVED. Integrity review APPROVED. Paused Orbit geometry, collected object omission, extension handling, cancellation, exclusive creation, numbering, edit and running rejection, key and menu tests passed. Workspace validation passed in 23.4 seconds with 172 quick tests and 146 retrieved assertions. Explicit Windows GPU capture regression passed. Both Darwin targets and GNU Linux cross-checked, including Linux Clippy. Windows file selection was simulated. Native Linux pending. P19 predates this shortcut.

## A8 — Group stacking

Acceptance before implementation. Shift+Page Up or Shift+Page Down moves a selected layer and all descendants to the front or back as one stable block. Keep each partition in paint order even when a child precedes its parent. Preserve selection by identity, world positions, external scripts and keys. Keep single-layer Page Up and Page Down behavior. Include menu and recipe commands, reject missing selection and leave preview unchanged. Check overlapping hits, undo, redo, no-op history, native mappings and retrieved instructions. Run focused tests, full checks and both reviews.

A8 functional review APPROVED. Integrity review APPROVED. The two Fleet variants under target/stack-1pce3vyz each passed six Player checks. Verified the exact source permutations, original input bytes and SVG sail order in both directions. The workspace passed 174 quick tests and 146 retrieved assertions in 24.2 seconds plus both Darwin and GNU Linux cross-checks and Linux Clippy. Native Linux input remains pending.

## Retrieval — Exact compound commands

Observation before changes. Searching front-tree or back-tree ranks Fleet duplication above the relevant parent guide because the tokenizer drops hyphens. Require exact hyphenated and shortcut matches to rank above partial matches, preserving case insensitivity, ties, ordinary queries, the top-three bound, schema and reviewed sources. Check front-tree, back-tree, duplicate-tree, auto-keys, Shift+V, Shift+W and Ctrl+B, unknowns, accidental substrings, workflow retrieval and the full local suite.

Initial functional and integrity reviews REJECTED. The ASCII compound expression falsely promoted partial commands touching Unicode letters. Switched to complete Unicode word segments with NFC normalization and protected combining marks. Added regressions for both edges, non-Latin letters, decomposed marks, numeric suffixes and ranking against Fleet.

Re-review functional APPROVED and integrity APPROVED. The six workspace checks passed in 15.7 seconds, including 174 quick tests and 146 retrieved assertions. Checked 102,076 prefix and suffix cases over alphanumeric characters and marks in the Unicode Basic Multilingual Plane. All passed. Rankings for 55 ordinary titles and IDs matched the previous scoring function on the current corpus. The P19 kit and source archive predate these changes. Use the workspace build for the new features.

## A9 — Select and drag through overlapping layers

Before implementation. Shift+left click in Studio edit mode cycles hits at the pointer from front to back with wraparound. Start at the front when selection is absent or outside the hit set. Allow dragging the reached layer in one undoable gesture. Preserve paint order, plain clicks, action and parent assignment, preview and Player behavior. Use stage-space shape tests including nested geometry. Ignore collected layers. Add select-next X Y in recipes with an error for no hit. Verify selection without edits, history, drag, wrap, gaps, misses, bindings, native input mappings, exported Player replay, docs, retrieval, full checks and two reviews.

A9 functional APPROVED. Integrity APPROVED. The initial retrieval subprocess failed during overlapping local checks. Cause unconfirmed. The isolated rerun passed 146 assertions, and a sequential workspace rerun passed all six checks in 16 seconds. 178 quick tests passed, plus all 30 renderer tests with graphics enabled. Both Darwin targets, GNU Linux and Linux Clippy passed cross-checks. In target/covered-8j282y2h only the stripe changed, Balloon passed ten assertions, three Vulkan samples passed on the RTX 3080 and a missed selection produced no file. Pointer events simulated. Native Linux pending.

## P20 — Tandem authoring kit

Acceptance before edits. Use Balloon as a base, duplicate a hierarchy, recolor a covered stripe with select-next, reverse the second route and stack the original in front. Demonstrate independent click and arrow controls, inherited motion, overlap, restart and a deliberately wrong color rejection. Deliver editable sources, a pinned gallery SVG, bundled Player, recipe, logical and pixel replays, English guides and retrieved workflow. Verify unchanged base, edit and bundle parity, all seven launchers, GPU checks, source inventory, full workspace and two reviews.

The first Tandem gallery test used linear positions at 1025 ms. It failed at x=168 instead of 216. The inherited smooth cosine moves each balloon by 68 × 9 pixels at one eighth of the period. Corrected both expected coordinates and inspected all 16 balloon elements before pinning the SVG. The 13 position checks and ten GPU samples passed. Source inventory includes all four new inputs. The unchanged scenery and original objects were compared against Balloon, with only the intended Left binding added to the red group.

P20 functional APPROVED. Integrity APPROVED. Workspace checks passed in 20.4 seconds with 179 quick tests, 40 retrieval records and 159 assertions from 19 workflows. Fresh Windows exports passed 203 logical assertions. Both Darwin targets and GNU Linux cross-checked, Linux Clippy passed. The local Windows debug kit target/VetorimPreview-P20 passed in 27.2 seconds with 121 files, seven launchers, 75 Vulkan pixel samples and nine state assertions on NVIDIA GeForce RTX 3080, two BMP captures and five deliberate mismatches. A separate copy omitting front-tree failed both logical line 13 and pixel line 8 as intended. Tandem.vplay and Tandem/project.vplay SHA-256 5af487f977c11e1ef7c04604ca99acad840183431fb183452a44d7b5ebebbc87. All 159 source inputs enumerated. The last separately packaged source ZIP remains P19. Visible interactions and native Linux and macOS runs pending. No publication.

## D2 — Desktop playback during minimization

Observed before implementation. Windows already skips painting an iconic window but still updates time. The X11 loop keeps rendering after unmap. Both continue when focus changes. Freeze elapsed time and skip idle updates and drawing while minimized (X11 UnmapNotify). Discard transition intervals, including a rapid hide and restore, without changing explicit pause or restart state. Keep visible unfocused playback running. Preserve input batches and close prompts. Exclude Windows menu, dialog and interactive move time, including canceled close. Preserve fractional milliseconds on ordinary frames. Verify deterministic clock transitions, hidden Windows regressions, timed game behavior, cross-checks and full workspace. Native minimize and restore gestures require separate evidence.

D2 functional APPROVED. Integrity APPROVED. All six checks passed in 27.9 seconds, including 180 quick tests and 159 retrieved assertions. All 31 renderer tests including hidden Windows dialogs and window notifications, fallback and GPU regressions passed. Simulated minimize and move notifications and a zero-time Player update with one millisecond remaining. Both Darwin targets, GNU Linux and Linux Clippy passed cross-checks. Actual window gestures and native Linux execution remain unverified.

## A10 — Rename a layer in Windows Studio

Acceptance before implementation. F2 and the Windows menu open an owned modal editor initialized with the selected ID. Edit mode only. Cancel leaves the document untouched. Reject invalid, duplicate and oversized names without truncation, including pasted text. A valid change updates parent links, click targets and self-collection programs with one undo step. Keep selection, keys, motion, save/export capability and recipe compatibility. Check native controls with automated accept and cancel, shortcut guards, no-op, undo and redo, unchanged preview, serialized limits, full workspace and cross-checks. Keep user IDs unchanged unless explicitly edited.

A10 functional APPROVED. Integrity APPROVED. Fixed a missing Default implementation for the large response buffer by replacing the cell explicitly and switched template packing to as_chunks after Clippy feedback. The native Windows control test verified prefill, cancel, lengths 64 and 65 and multiline input. Four Studio rename tests passed, including the 2 MB failure, recovery, history and exported arrow playback. Workspace checks passed in 29 seconds with 183 quick tests and 159 retrieved assertions, plus 32 renderer tests with graphics, Darwin and Linux cross-checks and Linux Clippy. Automated control messages were used. A physical paste and visible dialog walkthrough remain unverified.

## P21 — Refreshed desktop kit and source archive

Acceptance before packaging. Include D2 and A10, the seven P20 projects and updated Windows walkthrough. Exercise a renamed Tandem hierarchy through the copied tools. Compare exact changes, verify both original and renamed replay behavior, and reject duplicate IDs without output. Run the full graphics kit, validate the source ZIP from an isolated offline checkout and compare its bytes with a second snapshot before logging outcomes. No publication.

P21 functional APPROVED. Integrity APPROVED. All seven Windows launchers, their edited variants and gallery images passed in the 121-file debug kit. Azure passed 13 replay assertions, exact source comparison and duplicate rejection, with the original bytes intact. The graphics run passed 75 pixel samples and nine state checks on NVIDIA GeForce RTX 3080 Vulkan, two BMP checks and five negative cases. Kit verification took 34.4 seconds. The 160-file source archive target/Vetorim-Desktop-P21.zip passed isolated offline validation in 72.5 seconds using the local Cargo cache, including 183 quick tests and 159 checks in 19 retrieved workflows. SHA-256 79256103c8ed81b294c04928cdd4d0c1a27b9987f55a8b5c78b9b363c2cb2e97. A second snapshot matched its bytes before this outcome entry. Both reviewers verified the archive. No publication. Physical F2 typing, clipboard paste and minimize gestures, native macOS and Linux execution and web playback remain unverified.

## L5 — Open local projects in experimental Linux Studio

Before editing. Ctrl+O on a clean edit session lists regular visible JSON files directly in the launch directory, in deterministic order. Show an unambiguous name and navigation hints within the 120-character X11 strip. Support arrows, Enter, Esc and wraparound. No directory changes, symlink traversal or external tools. Prevent unrelated edits during selection and ignore trailing inputs on open, rejection or cancellation. Preserve dirty and recovered scenes, history and recovery associations on failure. Recheck the file at confirmation. Reuse existing open validation and recovery switching on success. Test selection and input isolation, missed or invalid files, clean and dirty states, X11 controls, recovery and a full local validation plus cross-checks. Native X11 input remains pending.

First functional and integrity reviews REJECTED. Absolute paths could follow a substituted parent symlink even with O_NOFOLLOW on the file. The chooser now enumerates the process working directory and opens its direct relative entries. It compares the launch path before listing, before confirmation and after reading. Isolated the browser tests in a child process, added a changed-path regression and a Linux-only replacement symlink case.

L5 re-review functional APPROVED. Integrity APPROVED. All six checks passed in 21.6 seconds with 187 quick tests and 159 retrieved assertions. Both Darwin targets and GNU Linux cross-checked. Linux Clippy passed. Simulated chooser and X11 modifier tests passed on Windows, including cancellation, invalid and missing files, changed directory, undo history, stale input isolation and recovery. Linux-specific symlink tests compiled but await native execution. The Linux-only libc declaration reuses the locked version without adding any packages.

## L6 — Exact colors in experimental Linux Studio

Acceptance before edits. Offer a keyboard RGB editor using the X11 status strip for I (selected fill) and O (stage background). Show the current color and six-digit input. Enter applies a complete valid value once, Esc cancels, Backspace corrects input. Prevent truncated values and unintended edits from commands, mouse and trailing input batches. Preserve preview, selection, redo and history on cancellation, rejection or no change. Keep Ctrl+O and ordinary Windows dialogs working. Verify stage and layer colors, source and export, Player pixels, controls, full workspace and cross-checks.

The first L6 guide update repeated Ctrl+O in the color section and ranked it above the file chooser. The existing retrieval check caught it. Removed the unrelated mention from the indexed color section and added an independent RGB query check. A separate Windows pipe encoding failure was reproduced for non-ANSI search results. Pending a dedicated fix.

L6 functional APPROVED. Integrity APPROVED. Workspace passed in 26.4 seconds with 188 quick tests and 159 retrieved assertions. Both Darwin targets and GNU Linux cross-checked, including Linux Clippy. Three runner checks passed. Windows graphics checks passed with 33 renderer, 11 Player and 125 Studio tests on RTX 3080 Vulkan, including exported center and background colors. Simulated inline editing on Windows does not establish native Linux support.

## Retrieval — UTF-8 pipes and JSON query output

Before editing. Windows search output redirected into a pipeline failed on the right arrow character with the cp1252 codec. The status log also showed corrupted punctuation. Require valid UTF-8 from redirected search and status commands, stable text formatting and an optional --json query returning the same ordered records as the library API including source, version and text. No matches must return an empty array. Reject a missing JSON query and conflicting --json/--jsonl options. Preserve full JSONL generation, interactive use, workflow order and kit compatibility. Exercise forced cp1252 and ASCII subprocess pipes and full checks.

UTF-8 and JSON search functional APPROVED. Integrity APPROVED. All six workspace checks passed in 21 seconds. Verified forced cp1252 and ASCII pipes, exact text and ordered records, invalid arguments, empty results and status output. PowerShell ConvertFrom-Json returned Tandem first for overlapping balloons. In a temporary relocated kit layout the JSON query returned the expected Tandem record and the regenerated JSONL matched byte-for-byte. The source inventory now lists 161 files. P21 predates L5, L6 and JSON query output. Native Linux and macOS and web execution remain pending. No publication.

## D3 — Native desktop verification reports

WSL and VirtualBox inventory returned E_ACCESSDENIED. The Docker desktop Linux endpoint was absent. No guest ran and no settings were changed. Before implementation, require a single offline command to verify native OS, architecture and Rust host agreement, run quick native tests and all 24 desktop workflows with exact replay counts, record a reproducible source fingerprint and optionally require native graphics evidence. Distinguish headless, offscreen and untested visible interactions. Keep local output exclusive, show dashboard activity, reject missing checks and changed inputs without a passing report. Test mismatches, report collisions, truncated output, changing inputs and a real Windows report. No paths or machine names in reports. Include the scripts in source kits and update retrieval and guides.

D3 functional and integrity REJECTED initially. Windows machine detection returned an empty string so native Windows checks now use IsWow64Process2. Both reviewers found that activity could overwrite the requested dashboard path. The functional review also found partial and filtered summaries passed. Added CLI preflight and tests for all reserved reports, 16 complete suite summaries and no filtered tests. Both reviewers APPROVED the correction. Windows x64 target/windows-d3b.json matched its inputs, 188 tests, 203 assertions over 24 workflows and three discrete Vulkan checks in 22.7 seconds. All six workspace checks passed. Visible interaction and non-Windows execution remain unverified.

## VS1 — Separate behavior from scene design

The maintainer prioritizes a formal ActionScript 3 inspired language over packaging. Before editing, require a documented grammar, type and linking rules, an external UTF-8 .vts class with typed scene fields, constructor listeners, typed methods and calls controlling other objects. Author a behavior-free scene in Studio format, check and build it with a separate script, replay through the unchanged Player and prove independent replacement of behavior. Require useful source diagnostics, bounded compilation, rejection of unresolved or mistyped names, duplicate bindings, invalid handlers, mixed inline behavior and output collisions. Preserve V05, existing exports and CLI syntax. Include tests, architecture and RAG. Distinguish proposed media and GUI contracts from implemented capabilities.

VS1 initially REJECTED by both reviewers because an incomplete --script option could create a legacy output file. Added early option checks and isolated regression coverage. Functional APPROVED and integrity APPROVED after correction. Workspace passed all six checks in 21.2 seconds. 192 quick tests, 13 Flight assertions and one independent behavior replacement assertion passed with byte-identical visual source. The maintainer requested ECMA-262 5.1 semantics with strong types and a browser target. The language contract distinguishes current support from future expression semantics. Studio script attachment, richer control flow, media and widgets remain pending.

## W1 — Browser export

Before editing, require an offline HTML/CSS/JavaScript export of a validated program from scripted input, existing source or .vplay. Keep files local and exclusive. Do not evaluate arbitrary script source or depend on a server. Test Flight and Fireflies with the existing replay assertions, including positions, event routing, pause, collection, victory and restart. Check rejected input and collisions, keyboard input, weighted tracks and timeout where feasible. Check actual browser execution when available. Document V06 tradeoffs, evidence and limitations. Preserve the native path and package graph.

W1 functional APPROVED and integrity APPROVED for offline export and logic. All six workspace checks passed in 149.8 seconds, including 192 quick tests and the retrieved workflows. tests/web.py with Node 22 checked 80 assertions across Flight, Fireflies, Orbit, Rush, Pace, Tempo and Rewind including clicks, key bindings, pause, timing, collection, restart and nested movement. Invalid binding and directory collision tests passed. The Node host simulates path hits and events. No pixel or layout verdict is inferred. Chrome headless failed to launch Crashpad and Edge timed out after 15 seconds. The embedded browser restricted file URLs. No security settings changed. Browser verification pages are available locally under target/web-w1/index.html. Playable exports are under target/Flight-Web and target/Fireflies-Web. No publication. Next priorities are typed expressions and persistent behavior, linking scripts to Studio preview and verifying real browser rendering. GUI controls and audiovisual components remain proposed.

## VS2 — Studio script preview

Before implementation, require explicit script attachment at startup, a bounded UTF-8 controller snapshot, typed linking against current visual IDs on every preview entry including destination inspection and on export. Keep editor JSON, recovery and history separate from code. Reject missing, incompatible and mixed behavior without starting a misleading preview or writing a broken export. Preserve preview transport, allow clean exit, clear attachments on document replacement, and keep legacy workflows and CLI output equivalent. Test Flight clicks and nested movement, edit and relink errors, output and input isolation, argument handling and ordinary workspaces. Update docs and retrieval.

VS2 first functional review approved, integrity REJECTED. Left after a failed preview could edit the scene and clear the diagnostic. Discarded remaining input in that batch for failed linked Space and Shift+B entries. The regression checks both keys followed by Left and Undo. Both reviewers APPROVED the fix. Three targeted controller tests passed. All six checks passed in 21.1 seconds, including 195 quick tests. Studio snapshots one controller per launch. Visual JSON must validate independently in Studio. No live script editor or visible window verification yet.

## VS3 — Branch on a typed MovieClip property

Before editing, add an if/else handler reading a MovieClip.playing Boolean once at dispatch. Permit distinct nonempty call lists in either arm with a combined limit of 16. Reject untyped conditions, Sprite receivers, empty branches, collection in branches and malformed or unresolved compiled conditions, including unreachable targets. Preserve old serialization, validate before playback, keep the compiler out of Player and inspect both arms in CLI. Verify changing state across clicks, restart and parent routing in a new scripted example on Studio, native Player and Node. Keep JS source execution disabled. Update grammar, examples and RAG.

VS3 both reviews initially REJECTED. Derived Serde struct decoding also accepted positional arrays. Required named maps at program, branch and both instruction list boundaries, with malformed array regressions. Both reviewers APPROVED the correction. All six checks passed in 33 seconds with 199 quick tests. The new Mooring controller shares Flight visuals. Studio tested parent clicks, both arms and restart. Native Player passed 8 Mooring assertions and Node passed 88 logic assertions across eight projects, including Mooring. Local outputs are target/mooring-vs3.vplay and target/Mooring-Web/index.html. Cross-checks passed for both Darwin targets and Linux x64 before and after decoder hardening. Non-Windows native execution and actual browser display remain unverified. The language still lacks mutable user state and general arithmetic. Prioritize controller state and iteration within Studio. No publication.

## VS4 — Boolean controller state

Before editing, support up to 32 typed private Boolean fields with explicit literal initializers, true/false assignments, self-negation and a Boolean field as an if/else predicate. Keep one condition evaluation per event and the combined 16-statement budget. Share state across handlers within one playback only. Restore initializers on restart and fresh preview. Never save live values into visual JSON, compiled exports or other sessions. Reject conflicting, missing, malformed and over-limit bytecode declarations and type errors. Preserve older programs, inline syntax and V05. Exercise a two-listener animation in Studio, Player and the Node web host, both initial values, pause, restart and independent instances. Update inspect, documentation and retrieval.

VS4 functional APPROVED and integrity initially REJECTED. Malformed bytecode could declare a reserved identifier such as true. Compiler and bytecode now share one identifier check. Regression tests cover matching reserved targets and declarations. Both reviewers APPROVED the fix. All six checks passed in 34.2 seconds, including 202 quick tests. Clearance exercised 12 native assertions and the Node host passed 100 assertions across nine exports. Studio verified independent sessions and export isolation. Inspect reported the false initializer, nine instructions and three listeners. Local outputs are target/clearance-vs4.vplay and target/Clearance-Web/index.html. Browser rendering remains unverified.

## VS5 — Reload and preview the attached controller

Before implementation, make F5 read the originally attached script again and launch a fresh preview of the current drawing, from either preview or editing. Accept new text only after bounded reading, successful linking and engine creation. Missing files, bad UTF-8, syntax or binding errors must leave the previous snapshot, visual and runtime state, selection, history and saved data intact. Show a useful error, discard queued inputs on failure and ensure successful starts begin at zero. Keep Space and export on the last accepted snapshot. Do not reload automatically. Avoid blocking on special files on Linux. Add Windows menu and tests for shortcuts, script replacement, invalid reloads and unsaved changes. Update docs and retrieval.

VS5 both reviewers REJECTED twice. Recovery status could hide a reload error, then the combined message could hide a modal color editor. Prioritized the active prompt and restored both diagnostics on cancellation. Both reviewers APPROVED after the correction. Six controller tests passed, including the focused transaction regression with both I and O. All six checks passed in 27.2 seconds with 203 quick tests. Windows menu and shortcuts and Linux key mapping have automated coverage. Visible keyboard operation remains unverified.

## Continuity — Distinguish live local work from project records

The maintainer wants development to continue without repeated prompts. The active goal already carries the acceptance conditions and two independent reviews. Preserve one execution path. Before editing, require a read-only Status.cmd summary of confirmed local workers and a separate team handoff indicating whether a response is needed and what comes next. Do not infer agent activity from timestamps or stale reports. Test concurrent workers, empty, finished, corrupted and interrupted reports. Preserve existing detailed output and document the limits of dashboard visibility.

Continuity functional APPROVED and integrity APPROVED. Six dashboard tests passed, including simultaneous workers, misleading step labels, abrupt exit and invalid reports. Observed an idle panel, a live validation lock during architecture checks, then an idle panel after completion. All six workspace checks passed in 17.9 seconds. The current goal manages continuation. No extra scheduled writer or background service was created. A dashboard without confirmed jobs cannot establish whether an agent is editing, reviewing or paused.

## VS6 — Compound Boolean conditions

Before editing, add !, &&, || and grouping to if predicates on declared Boolean flags and MovieClip.playing. Require precedence in that order and left-to-right short circuit. Retain the previous wire format for simple tests, bound expressions to 31 nodes and syntax nesting to 12, and validate all operands even in skipped paths. Reject split operators, malformed bytecode, missing names, invalid types and duplicate condition kinds. Test a shared controller in Studio, native Player and JavaScript with a common replay, prove short circuit using host reads, update inspect, language and RAG. Keep V05 and existing handler budgets.

VS6 functional APPROVED and integrity APPROVED. All six checks passed in 24 seconds, including 206 quick tests. The VM probe skipped two track reads and consumed the full condition. Studio distinguished parenthesized and ordinary precedence, CLI inspect reported the expected prefix terms, and Safety passed 8 native assertions. The JavaScript host passed 108 assertions across ten projects. Native output and the offline page are target/safety-vs6.vplay and target/Safety-Web/index.html. Browser display remains unverified.

## G7 — Sunvault

Before editing, build an original playable game in Studio from empty JSON with an external typed controller. Require three visual switches with distinct shapes, visible selection feedback, a visible clue, a submit control and a moving gate with nested ornament over a collectible. The wrong combination cannot reveal the prize. Verify all eight choices, restart, paused input, repeat play, exact score, win and replay after reopening. Keep scripts separate. Check Studio preview, native Player, exported JS logic, offline graphics pixels when available, and a saved cosmetic revision. Include source, recipe, replay and RAG instructions. Avoid new packages.

G7 functional APPROVED and integrity APPROVED. Studio rejected an offstage ridge origin in the initial recipe. Moving the origin inside the stage allowed exact regeneration of the 65-object drawing. All eight combinations passed. The Windows bundle passed 20 assertions, including after a Studio gate color edit and rebuild in a separate directory. Vulkan on RTX 3080 passed eight pixel checks and one victory assertion. Node passed 128 assertions across eleven exports. All six workspace checks passed in 24.7 seconds. Both Darwin targets and GNU/Linux passed cross-checks. Try target/Sunvault/Play.exe or target/Sunvault-Web/index.html. Interactive window and browser rendering remain unverified.

## VS7 — Controller menu

Before editing, let Windows authors attach, replace and detach a .vts file from the File menu without restarting Studio. Require successful linking before replacement, preserve the old path and behavior on cancellation, read failure, wrong extension or bad script. Restrict changes to idle edit mode, discard queued edits and preserve artwork, undo, dirty state and recovery. Verify preview, export compilation, F5 and detachment with injected selection, check Windows file filtering and run quick and cross-target checks. Document the session-only attachment.

VS7 functional APPROVED and integrity APPROVED. Seven controller tests and the filter test passed. The six workspace checks passed in 34.8 seconds. Both Darwin targets and GNU/Linux passed cross-checks. The Windows menu test used simulated file selection. No interactive picker or non-Windows native run was performed.

## P22 — Scripted desktop kit

Before editing, include editable Flight and Sunvault drawings and their separate controllers, a language guide, replayable native bundles and offline HTML/CSS/JS pages in a new local kit. Verify both using copied tools in a separate directory, exact scene regeneration for Sunvault, native assertions, graphics checks where available, file inventory and unchanged sources. Preserve earlier kits. Check the workspace and the web logic host. No public release.

P22 functional APPROVED and integrity APPROVED. The new Windows kit verified 149 files in 47.3 seconds. All nine launchers passed native and RTX 3080 Vulkan checks. Flight and Sunvault passed 13 and 20 assertions respectively through Player, their bundled launchers and the copied JavaScript files in the simulated Node host. The full JavaScript suite passed 128 assertions. All six workspace checks passed in 21.9 seconds. START.md directs kit users to substitute the root executables and fresh destinations for workspace paths in the language guide. Interactive browser display remains unverified.

## VS8 — Signed integer counters

Before editing, support up to 32 private int fields initialized by signed decimal i32 literals, postfix ++ and -- statements, zero assignment and == or >= literal comparisons inside Boolean conditions. Use explicit wrapping at signed limits in VM and JS. Reject coercion, shadowing, missing or conflicting declarations, malformed bytecode, invalid operators and out-of-range literals. Keep old programs readable, existing instruction and term limits and V05. Test shared state, restart, boundaries, skipped reads, Studio preview, native replay and web logic with a Flight controller. Update inspect, language docs, source inventory and RAG. Run focused and workspace checks.

VS8 functional APPROVED and integrity APPROVED. A precedence check initially confused a comparison after AND with direct negation. Separate binding powers and a regression test cover that case. The malformed JSON test needed a wider Rust literal to reach the decoder. All six checks passed in 34 seconds with 212 quick tests. All three cross-target checks passed. Tickets passed six assertions in native replay, the Windows bundle and the JS host. The Node suite passed 134 assertions plus both signed boundaries. CLI inspect showed the initial value and comparison terms. Local outputs are target/Tickets/Play.exe and target/Tickets-Web/index.html. Use current tools for VS8, as P22 predates counters.

## VS9 — Watch controller fields in Studio

Before editing, let an author cycle through live private Boolean and int values during preview and return to the normal status line. Require deterministic order, no state mutation, ordinary playback while watching, paused and restart accuracy, reset on leaving preview or successful reload and diagnostics on failed reload. Preserve visual saves, runtime exports, undo and existing edit shortcuts. Expose no script write access or live values in serialized data. Check Windows menu and keyboard routing and Linux compilation. Add short Studio tests and update language and RAG documentation.

VS9 first review functional REJECTED, integrity APPROVED. Despite 213 passing tests, a persistent recovery warning hid all watched values. Share the typed value formatter between normal and recovery status. Keep save guidance and paused state visible and give a failed reload priority. Add a dirty drawing regression with an active counter, paused preview and unsuccessful F5.

VS9 repeat review functional APPROVED and integrity APPROVED. All three recovery warning tests passed, including the live counter and failed reload regression. The six workspace checks passed in 25 seconds with 214 quick tests. Cross-checks passed for GNU/Linux and both Darwin targets. Long names may clip status text on the experimental Linux surface. The workspace Studio supports Y during preview. P22 predates VS8 and VS9. No interactive window or browser rendering was verified in this increment.

## VS10 — Replay script assertions

Before editing, support read-only counter and flag assertions in native replay and the exported web test harness. Require exact case and canonical decimal i32 or lowercase Boolean text. Reject missing or mistyped fields, invalid values, extra tokens and wrong expectations with physical line numbers including blank and comment lines. Verify changes, pause and restart in Tickets and Clearance, signed boundaries in both targets, preserve old replay features and V05, and keep test-only code out of published pages. Update docs and RAG.

VS10 first review functional REJECTED and integrity REJECTED. The harness rewrote the token CHECK_PIXELS inside injected replay data. Both reviewers identified a false pass on a malformed Boolean. Apply configuration before data insertion through a single helper. Check preservation of names and values for both modes, and reject that literal on line four in native and Node tests.

VS10 repeat review functional APPROVED and integrity APPROVED. The six checks passed in 25.7 seconds with 215 quick tests. Three cross-target checks passed. Both Player and Node passed 16 Tickets and 21 Clearance assertions. Node passed 153 checks across twelve exports, two signed boundary scenarios and 15 invalid field probes. No browser rendering claim.

## W2 — Export web applications directly from Studio

Before editing, share the existing exporter through vetorim-format to preserve V07 without a Studio dependency on CLI. Move its module and assets together. Add File menu and F6 web export to a fresh numbered web-N folder under the Studio draft directory. Compile the unsaved drawing with the last accepted controller snapshot or inline actions. Never write live state, overwrite existing output, mark the drawing saved or change undo history. Reject invalid links before folder creation. Verify Windows menu/keyboard and modifier routing, Linux cross-checks, unchanged CLI output, both script and inline export, collisions, invalid links and JS replay. Update source inventory, docs and RAG. Browser rendering remains separate.

W2 first review functional REJECTED and integrity REJECTED. F6 discarded a queued mouse release, leaving a drag outside undo and blocking subsequent attachment. Preserve release events while suppressing unrelated edits after export. Exercise object and destination drags during successful and failed exports. Require a single undo entry, restored artwork and working Windows controller attachment.

W2 repeat functional APPROVED and integrity APPROVED. Two targeted Studio export tests passed. The shared exporter produced byte-identical HTML, CSS and JS against a pre-move Tickets baseline. All 153 JS assertions and negative probes passed. Six workspace checks passed in 25 seconds with 217 quick tests. Both Darwin checks, GNU/Linux check and Linux Clippy passed. Windows input was simulated. Browser rendering is pending.

## P23 — Desktop kit with current authoring tools

Before editing, package the current Windows editor and tools into a new kit. Include Tickets with Flight artwork, its own controller, native launcher and offline web application. Test direct and bundled replay with 16 assertions, signed field and GPU pixel checks, both controller types through the copied tools, and all three packaged web applications via the local JavaScript host. Preserve P22. Verify the explicit source inventory after W2 with a fresh ZIP extraction and offline workspace checks. Include a standalone guide with kit-local instructions and update RAG.

P23 functional APPROVED and integrity APPROVED. Built a new 158-file Windows kit in 54.1 seconds. P22 remains unchanged. All ten launchers passed offscreen graphics checks on RTX 3080 Vulkan. Tickets passed 16 native replay assertions and four pixel plus three counter checks. Clearance passed 21 via copied tools. The packaged Flight, Tickets and Sunvault JavaScript passed 13, 16 and 20 assertions with Node. The six workspace checks passed in 24.2 seconds. target/Vetorim-Desktop-P23.zip contains 189 source files and passed offline extraction, build and validation in 101.8 seconds, including 217 quick tests, 54 retrieval records and 159 assertions from 19 workflows. SHA-256 34c94bf264afa597691a8049de025e2b2c5669390eb001d2d155fb53b55e6ec2. The archive predates this verdict entry. Manual interactive display, browser rendering and native non-Windows verification remain pending.

## VS11 — Scripted visibility

Before editing, support Sprite and MovieClip assignments of true, false and self-negation to .visible. Toggle the local flag, preserve each child's choice while hidden by a parent, and compute effective visibility independently of paint order. Hidden subtrees must not draw, intercept clicks or receive arrow bindings. Keep clocks running and position queries available. Restart restores visibility. Preserve existing collection semantics, document and export state, bytecode budgets and V05. Reject unknown targets, invalid types and unsupported assignments. Check a shared Eclipse example in Studio, native Player and exported JS, including visible assertions, GPU pixels, hidden motion and restart. Exercise covered hits, reverse parent order, keyboard behavior, old projects, source inventory, docs and RAG.

VS11 functional APPROVED and integrity APPROVED. The six workspace checks passed in 30.4 seconds with 221 quick tests. Both Darwin checks and GNU/Linux passed. Eclipse passed 22 assertions with both native launch paths and the JS host. The RTX 3080 Vulkan run passed eight pixel assertions and generated target/eclipse-flight.bmp. The full JS suite passed 175 assertions across thirteen projects, twelve overlap assertions, both signed boundaries and 18 rejection probes. The Windows bundle is target/Eclipse/Play.exe. The offline export is target/Eclipse-Web/index.html. P23 predates VS11. Browser rendering remains unverified.

## VS12 — Test local visibility in a condition

Before editing, allow MovieClip and Sprite .visible as Boolean terms, including grouped and negated conditions. Read the local flag rather than the effective display mask so a hidden parent does not erase the child's choice. Keep replay visible effective. Reject undeclared or missing targets in both source and bytecode even when short-circuited. Preserve term limits and prior bytecode. Verify skipped host reads, hidden ancestry, ancestor reveal, restart and parity in Studio, Player and JS. Add an editable example with no duplicate drawing and update grammar, architecture and RAG.

VS12 functional APPROVED and integrity APPROVED. Studio preview, parser and VM tests passed. The native Player, copied Windows launcher and exported JavaScript each passed 14 Lantern assertions. The JS suite passed 189 assertions across fourteen projects plus the overlap, boundary and rejection probes. The six workspace checks passed in 24.3 seconds with 223 quick tests. All three cross-target checks passed. Local outputs are target/Lantern/Play.exe and target/Lantern-Web/index.html. Use target/debug/vetorim-studio.exe for the new controllers. P23 predates VS11 and VS12. Browser rendering and native non-Windows verification remain open.

## A11 — Tidepost interactive animation

Before editing, build a coastal scene from empty.json with a Studio recipe, a separate typed controller, two switchable skies, a moving ferry with an independently animated child and a switchable lighthouse. Keep scenery and logic separate. Verify regeneration, child hit routing, day/night restoration, nested motion, pause, restart, and source preservation through an edited copy. Test Studio preview, Player and JS using shared replay assertions. Check native GPU pixels in both modes and inspect captures. Include examples in both inventories and update the guide and RAG. Keep the previous kits intact.

A11 functional APPROVED and integrity APPROVED. Studio regenerated the 95 objects byte for byte and passed 30 preview assertions. A temporary copy with only the hull recolored passed all 30 Player and JS checks. Fixed a cabin gap noticed during visual inspection. Inspected both final captures. Twelve RTX 3080 Vulkan pixels passed. P24 verified 174 files with eleven launchers, offscreen graphics and four web directories. The JS suite passed 219 assertions across fifteen projects in Node. All six checks passed in 29.1 seconds and three cross-target checks passed. Browser rendering remains pending.

## VS13 — Portable project input

Before editing, accept a named .vproj directory containing scene.json and controller.vts in Studio and CLI check, build, inspect and web. Resolve both against the project, reject missing, linked or non-file members, invalid bindings and conflicting --script overrides. Leave existing file inputs and recovery identity intact. Verify by copying and moving a scripted project, comparing native and JS outputs with explicit inputs, opening Studio through its loader and checking that failed operations produce no exports. Update documentation and retrieval. Creating the directory from Studio is a subsequent increment.

VS13 first review functional REJECTED and integrity APPROVED. A regular file can have multiple hard links. Added link counts on Unix and Windows and negative build and web checks for each member. Repeat both reviews.

VS13 second review functional APPROVED and integrity APPROVED. Windows denied physical link creation. Both injected member checks passed. The workspace run failed in inline_rgb_controls while creating the temporary directory. The timestamp alone could collide across parallel tests within one process. Add an atomic sequence and an eight-thread allocation test, rerun checks and review.

VS13 final functional APPROVED and integrity APPROVED. Moved project matched explicit bytecode, inspection and all three web files. The local target/Harbor.vproj passed 30 Player assertions. JS suite passed 219 across fifteen projects. All three cross-target checks passed. A retrieval run failed once without a reproduced cause. Both isolated retrieval and all six checks passed on rerun, 227 quick tests in the suite and 19.5 seconds total. Physical link creation remains restricted. P24 predates project loading.

## VS14 — Save editable project copies

Before editing, allow Studio F7 and the File menu to create a fresh numbered .vproj from the current drawing and loaded script even after external edits. Preserve the original script, source, history, dirty flag, current attachment and preview. Reject missing or incompatible controllers before creating a directory. Skip occupied paths. Verify reopening reproduces compiled output, key modifiers and failure behavior, and update architecture, guide and retrieval.

VS14 functional APPROVED and integrity APPROVED. An initial test replaced the drawing while retaining an invalid selection. The regression now uses a real layer rename. F7 preserved preview, history and external edits, skipped occupied names and reopened with identical compiled output. The six checks passed in 32.4 seconds and all three cross-target checks passed. Incomplete copies may remain after I/O failures. P24 predates F7.

## VS15 — Open scripted project from Windows File menu

Before editing, add an explicit File command for selecting scene.json in a .vproj directory. Keep ordinary JSON opening drawing-only. Validate both inputs before switching recovery or replacing the active project. Exercise cancellation, incorrect selection, incompatible controller, unsaved or preview protection, event queue isolation, reopening an F7 copy and existing JSON behavior with an injected picker. Update menu tests, guide and retrieval. No automatic script discovery for ordinary files.

VS15 functional APPROVED and integrity APPROVED. The injected picker test passed, including a copy created with F7, a malformed script and ordinary drawing-only opening. The six workspace checks passed in 33.7 seconds with 229 quick tests. The three cross-target checks passed. Interactive dialogs remain unverified.

## P25 — Editable scripted kit

Before editing, include standalone Sunvault, Tidepost, Flight and Tickets .vproj source directories alongside their launchers and web pages. Compare each project build and all web files with explicit inputs. Verify copied sources stay unchanged. Run the graphics kit, Node replays on the four packaged sites, workspace checks and exact inventory. Preserve P24. Update guides and retrieval.

P25 initial functional REJECTED and integrity APPROVED. The Windows walkthrough omitted leaving preview after F7 before opening the next project. Added the Space step in the guide and its packaged START.md. Checked 182 paths and verified the other 181 file hashes stayed unchanged.

P25 final functional APPROVED and integrity APPROVED. Verified 182 Windows kit files in 57.5 seconds. All eleven launchers passed offscreen graphics on RTX 3080 Vulkan. Four portable sources matched the explicit builds, including the three web files per project. Copies of the packaged sites passed 30 Tidepost, 20 Sunvault, 13 Flight and 16 Tickets assertions in Node. Six workspace checks passed in 19.4 seconds with 59 retrieval records and 229 quick tests. P24 retains 174 files. Real browser display, native non-Windows execution and interactive dialog checks are pending.

## VS16 — Generate a typed controller from a layer

Before editing, support F8 and a File menu command on a selected unlinked drawing, plus Studio --starter scene.json layer new.vproj for automation. Generate a validated editable pair with a typed click counter, toggling the selected track for a MovieClip. Keep source, history, dirty state and prior files intact. Attach the generated script in the active editor. Reject invalid identifiers, missing layers, inline behavior, active controllers or missing selection without writes. Test name collisions, modifier handling, preview, F5 reload, reopening, Player and exported JS replays for static and moving objects. Update guides, architecture and RAG.

VS16 initial functional REJECTED and integrity REJECTED. Recovery warnings obscured both F8 results. Preserve the path or diagnostic next to the recovery reminder. Verify both while the drawing is dirty.

VS16 final functional APPROVED and integrity APPROVED. Dirty recovery regressions passed. Generated sun and envelope controllers passed four and six checks in both Player and Node, alongside 219 existing JS checks. The workspace passed six checks in 25.7 seconds with 231 quick tests and 60 retrieval records. Three cross-target checks passed. target/Balloon-VS16.vproj is a generated example. P25 predates F8.

## VS17 — Typed comparison operators

Before editing, add <, <=, >, !=, === and !== on int fields and signed decimal literals. Retain == and >= with no coercion. Lower to existing validated terms, including safe maximum and minimum boundary behavior. Exercise all operators around negative, zero and extreme values, malformed operators, type errors, precedence, condition limits, and matching execution on Studio, Player and JS. Keep prior exports compatible. Update the grammar, architecture and retrieval examples.

VS17 initial functional REJECTED and integrity REJECTED. Removed the obsolete single-term rule in the guide and added the tested 31 versus 32 term example.

VS17 final functional APPROVED and integrity APPROVED. Checked 392 signed comparisons, invalid operators, compiled limits and four Studio conditions. Player and JS each passed eight boundary assertions. Six workspace checks passed in 27.0 seconds, including 233 quick tests and 61 records. All three cross-target checks passed. Reverified the corrected guide and comparison test.

## VS18 — Optional else for guarded actions

Before editing, accept a single if block without else. A false test must do nothing. Keep explicit empty blocks, nested conditions, invalid targets, conditional collection, overflow and unmarked empty bytecode branches invalid. Preserve old programs. Use an explicit guard marker in new bytecode. Verify a capped ticket example on the Flight drawing with Studio preview, Player and JS, including restart, true and false branches, and malformed exports. Update grammar, project inventories, architecture and RAG.

VS18 functional APPROVED and integrity APPROVED. Boarding passed 14 checks in Studio, standalone Player and JS. The web suite passed 233 checks across sixteen projects, plus the starter, comparison and previous probes. Six workspace checks passed in 31.7 seconds, including 235 quick tests. Three cross-target checks passed. The guard is visible in the exported file. CLI inspection represents it as an empty alternative. P25 predates this bytecode.

## P26 — Controller authoring preview and source kit

Before editing, package Boarding as a fifth portable project alongside all P25 examples. Verify exact exports and launchers, counter and pixel checks, JS replays on the packaged sites, and a new generated project built by the copied Studio, compiled and replayed with copied tools. Verify a fresh source ZIP through offline extraction and the full quick suite. Preserve P25 and update the walkthrough and retrieval.

P26 functional APPROVED and integrity APPROVED. The 193-file Windows kit verified all twelve launchers with RTX 3080 Vulkan in 79.8 seconds. Five scripted folders matched the explicit native and web exports. The copied Studio generated a MovieClip controller that passed four replay checks with the copied CLI and Player. Five packaged sites passed 93 checks in Node. The six workspace checks passed in 32.2 seconds. The 205-file source snapshot target/Vetorim-Desktop-P26.zip passed offline extraction, compilation, 235 quick tests, 63 retrieval records and 159 assertions from 19 workflows in 121.1 seconds. SHA-256 686d91abaaaa6122b4e4c947e2e7f10cb44f34a1d65aeb050d69b4e305390c45. It predates this verdict. P25 remains intact. Real browser and non-Windows runs remain pending.

## VS19 — Typed arrow shortcuts

Before editing, let a bound instance declare bindKey(Keyboard.UP) or another arrow in the constructor to invoke its existing click handler. Keep scripts separate from drawings, resolve registration order independently, and reuse native and JS key dispatch. Reject unknown keys, unbound fields, duplicate arrows, multiple keys per object and conflicting drawing bindings before export. Keep existing controller inputs and the dependency graph compatible. Check all arrows, mouse equivalence, hidden targets, pause, restart and source preservation in Studio, CLI, Player and JS. Update the guide, inventories, architecture and retrieval.

VS19 functional APPROVED and integrity APPROVED. The initial unbound-field test relied on LF-only source replacement and hit another diagnostic on Windows. Reworked the test to bind a separate declared field with no listener. All 24 Helm checks passed in Studio, native Player, the standalone launcher and the Node host. The web suite passed 257 checks across seventeen projects. Conflicting assignments produced no export. The six checks passed in 44.4 seconds with 237 quick tests, 64 retrieval records and 159 assertions in 19 retrieved workflows. All three cross-target checks passed. Local working examples are target/Helm.vproj, target/Helm/Play.exe and target/Helm-Web/index.html. P26 predates bindKey. Use target/debug/vetorim-studio.exe for the new source. Actual browser rendering and native non-Windows execution remain pending.

## VS20 — Scripted local movement

Before editing, add moveBy(dx, dy) to Sprite and MovieClip fields with signed integer literals in [-10000, 10000]. Accumulate and clamp each local offset to this range after each statement. Compose it with motion and parent transforms. Keep it through track reset and clear it on scene restart. Validate targets and arguments in both branches and reject malformed bytecode. Preserve prior op strings and the original drawing. Check keys, hit testing at old and new positions, nested motion, pause, restart and saturation in Studio, native Player and JS. Verify rendered pixels, update language and architecture references, examples, inventories and RAG.

VS20 functional APPROVED and integrity APPROVED. Pilot passed 22 checks in Studio, standalone Player and Node, plus eight pixels on RTX 3080 Vulkan. Five additional saturation assertions passed in Player and Node. All six workspace checks passed in 37 seconds with 240 quick tests, 65 retrieval records and 159 assertions in 19 workflows. The web host passed 279 checks across eighteen examples. All three cross-target checks passed. Local outputs include target/Pilot.vproj, target/Pilot/Play.exe and target/Pilot-Web/index.html. P26 predates movement.

## VS21 — Object bounds predicates

Before editing, implement a Boolean hitTestObject(other) for Sprite and MovieClip fields. Use strict positive-area overlap between each object's own axis-aligned world bounds. Include timeline, ancestor motion, script displacement and effective visibility. Edge contact, hidden or collected targets return false. Evaluate once on dispatch, respect short-circuiting and reject malformed or unresolved operands even in skipped terms. Verify a timed docking example and exact boundary cases in Studio, native Player and JS, including reset and source preservation. Update grammar, architecture, inventories and retrieval.

VS21 functional APPROVED and integrity APPROVED. Docking passed 21 checks in Studio, standalone Player and Node. Native and JS hosts also passed five additional edge, one-pixel and collected-object checks. Six workspace checks passed in 26.9 seconds with 242 quick tests and 66 records. The JS host passed 300 checks across nineteen examples. Three cross-target checks passed. Local outputs include target/Docking.vproj, target/Docking/Play.exe and target/Docking-Web/index.html. Real browser rendering remains pending.

## G8 — Starlock

Before editing, create an original playable navigation puzzle in Studio from an empty drawing. Keep a separate typed controller. Support arrows and clickable controls, blocked cells and edges, a moving child, a world-space docking check, a protected collectible and victory. Test every reachable transition against a grid model, a combined mouse and keyboard playthrough, failed activation, pause, win, restart, exact regeneration and a recolored copy. Compare Studio, Player and JS results, inspect GPU captures, verify standalone and portable builds, update guides, RAG and inventories.

G8 functional APPROVED and integrity APPROVED. A single recipe exceeded the 512-command budget. Split board and gameplay artwork into two recipes. After visual review added a mint check mark under the prize. Rebuilt all 232 objects exactly from the empty drawing. Checked 15 reachable cells in four directions using buttons and keys with 480 assertions per host. Both the original and recolored drawings passed 29 checks in Player and Node. Studio and the standalone launcher passed 29 checks too. Ten Vulkan pixels and a win check passed. Inspected initial and victory captures. Portable, explicit and bundled exports matched. All six checks passed in 28.8 seconds with 243 quick tests and 67 records. The three cross-target checks passed. The Node suite passed 329 assertions across twenty examples. target/Starlock/Play.exe and target/Starlock-Web/index.html are local outputs. The earlier target/Starlock.vplay is a draft without the check mark. Browser rendering remains pending.

## P27 — Starlock authoring kit

Before editing, put the new game first in the walkthrough. Build a fresh Windows kit with thirteen standalone launchers, six portable scripts, six offline web exports and separate movement and shortcut examples. Verify all graphics, exact source regeneration and copied-site behavior including Starlock. Verify a fresh source ZIP offline with the new inventory. Keep older kits unchanged. Update retrieval.

P27 functional APPROVED and integrity APPROVED. The 214-file Windows preview passed all thirteen launcher and RTX 3080 Vulkan checks in 60.7 seconds. Six project directories matched explicit source builds and six copied web exports passed 122 checks in Node. P26 retains 193 files. The six workspace checks passed in 21.6 seconds. target/Vetorim-Desktop-P27.zip contains 218 files and passed offline extraction, compilation and validation in 88.7 seconds, including 243 quick tests, 68 retrieval records and 159 assertions in nineteen workflows. SHA-256 49f6c5ebd7a2fb71a0b85b06c66545298b77095c69eb0e0c56c23330d0bd7619. It predates this verdict. Validate the numbered project directory after an F7 copy. Browser rendering and native non-Windows runs remain unverified.

## W3 — Deterministic web color replays

Before editing, extend the browser harness to run Starlock and Tidepost native pixel replays after restarting each original logic scenario. Read actual Canvas RGBA with strict bounds and syntax, retain the existing opacity check, report command line and mismatches and reject incorrect colors or transparent samples. Keep normal exports unchanged. Verify fresh diagnostic page generation and sample counts. Run both native GPU references and independently check exported paint commands in Node, including negative cases. Distinguish simulated samples from actual browser evidence. Update guide and retrieval. Real browser execution remains subject to host availability.

W3 functional APPROVED and integrity APPROVED. Starlock and Tidepost passed 11 and 12 native checks on RTX 3080 Vulkan. Node passed the existing suite plus 22 simulated fill samples and nine rejection probes. Physical hard links were unavailable. All twenty generated pages in target/web-w3 matched expected scripts and counts, with six unchanged P27 export files. The six workspace checks passed in 16.3 seconds with 69 retrieval records. Browser rendering is still pending.

## R4 — Rebuild scripted projects from retrieved records

Before editing, require two allowlisted records for Starlock and Tidepost. Rebuild both scenes from empty using only extracted edits, compile the extracted VTS separately, compare with reference scenes, export native and web, and replay 29 and 30 assertions. Reject missing or duplicated controller blocks, invalid bindings and accidental scripts in legacy records. Preserve the nineteen legacy workflows. Check search results and workspace validation.

R4 functional APPROVED and integrity APPROVED after two corrections. A combined Starlock recipe exceeded Studio's 512-command limit, so the record separates setup from the main edit. Integrity rejected undetected extra controller fences with whitespace or empty bodies. Functional rejected a blockquote bypass. The runner now rejects noncanonical fences anywhere, including lists, and tests all variants across all workflows. The final six checks passed in 16 seconds with 71 records and 218 assertions in 21 workflows. Both typed scenes matched their reference JSON, exported three web files and passed their native replays. Crossed controllers failed binding as expected.

## VS22 — Explicit controller references

Before editing, allow optional this. on controller member reads, writes, click sources, listener method references, keyboard bindings, guards, collision arguments and calls. Keep class and member declarations, parameters and built-in constants unqualified. Reject bare or repeated this, unknown members and cross-field negation. Compare compiled results, native and JS behavior against implicit references. Preserve existing bytecode and web output. Document grammar and retrieval examples.

VS22 functional APPROVED and integrity APPROVED. The initial test used the script-only API that rejects key bindings. The corrected test uses compile_controller and compares the program and arrow maps independently. All 18 compiler tests passed. The Starlock variant produced identical native bytes and all three web files, passing 29 checks in Player and Node. Node passed the wider suite except the unavailable physical hard-link probe. The six workspace checks passed in 23.9 seconds, including 244 quick tests and 72 retrieval records. Cross-checks passed for both Darwin targets and GNU/Linux x86-64. Native execution remains Windows-only in this verification. The P27 kit predates VS22.

## VS23 — Signed counter assignment and arithmetic

Before editing, allow =, += and -= with a signed i32 literal on declared int fields. Preserve zero encoding and one instruction per update. Keep wrapping semantics including subtraction of the minimum int. Reject malformed operators, wrong types, out-of-range and malformed bytecode, undeclared targets and mixed op objects. Verify a score and lives example, branches, restart and boundary cases in Player and exported JS. Update language, architecture and retrieval, run quick and cross checks and independent reviews.

VS23 functional APPROVED and integrity APPROVED. The initial Player command passed source directly and reported usage. Compiling the source first passed 16 Airmail checks. The automated Player and Node tests passed the same replay plus five arithmetic boundary checks. Node passed 345 logic checks across 21 cases. Physical hard-link creation remains unavailable. All six workspace checks passed in 22.1 seconds with 73 records. Cross-checks passed for both Darwin targets and GNU/Linux x86-64.

## VS24 — Live score and lives

Before editing, expose explicitly public int fields as read-only playback status values for Studio preview, Player and web. Keep private fields out of normal status and preserve the opt-in Studio watch. Use deterministic alphabetical order, preserve collection goals, deadlines and restart behavior, and retain old counter encoding for private declarations. Reject invalid visibility metadata and conflicts across handlers. Check Airmail updates, pause and restart, private fields and native/web agreement. Document status width limits and run workspace checks, cross-checks and reviews.

VS24 functional APPROVED and integrity APPROVED. Studio preview verified public lives and points, a hidden private field, pause and restart. Player retained collection status and timeout. JS passed six status checks in addition to the 345 replay checks. Physical hard links were unavailable. All six workspace checks passed in 27.3 seconds with 247 quick tests. Both Darwin targets and GNU/Linux x86-64 passed cross-checks. Browser rendering remains pending.

## P28 — Airmail Windows authoring preview

Before editing, package a fresh kit with Airmail, its editable project, web page and independent Player. Require all fourteen launcher checks, seven project comparisons, seven exported JS replays and new GPU samples after loss, retry and restart. Preserve P27. Include usage instructions and retrieval. Validate the workspace and a fresh source archive offline. Keep artifacts local.

P28 functional APPROVED and integrity APPROVED for the Windows kit and source ZIP. The 225-file kit passed all fourteen launchers and RTX 3080 Vulkan checks in 43 seconds, including four Airmail pixels and four counter assertions. All seven project folders matched explicit exports. Copied web outputs passed 138 Node checks. Editing a separate Airmail copy from 25 to 50 points passed three checks on both hosts and left the original at 25. P27 retains 214 files. The six workspace checks passed in 15 seconds. target/Vetorim-Desktop-P28.zip verified 221 files in 67.4 seconds with 247 quick tests, 74 records and 218 assertions from 21 workflows after offline extraction. SHA-256 3748abdac72c9645e04fe54c8d9a0b54f90c74f7ec596b4b3542c91265812f74. The snapshot predates this verdict. Browser rendering and native macOS and Linux runs remain pending.

## VS25 — Shared handlers and MouseEvent.currentTarget

Before editing, resolve the declared parameter's currentTarget to its listener field in each handler. Specialize every binding and check its actual declared type. Keep the existing bytecode and runtime. Support guards, calls, visibility, hit tests and self-collection. Reject unknown event properties, bare or wrongly qualified parameters, cross-target negation and incompatible shared receivers even on alternate paths. Verify direct and child clicks, shared keyboard actions, pause, restart and identical output to explicit handlers. Update docs, retrieval and packaging inputs. Run short workspace and cross checks and both reviews.

VS25 functional APPROVED and integrity APPROVED. All 20 compiler tests and 360 logic assertions in 22 JS scenarios passed. Dispatch matched explicit handler bytecode and all web assets and passed 15 checks in both Player and Node. Physical hard links remain unavailable. The six workspace checks passed in 21.5 seconds with 248 quick tests, and all three cross-checks passed. The P28 kit predates the new syntax.

## VS26 — Multi-layer controller starter

Before editing, add a Studio command to write a new .vproj for two or more selected IDs. Share a toggle method between MovieClips, count Sprite clicks, and expose one live click counter. Avoid collisions with generated names, preserve single-layer behavior and the input drawing, and reject missing, repeated or invalid IDs and existing destinations. Verify generated source, Studio reopening and preview, compilation, Player and JS, docs, retrieval and both reviews.

VS26 functional APPROVED and integrity APPROVED. Studio reopened the generated project, previewed the three listeners and verified collision handling. The group replay passed ten assertions in Player and Node. The previous single-layer scenarios retained their ten assertions. The full suite passed six workspace checks in 17.7 seconds with 249 quick tests, 76 records and 218 assertions in 21 retrieved workflows. All three cross-checks passed. A local demonstration in target/Shared-VS26 contains the 23-object project, compiled program, replay, launcher and web output. The launcher and copied site passed ten checks each. P28 remains unchanged. Browser rendering remains unverified.

## VS27 — Generate shared timeline controls from Studio

Before editing, add plain F9 and a Windows File menu action for all animated layers in a drawing without inline or attached behavior. Require two or more animated layers. Share VS26 generation and F8 project safeguards. Verify modifier rejection, menu mapping, busy and preview refusal, no replacement or source edits, recovery of the generated project, independent track toggles, queued input isolation, CLI build and web behavior. Document the shortcut. Run focused, workspace and cross checks and request both reviews.

VS27 functional APPROVED and integrity APPROVED. An early test advanced both tracks before clicking the original envelope position. The corrected test advances after toggling the envelope and verifies both world positions before and after the badge click. Reopening and the equivalent CLI project passed, including ten Player and JS assertions. The six workspace checks passed in 24.3 seconds with 250 quick tests and 77 retrieval records. All 34 renderer tests passed on Windows including RTX 3080 Vulkan and the forced fallback. All three cross-checks passed. Physical hard links, real keyboard input and browser rendering remain unverified. The local debug Studio supports F9. P28 predates this shortcut.

## P29 — Windows timeline starter preview

Before editing, produce a fresh kit with a fixed Windows shortcut to open the unlinked Flight drawing in Studio, plus a ready-to-play Dispatch project, web export and launcher. Preserve P28. Verify shortcut paths, creation of the equivalent two-track project, independent clicks and keyboard dispatch, all fifteen Player launchers with GPU checks, eight scripted web exports in Node, source inventory and documentation. No interactive window or browser automation required. Run workspace checks and both reviews.

P29 functional APPROVED and integrity APPROVED. The Windows kit verified 237 files and 15 standalone launchers with RTX 3080 Vulkan in 43.4 seconds. All eight editable projects matched explicit exports and their copied web sites passed 153 Node checks. The equivalent Flight group passed five playback assertions. FlightStudio.cmd and both referenced paths were checked without launching a window. P28 retains 225 files. The 225-entry source inventory passed in-memory snapshot and temporary extraction checks. The six workspace checks passed in 16.5 seconds with 250 quick tests and 78 records. Browser rendering, interactive keyboard operation and native macOS and Linux verification remain pending. Changes are local only.

## W4 — Offline browser verification report

Before editing, generate an offline index for all 22 existing cases. Run one test frame at a time, require the exact per-case count, and accept messages only from the active frame for that case. Continue on failure or timeout, retain the replay diagnostic as text, link each test, and offer a local JSON report after completion. Show success only for all 383 assertions including the color replays. Preserve standalone exports and existing headless checks. Verify generated files, exact counts, stale or unrelated messages, wrong counts, failure text and timeout in a simulated host. Browser rendering remains a separate pending verification. Update documentation and retrieval and require both reviews.

W4 functional APPROVED and integrity APPROVED. The dashboard simulation passed full success, malformed and stale messages, mismatched counts, timeouts and diagnostic text checks. All 22 generated scripts in target/web-w4 produced matching messages in Node with 383 simulated assertions. All eight P29 web exports retained their original bytes. The six workspace checks passed in 18.5 seconds. Browser execution, local-file messaging and actual Canvas rendering remain unverified. No external publication.

## W5 — Verify offline report contents

Before editing, add a read-only --report command independent of Node, Cargo and browsers. Require exact W4 fields, types, ordered case names and counts, matching per-case verdicts and recomputed totals. Bound the input, reject duplicate JSON keys, missing or repeated cases, malformed documents and forged totals. Distinguish complete passes, reported failures and invalid reports by exit code. Escape failure diagnostics. Exercise reports emitted by the actual dashboard simulation and negative fixtures. No automated promotion to browser evidence. Update the guide, corpus and workspace checks.

W5 functional APPROVED and integrity APPROVED. Both Python regression tests passed and the simulated dashboard JSON passed the full-success and three-failure checks. The wider Node suite passed with physical hard-link creation unavailable. The six workspace checks passed in 18.9 seconds with 250 quick tests and 79 retrieval records. No real browser execution is inferred from the fixtures.

## P30 — Locate the approved Windows starter

Before editing, display absolute paths for FlightStudio.cmd and vetorim-studio.exe in the local dashboard, using only the approved numbered kit from this summary. Check for the drawing and both launch files. Avoid suggestions for missing, empty, redirected or ambiguous paths. Do not scan for newer versions, execute kit files or infer agent activity. Exercise synthetic cases and actual P29 output. Update README and retrieval. Run workspace validation and both reviews.

P30 functional APPROVED and integrity APPROVED. All seven activity tests passed. On this Windows host tests/status.py displayed the absolute P29 launcher and Studio paths. All six workspace checks passed in 17 seconds. File presence checks do not establish executable integrity or worker activity.

## VS28 — Early return guards

Before editing, allow one or more leading braced if (predicate) { return; } guards followed by ordinary statements in a void event handler. Evaluate in source order and skip all remaining actions on the first true predicate. Reuse existing short-circuit predicate bytecode, enforce its size budget, and preserve normal if/else behavior. Reject value returns, empty tails, unsupported nesting or misplaced returns. Test guards with a shared receiver, counters, restart and both runtimes. Update grammar, example guidance and retrieval. Run workspace and cross checks with both reviews.

VS28 functional APPROVED and integrity APPROVED. All 21 compiler tests passed. Hold passed twelve assertions on Player and Node. The wider Node suite passed except the unavailable physical hard-link checks. The six workspace checks passed in 24.1 seconds, with 251 quick tests and 81 records. All three cross-checks passed. Browser and native non-Windows execution remain pending.

## VS29 — Live integer comparisons

Before editing, allow all eight existing comparison operators between declared int fields, with this qualification and early returns. Read current values on each dispatch. Check equal, lesser, greater and both signed extremes without subtraction, preserve literal encoding, reject type mismatches, missing and malformed operands, and honor skipped reads. Demonstrate changing values in both native and JS playback. Update docs, examples and retrieval, then run the quick suite, cross-checks and both reviews.

VS29 functional APPROVED and integrity APPROVED after correction. Functional review identified a guide paragraph that assigned literal comparison costs to field comparisons. Updated the guide and retrieval record and added a regression for the 31-term pass and 32-term rejection. Native and JS passed nine Capacity checks and six signed boundary checks. The six workspace checks passed in 29.6 seconds with 252 quick tests and 82 retrieval records. All three cross-checks passed. Independent Windows launchers and copied JS exports in target/Controls-VS29 passed nine Capacity and twelve Hold assertions apiece. The P29 authoring kit predates these scripts. Browser rendering and native non-Windows execution remain unverified.

## VS30 — Locate a selected layer's click handler

Before editing, add a design-mode F3 command and Windows menu item using the accepted controller snapshot and current drawing. Show the nearest actual listener owner, its arrow and the one-based line and name of the handler declaration. Use the runtime route, handle shared and inherited bindings, inline actions, no selection and unhandled clicks. Reject invalid links and avoid disk reads, playback, scene changes and new serialized metadata. Test misleading comments, stale external edits, renamed layers, preview and busy behavior, modified shortcuts, menu mapping, shared routing and equivalent compiler output. Run workspace and cross checks and both reviews.

VS30 functional APPROVED and integrity APPROVED after correction. Both reviewers found that recovery errors obscured F3 results. The warning now includes the location or link error with save guidance. Regression coverage includes dirty recovery, rename, undo, shared handlers, ignored comments, current snapshot, parent routing and inline actions. All six workspace checks passed in 22.7 seconds with 254 quick tests. All three cross-checks and 34 Windows renderer tests passed. No manual keyboard test was performed.

## VS31 — Edit an attached controller in Windows Studio

Before editing, add a native multiline Windows editor for an attached script from design mode using F4 or the File menu. Start on the selected handler line where available. Save to a fresh numbered .vproj only after validating against the current drawing. Keep the input and message available after rejection. Cancel, busy state and failures must preserve the accepted controller and original files. On success attach the new controller, preserve visual history and allow preview, F5 and reopening. Test real dialog initialization and round trip without manual interaction, Unicode, large input, invalid edits, cancellation, numbered output collisions, preview and undo history. Keep F3 and external editing available, document the workflow, run quick, renderer and cross checks and both reviews.

VS31 functional APPROVED after correction and integrity APPROVED on re-review. The first review found a CR-only caret mismatch. Source locations now count lone CR and LF and treat CRLF as one break. The test fixture normalizes existing CRLF before constructing variants. All six checks passed in 31.1 seconds with 257 quick tests, all three cross-target checks and 35 renderer tests including native dialog insertion and GPU checks passed. No manual interaction. A failed write may leave an incomplete fresh directory. Parser errors still count LF only.

## VS32 — Diagnostic positions

Before editing, require diagnostics and handler locations to share line numbering for LF, CRLF, lone CR and mixed endings. Keep Unicode character columns and verify identical errors for malformed scripts with comments and a BOM. Confirm Studio returns the rejected buffer at the failing line. Run quick and cross-target checks and both reviews.

VS32 functional APPROVED and integrity APPROVED. All six checks passed in 30.9 seconds with 258 quick tests. Both Apple targets and Linux passed cross-checks. The next kit will clarify the VS32 diagnostic version in the guides.

## P31 — Windows authoring kit with script editing

Before editing, require a fresh directory with the VS32 build, a working FlightStudio.cmd target, current guides and RAG, 17 verified launchers including Hold and Capacity with pixel checks, 10 editable projects and matching web exports. Replay the ten web logic sets in Node and test a changed controller in Player and JS. Preserve P29. Require both reviews before updating the dashboard. Browser and manual keyboard checks remain separate.

P31 functional APPROVED and integrity APPROVED. Windows kit verification passed in 52.3 seconds with 259 files. All 17 launchers passed pixel checks on RTX 3080 Vulkan. Ten editable project pairs matched explicit exports. Their web logic passed 174 Node assertions. Temporary changes to the Airmail reward and shared Flight starter passed three assertions each in both Player and Node. The generated starter counted 3, 6 and 0 after restart. The launcher matches tests/FlightStudio.cmd and both target files exist. P29 retains 237 files. The graph and 85 retrieval records passed verification. Browser rendering and physical keyboard use remain unverified.

## P32 — Offline source snapshot of the P31 preview

Before packaging, require a new ZIP in target with the native editor module, Flight launcher template, both new controllers and pixel replays, all workspace sources and guide/index pairs. Validate an isolated extraction offline, verify all six checks, compare the archive against a second in-memory snapshot, record SHA-256, reject build artifacts and local drafts, preserve older archives and require two read-only reviews.

P32 functional APPROVED and integrity APPROVED. target/Vetorim-Desktop-P31.zip passed isolated offline validation with a populated Cargo cache in 78 seconds, 258 quick tests and 218 retrieved assertions. The second snapshot matched byte for byte. All 235 entries passed CRC checks. SHA-256 b2a6279f4c4322ef4705e9a0723ed5c4e62ba4b591cb841f6bd781bf2754b885. All sixteen manifests, controller editor, launcher template, Hold and Capacity graphics replays are present. No drafts or binaries were included.

## W6 — Web diagnostics for all ten editable projects

Before editing, require 24 diagnostic pages including Hold and Capacity, all ten native graphics replays for the editable kit projects, independent logic and restarted graphics checks, a versioned report and strict support for original W4 reports. Reject mixed and truncated reports. Verify Node replay, negative cases, simulated dashboard and offline page generation in a fresh destination. Compare sample counts and project outputs. Preserve the original dashboard. Update RAG and guides. Require both reviews. Browser execution is separate.

W6 functional APPROVED and integrity APPROVED. All six workspace checks passed in 19.1 seconds. Node passed 381 logic assertions and the combined 464-assertion replays with 61 simulated color samples. Successful and failed dashboard simulations passed. Legacy and mixed-version tests passed. Verified all 24 generated harnesses in target/web-w6. All 30 web application files and ten native graphics replays matched P31. No physical browser rendering claim.

## VS33 — Live integer assignment and scoring

Before editing, support =, += and -= with one declared int operand including this and self references. Read current values in order, wrap signed arithmetic, reject wrong types, malformed and out-of-range serialized operands in either branch. Keep numeric literals and old inputs unchanged. Use a zero-based source index into each program's own validated counter list to keep copyable instructions. Verify determinism with unsorted declarations, a playable variable bonus example, restart, both branches, overflow and underflow in native and JS hosts. Update architecture, language guide, inventory and RAG. Run workspace, cross checks, Node and both reviews.

VS33 functional APPROVED and integrity APPROVED. All six workspace checks passed in 27.0 seconds, 259 quick tests and 86 retrieval records. All three cross-checks passed. The full Node suite passed including 14 Bonus assertions and seven signed edge cases in both Player and JavaScript. A separate local target/Bonus-VS33 build includes Bonus/Play.exe, Bonus.vproj, Studio, CLI and Web. Its bundled Player and JavaScript passed the same 14 gameplay checks. Older Players need a rebuild. Real browser rendering remains unverified.

## VS34 — Explicit Boolean comparisons

Before editing, accept ==, ===, != and !== against literal true or false on Boolean conditions. Preserve ! before equality, equality before && and ||, grouping, short-circuiting and condition limits. Reject unparenthesized chains, type coercion and malformed operators. Compile to existing terms, test truth tables and equivalent bytecode, and run shared click handlers and flags in Player and JavaScript. Update grammar, working examples and RAG. Require workspace checks, Node tests and two reviews.

VS34 functional APPROVED and integrity APPROVED. All six checks passed in 27.2 seconds with 260 quick tests. Hold, Clearance and Safety produced byte-identical programs with explicit and implicit Boolean tests. Native Player and JavaScript each passed 41 parity assertions. Verified the updated guide and 87 records. P31 still ships the equivalent earlier Hold source.

## P33 — Stable Flight source launcher

Before editing, add one FlightStudio.cmd at the workspace root. It must resolve Flight relative to itself even from a different working directory, use the current locked workspace offline, pass only the intended drawing, preserve process exit codes and leave existing kits untouched. Check success and failure in a temporary Windows fixture with spaces and special characters, then exercise the actual Studio starter and Player headlessly. Include the launcher and tests in the source inventory, document the distinction from the portable preview, update RAG, verify workspace and both reviews.

P33 functional APPROVED and integrity APPROVED. The root FlightStudio.cmd uses locked offline Cargo. Both the portable template and workspace launcher are inventoried separately. The first Windows probe incorrectly quoted its command path. The corrected fixture covers a missing drawing, spaces, ! and &, extra arguments, success and exit code 37. The first headless probe expected the moving badge position while both tracks were paused at time zero. The scene offsets give 174,298 initially and 174,304 after 800 ms with the basket moving. Both sequences passed nine combined checks using Studio, CLI and Player. All six workspace checks passed in 19.8 seconds including 260 quick tests, packaging probes and 88 retrieval records. Manual window interaction remains unverified. No kits were overwritten.

## VS35 — Scoreboard feedback through typed visibility

Before editing, add a visibility assignment that compares one int field with a signed int literal using any existing comparison spelling. Evaluate when the instruction runs. Keep existing visibility behavior, budget and hierarchy. Reject wrong types, absent scene targets, invalid slots and malformed bytecode in both branches. Add a separate Scoreboard drawing from a Flight recipe and a controller based on Bonus. Show five independently verified score markers at thresholds 5 through 25, including spend, restore and restart. Preserve original examples. Test both hosts, signed boundaries, native GPU pixels and simulated colors. Update inventory, grammar, architecture, RAG and require workspace and cross checks plus both reviews.

VS35 functional APPROVED and integrity APPROVED. Six workspace checks passed in 33.5 seconds, 261 quick tests, 89 retrieval records and all three cross-checks. Both hosts passed 94 Scoreboard replay assertions and nine boundary checks with the output states initially inverted. RTX 3080 Vulkan and Node each passed 45 color samples. The first capture invocation omitted the explicit program. Using --capture with Scoreboard.vplay produced target/Scoreboard-VS35/three-lamps.bmp. The 15-point image shows three lit markers. The local Scoreboard-VS35 directory contains the editable project, desktop tools, executable and web output. No real browser rendering verified.

## VS36 — Reuse straight-line private methods

Before editing, support private zero-argument void helpers after the constructor, declared before use, called from click handlers with or without this. Expand in order at compile time. Reject recursion, nested helper calls, parameters, conditions inside helpers, unregistered event handlers, unused helpers, duplicate members, handler/helper confusion, empty methods and excessive expanded instruction count including both branches. Preserve receiver and collect rules. Require identical bytecode and behavior for the refactored Scoreboard, tests for shared handlers, guards and malformed cases, UI locations, documentation, RAG, workspace checks and both reviews.

VS36 functional APPROVED and integrity APPROVED. All six checks passed in 32.3 seconds with 263 quick tests and 90 retrieval records. All 15,906 bytes of the Scoreboard program match the prior VS35 artifact and the separately compiled inline version. Both hosts passed the Scoreboard behavior tests and Node simulated the same 45 lamp colors. The earlier kit retains its original compiler and sources.

## P34 — Editable Scoreboard and Bonus in the desktop kit

Before editing, include both scoring examples in a fresh kit with 19 launchers and 12 scripted projects. Reconstruct Scoreboard through the editor, check its web files and bytecode against explicit inputs, validate a direct Windows editor launcher and require a fresh edit to affect both native and JS results. Require all GPU samples including a wrong lamp rejection, Node runs for all 12, workspace checks and both reviews before changing the dashboard. Keep P31 intact.

P34 functional APPROVED after correction and integrity APPROVED on re-review. All six checks passed in 19.9 seconds. The kit build passed in 57.6 seconds with 284 files, 19 launchers on RTX 3080 Vulkan, a negative lamp check, 12 project pairs and 12 web exports. Node verified 282 assertions. A temporary starting bonus of 10 lit two lamps in native and JS tests with eight checks per host. The functional review caught an incorrect preview/edit sequence. Corrected the Windows guide, RAG entry and index before approval. Checked all kit inputs before and after, repeated verify.py with 91 records and all 282 plus edited-score checks. P31 retained its 259 files. The ScoreboardStudio.cmd target was checked statically. Manual window interaction, browser rasterization and native non-Windows use remain unverified.

## VS37 — Typed Button controls

Before editing, allow public Button bindings on static layers with a click listener. Keep Button contextual for existing identifiers. Support reading local enabled and setting true, false or self-negation, including this and event.currentTarget. Start enabled and reset on restart. Disable input across the entire subtree without changing visibility, picking, animation or unrelated controls. Do not fall through to an ancestor or lower layer. Require pointer and arrow parity in native and JS hosts, including nested listeners, inactive parents, shared handlers and reactivation. Reject non-button source types, missing listeners, motion on buttons, malformed operands and invalid bytecode targets in either branch. Add an editable control example, GPU and simulated pixels, compiler and format tests, documentation, RAG, workspace and cross checks and both reviews.

VS37 functional APPROVED and integrity APPROVED. All six checks passed in 34 seconds with 264 quick tests and 92 records. Both Apple targets and Linux passed cross-checks. Native and JS hosts passed 30 input assertions including a nested control with a listener, disabled shortcuts, a disabled ancestor and reactivation. The GPU replay passed nine color checks plus one counter check on RTX 3080 Vulkan. Node matched the simulated colors. Verified a paused native capture in target/Controls-VS37. Desktop tools, Controls.vproj, Controls/Play.exe and Web are present there. Browser rendering remains unverified.

## VS38 — Author a playback panel in Studio

Before editing, reuse the Controls recipe from the current unlinked drawing. Provide two separate Studio menu actions to insert the panel as one undoable drawing edit and generate its controller in a new project with automatic attachment. Add a headless --starter-controls command for both steps. Support 1 to 14 moving layers and handle member name collisions. Preserve originals, selection/history on errors, existing controllers, and pending gestures. Reject reserved panel IDs, incompatible inline scripts, nonstatic buttons, missing control artwork and over-budget drawings. Verify undo/redo, reload, fresh and colliding output, live input in preview and Player and JS. Include compile-time files in isolated builds, update docs and RAG, run workspace and cross checks and require both reviews.

VS38 functional APPROVED and integrity APPROVED. The initial build caught an incomplete Input match. A test used the wrong Arrow import and now uses the format re-export without new dependencies. All six workspace checks passed in 30.1 seconds with 266 quick tests and 93 records. All three cross-checks and the full Node suite passed. Generated target/Panel-VS38/Controls.vproj from Flight with --starter-controls. The bundled Controls/Play.exe and Web each passed 18 behavior assertions and ten graphics replay checks, including nine GPU samples on RTX 3080 Vulkan or simulated colors in Node. ControlsStudio.cmd points at the new editable project. Interactive startup and actual browser behavior remain unverified. The approved P34 kit predates the changes. No publication.

## VS39 — Inspect local and inherited button input

Before editing, add Shift+Y to toggle a live watch of the selected preview layer. Show local and inherited enablement, nearest blocker and effective visibility separately. Keep selection and history, preserve Y, pause, restart and recovery guidance. Reset the watch on reload and design-mode return. Add enabled and local-enabled assertions for any existing layer to Player and Node/browser harnesses with strict lowercase booleans and unknown-layer rejection. Verify disabled parent and child, independent hidden state, reactivation, restart, absent selection, invalid assertions and desktop key handling. Update guides, RAG and inventories. Run workspace, renderer, cross checks, full Node suite and two independent reviews.

VS39 functional and integrity reviews initially REJECTED. The recovery warning hid the missing selection hint. Shared the hint and checked it alongside save guidance and recovery failure. Both re-reviews APPROVED. Fixed a missing test import in the initial build. All six workspace checks passed in 25.5 seconds after correction, 267 quick tests, 94 retrieval records and three cross-checks. All 35 renderer tests passed including RTX 3080 Vulkan. Full Node suite passed with 56 button assertions and nine simulated colors plus 18 generated controls checks. The preliminary Inspect-VS39 kit passed 18 behavior, ten graphics and 18 input checks per host before the warning fix. Use the next build for corrected Studio diagnostics. Physical shortcuts and browser rendering remain pending.

## P35 — Distribute the playback controls

Before editing, add Controls to a fresh desktop kit alongside the existing 19 launchers. Require recipe reproduction, an editable project, a Windows Studio shortcut, explicit and project export parity, 18 behavior and 18 input checks in Player and launcher, nine GPU samples in ten assertions and rejection of a wrong inherited state. Generate a second controller from Flight and replay both scripts. Check all thirteen web exports in Node including Controls state and simulated colors. Preserve prior kits. Update host guides, source inventory, architecture and RAG. Require workspace checks and two read-only approvals.

P35 initial reviews REJECTED. The guide confused the global web pause control with the stage buttons. Fixed all three host guides, restored Controls to the editable project lists and corrected the Windows retrieval command. Added guide checks to packaging. Both reviewers APPROVED the fresh target/VetorimPreview-P35b build. Use P35b instead of the preliminary P35 folder. Inventory verified 299 files in 55.7 seconds, including 20 launchers with RTX 3080 Vulkan samples. Generated and handwritten panels passed both replays and the launcher rejected the wrong inherited state. All 13 web outputs passed 300 Node logic assertions plus 18 Controls state and ten graphics checks with nine simulated colors. Edited Scoreboard passed eight checks per host. Verified the exact replay from the guide and all three project lists. Six workspace checks passed in 20.9 seconds. No manual GUI or physical browser validation. No publication.

## W7 — Extend browser checks to the P35 examples

Before editing, preserve W4 and W6 report validation and create a new W7 dashboard with Scoreboard, Bonus and Controls, including a restart before input and pixel replays. Verify counts, reject malformed and mislabeled reports, compare the new pages with current exports and exercise the suite in Node. Document browser limitations, update RAG and require workspace checks and two reviews.

W7 functional and integrity APPROVED. Full Node suite, five report tests and six workspace checks passed (20.2 seconds for workspace). Generated target/web-w7/index.html. Verified 27 harnesses, 39 application files and 13 graphics replays against the current sources and P35b. W7 expects 670 assertions including 119 color samples. Node simulates colors. Browser execution remains pending. W4 and W6 reports still validate separately.

## R8 — Reproduce two Flight projects from retrieved examples

Before editing, add Controls and Scoreboard to the curated workflows. Retrieve by name and intent. Require separate drawing and typed script blocks, reproduce reference scenes from Flight, compile, export web and verify 36 Controls checks including input after a restart and 94 Scoreboard checks. Preserve all previous workflows. Reject swapped controllers and incomplete records. Update docs and JSONL. Run retrieval, workspace and two reviews.

R8 functional and integrity APPROVED. Six workspace checks passed in 20.6 seconds with 97 records. Reconstructed 23 retrieved workflows with 348 assertions, including 36 for Controls and 94 for Scoreboard. Both searches ranked the intended workflow first by name and intent. Missing blocks and swapped controllers failed as required. The curated corpus in P35b predates R8.

## P36 — Prepare a reproducible desktop source archive

Before editing, update the source instructions and retrieval guide to distinguish the source and portable Studio launchers. Build a fresh offline ZIP, check all six workspace steps on extraction, verify the new examples, W7 tests and R8 records, compare the deterministic snapshot byte for byte and reject any existing destination. Require both reviews. Preserve earlier artifacts. No transfer or publication.

P36 discovery before archive build. The FlightStudio.cmd query ranked the existing preview-location record first. Consolidate launcher guidance there and test the actual first result. The dashboard rejected the approved P35b correction because its parser required digits. Require explicit recognition of P35b alongside numeric kits, preserve rejection of arbitrary suffixes even if matching folders exist, and verify the live path before packaging.

P36 initial review split. Integrity APPROVED. Functional REJECTED because the README undercounted examples and both the README and the inspect-input record named the preliminary P35 kit. Update all relevant launch guidance, assert P35b and the inventory, and build P36b in a new file. Preserve the first archive.

P36b functional and integrity APPROVED. Fresh offline extraction passed all six steps in 79.9 seconds with 97 records, 23 retrieved workflows and 348 assertions. Verified the dashboard path and checked the current 20 launchers and 13 projects against the README. The 252-member snapshot matched byte for byte before this log update. An existing destination was refused without modification. Local source archive target/Vetorim-Desktop-P36b.zip SHA-256 05060a22a77fc3504d2091cf2b020eaa94de250d697c920238e5db0247f35157. Earlier files retained. No transfer or publication.

## N8 — Scripted game and animation in the native verification report

Before editing, add Starlock and Controls to the portable native test. Build drawings using Studio recipes, save separate controller projects, reopen via CLI, verify exported bytecode and web parity against explicit sources and replay 29 game checks plus 18 motion and 18 inherited input checks. Reject swapped scripts and incomplete native evidence. Preserve the original 203 assertions, check source bytes and run Windows native graphics, workspace checks and both reviews. Update platform and retrieval instructions. Keep actual visible interaction and browser rendering unverified.

N8 functional review initially REJECTED a mistaken attribution of Player checks to Studio in the platform guide. Corrected the scope and reran all nine Studio preview replays. Both reviewers APPROVED. Windows target/windows-n8.json passed in 39.9 seconds, 267 tests, 268 Player assertions in 27 runs and discrete Vulkan graphics on all three components. Workspace passed in 23.3 seconds. Both saved projects matched explicit exports and rejected exchanged controllers. The P36b archive predates N8. Visible interaction remains unverified.

## VS40 — Verify typed controls and scoring in the Studio preview

Before editing, reconstruct Controls and Scoreboard from Flight and typed scripts. Exercise both Controls replays and the full scoring replay in Studio using the same files as Player. Verify 130 new assertions, local and inherited enablement, counters and frame correspondence, unchanged drawing, controller, selection and history after preview. Require the scripted preview tests in the native evidence and reject missing names. Update inventories, documentation and RAG. Run focused checks, workspace, native checks and two reviews.

VS40 functional and integrity APPROVED. All 11 Studio preview replays passed, including 130 new checks for Controls and Scoreboard. Native Windows target/windows-vs40.json passed in 38.4 seconds with 269 tests, 268 Player assertions and discrete Vulkan in Studio, Player and render. Six workspace checks passed in 34.9 seconds. No manual interaction or physical browser verification.

## VS41 — Create an editable project from two files

Before editing, add vetorim-studio --project scene.json controller.vts new.vproj. Validate the pair before creating a fresh project, reuse Studio persistence, preserve sources and reject incompatible scripts, invalid extensions, extra arguments and existing destinations. Use the command for native Starlock and Controls, reopen through CLI and verify bytecode, web outputs and replays against independent original inputs. Update docs and retrieval instructions, run focused tests, workspace, Windows native and both reviews.

VS41 functional and integrity APPROVED. The first retrieval check ranked generic project text ahead of --project. Preserved complete long options in search and verified the piped query with the option separator. Workspace passed in 34.4 seconds, 98 records and all three cross-checks passed. Windows target/windows-vs41b.json passed in 31.6 seconds, 269 tests, 268 Player assertions and three discrete Vulkan graphics results. Created target/Studio-VS41/Controls.vproj via --project. The launcher and Node each passed 18 behavior, ten graphics and 18 state assertions, with nine RTX 3080 Vulkan samples or simulated colors. The input script remained byte-identical. A write failure can leave an incomplete new directory. P35b is still the latest full portable kit. P36b predates the new command. No publication.

## R9 — Create editable scripted projects from retrieval records

Before editing, include runnable --project instructions in each of the four scripted workflows, verify them against their actual extracted drawing and controller blocks, and compare project exports with the original explicit-file route. Reopen and replay the saved projects independently of the original inputs. Preserve all 23 workflows and 348 replay assertions. Reject missing or stale project commands. Update guidance and run focused checks, workspace and both reviews.

R9 functional and integrity APPROVED. Controls, Scoreboard, Starlock and Tidepost now provide fixed, verified commands for assembling editable projects. The temporary input copies were removed before reopening the relocated project. Bytecode and web exports matched the direct route. Missing or stale commands failed. All six workspace checks passed in 34.3 seconds. The 98 records cover 23 tested workflows and 348 unique assertions. No physical browser or interactive window verification. No publication.

## P37 — Use Studio to build the portable examples

Before editing, replace manual project folder assembly in tests/preview.py with the approved Studio --project command for all 13 scripted examples. Check semantic drawing equivalence and controller bytes, keep exact export checks, test occupied project rejection and compare all Node outputs and 20 Windows launchers in a fresh folder. Update docs and retrieval guidance, run workspace, graphics packaging and two reviews. Leave the P35b pointer in place until both approvals.

P37 functional and integrity APPROVED. Studio assembled 13 projects and refused each second creation. All 299 files verified in 62.1 seconds, with RTX 3080 Vulkan samples for 20 launchers. The 13 Node exports passed 463 combined checks, including 300 base checks. A modified Scoreboard copy passed eight additional checks per host. The five portable panel commands passed in a temporary folder. Six workspace checks passed in 23.9 seconds. P35b stays intact. Browser rendering and manual interaction remain unverified.

## VS42 — Private integer constants

Before editing, support private const NAME:int = integer; as a compile-time field. Accept references with and without this in integer operand positions including movement, assignment, comparisons and visibility thresholds. Preserve legacy identifiers and counter slot ordering. Reject writes, duplicates, wrong types, unknown references and overflow. Require identical compiled programs and web files to the literal version, replay a working example on Player and Node, update grammar and RAG and run focused tests, workspace and two reviews.

VS42 functional and integrity APPROVED. All six workspace checks passed in 28.7 seconds, 270 Rust tests and 99 records. All three cross-checks and the full Node suite passed. The named Scoreboard variant produced identical bytecode and web files to the literal version. Built target/Constants-VS42/ScoreboardStudio.cmd and verified the bundled Player and Node with 94 behavior checks and 45 color checks each. Windows used RTX 3080 Vulkan. Node used simulated fills. The full P37 kit predates VS42.

## VS43 — Boolean constants for interactive controls

Before editing, support private const NAME:Boolean = true or false. Accept named values with optional this in flag initialization, predicate literals, flag updates, visibility and enabled assignments. Require strict type checks, unchanged flag storage and identifiers, no writes or event shadowing. Keep integer visibility thresholds. Compare a Controls variant against literal bytecode and all web assets, exercise both replays in Player and Node and add negative compiler tests. Update docs and RAG, run workspace, cross and both reviews.

VS43 functional and integrity APPROVED. All 32 compiler tests, 271 quick workspace tests, full Node suite and three cross-checks passed. Six checks took 30.5 seconds. Final guide checks covered 100 records. The named Controls program matched the literal bytecode and three web assets and passed both 18-check replays per host. target/Constants-VS43/ControlsStudio.cmd opens the new controller. Its bundled Player passed 46 checks including nine RTX 3080 Vulkan samples. Node matched with simulated colors. The full P37 kit predates VS42 and VS43. No manual GUI or browser verification. No publication.

## VS44 — Combined export from saved projects

Before editing, support vetorim-cli export name.vproj new-folder to generate project.vplay and Web/index.html, Web/style.css and Web/player.js from one compiled snapshot. Validate the project before creating any output. Refuse existing destinations, bad argument combinations and writes inside the source project. Preserve inputs and avoid overwriting partial outputs. Compare both targets against independent build and web commands on a game and an animation. Replay native and Node outputs, update documentation and RAG, verify workspace and both reviews.

VS44 functional APPROVED, integrity initially REJECTED. Verbatim Windows paths could create ambiguous names ending in spaces or periods. Added final component checks and regressions preserving an existing Release folder. Both re-reviews APPROVED. The first guide check found an option ranking tie. Exact matches in a title now break ties. Six checks passed in 24.5 seconds with 101 records and three cross-checks passed. Player and Node passed Starlock 29/40 and Controls 18/46 respectively. Separate and combined outputs were byte-identical. The documented Switches example also passed 18 state and ten graphics assertions with RTX 3080 Vulkan. Browser rendering remains pending. An I/O failure can leave a partial new folder.

## VS45 — Export both targets from Studio

Before editing, add File menu and F11 for a numbered release-N folder in the current Studio output directory. Use the live drawing and last accepted controller, excluding runtime state. Keep F6 and F7 intact. Verify occupied names, malformed controller, drag completion, selection/history, paused preview and watches, recovery hints and key modifiers. Require byte parity with separate outputs, workspace checks, Windows native graphics, cross checks, docs/RAG and both reviews.

VS45 functional and integrity APPROVED. F11 exported both targets from the live drawing and accepted controller. The regression verified byte parity, stale script handling, drag completion, occupied names, recovery guidance and paused runtime state. Workspace checks passed in 45 seconds, 102 records, all three cross-checks passed. Windows target/windows-vs45.json passed 273 tests and 268 Player assertions in 56 seconds with discrete Vulkan on three components. Actual shortcut use and browser rendering remain pending.

## P38 — Ship F11 and named constants in the portable Windows kit

Before editing, require combined CLI exports for all 13 editable projects to match the separate outputs in the kit. Verify named controls and score variants with the portable tools, including exact bytecode equality. Keep all 20 launchers, the three Studio shortcuts and prior kits, update current guide paths and document F11. Run workspace checks, fresh graphics packaging and Node checks with two reviews before switching the dashboard.

P38 functional review initially REJECTED. The named integer guide used an absent target folder. Both portable constant guides now use kit-relative executables and root outputs. Updated only the staged guide and index after checking their prior bytes, rechecked all mapped inputs and ran the examples in a clean directory without target (94 + 18 + 18 checks). Added retrieval guards. Both re-reviews APPROVED. Six checks passed in 21.6 seconds. The 301-file Windows kit passed graphics packaging in 57.6 seconds with 20 RTX 3080 Vulkan launchers, 13 editable projects and 15 exact combined comparisons. Node passed 463 composite checks plus 46 Controls and 139 Scoreboard checks for the named variants. F11 has automated coverage. Manual shortcut use and browser rendering remain unverified. No publication.

## P39 — Browse playable projects offline

Before editing, provide a static English gallery at the root of a fresh portable kit. Show all thirteen playable web examples with original previews generated by Vetorim, short instructions and direct relative links. Include the matching editable project names, keep desktop launchers discoverable and avoid external resources, telemetry and executable links. Require readable responsive layout, keyboard navigation and accessible labels. Verify every local link and preview, exact inventory, all previous launchers, Node replays, workspace, documentation and RAG. Obtain both reviews before changing the approved kit. Preserve P38 and all earlier kits. Record the distinction between static checks and real browser evidence.

P39 candidate evidence. The Windows package passed in 60.3 seconds with 315 files, 20 RTX 3080 Vulkan launchers and 15 combined export comparisons. P38 still has 301 files. Corrected the Scoreboard hint to the first three lamps of five after the build, then compared all 14 gallery files with freshly generated bytes and all mapped kit inputs with source. The standalone HTML checker rejected six mutations covering external and executable links, an unknown anchor, incorrect label, swapped preview and script injection. Six workspace checks passed in 23.7 seconds with 103 records. Node passed 300 logic checks and 463 composite checks including simulated colors, plus 46 and 139 for named variants. The edited Scoreboard passed eight checks on each host. Browser layout, interaction and native non-Windows verification remain pending. Reviews requested.

P39 functional review APPROVED and integrity review APPROVED. The Windows kit entry point is target/VetorimPreview-P39/index.html. Native browser checks remain open. No publication.

## VS46 — Launch scripted projects from the workspace

Before editing, add direct Windows workspace launchers for Starlock and Tidepost. Require offline locked Cargo, relative resolution from other working directories, no argument forwarding, clear diagnostics and failure status on missing inputs. Exercise both commands in isolation with spaces in paths. Test Studio startup, preview interaction, F7 copy and reopen, source preservation and invalid pairing. Include launchers in source inventory and retrieval, document scope, run the short workspace suite and require both reviews. Do not modify any portable kit.

VS46 initial checks found floating-point literals in the new integer-coordinate test and a mistaken assumption that the moon starts hidden. The day layer covers it. Corrected the coordinates and verified the sun changes from visible to hidden and the moon is visible after the click. The targeted Rust test passed in 0.07 seconds with both mismatched pairs rejected and both F7 copies reopened. Ten isolated Windows launcher checks passed with a stub Cargo command, including paths with spaces, ignored extra arguments, missing files and failure propagation. The first full check exposed a retrieval ranking error for StarlockStudio.cmd. Named both launchers in the guide title. Both new queries and the existing FlightStudio.cmd query pass. The 259-file source inventory includes both commands. Manual GUI launch remains unverified.

VS46 functional review APPROVED and integrity review APPROVED. Six technical checks passed in 23.3 seconds with 274 quick Rust tests and 104 retrieval records. P39 remains the approved portable kit.

## VS47 — Built-in Studio templates

Before editing, support vetorim-studio --template starlock or tidepost followed by a fresh .vproj destination. Embed the canonical drawing and controller in Studio only. Verify from a directory without examples, with spaces, rejected unknown templates, wrong arity, invalid extensions and existing paths. Preserve authored files. Require both projects to reopen in Studio, match the corresponding compiled exports, pass native and Node replays and support independent edits. Update English guides and RAG. Run the short suite and both reviews.

VS47 targeted Studio template test passed. The first integration run incorrectly invoked combined export with an explicit drawing and script. Fixed the harness to compare the project export against separate build and web commands. Both exports matched all four files. The temporary directory with spaces contained no examples. Starlock passed 29 logic and 11 graphics assertions, Tidepost passed 30 and 12. Node passed 40 and 42 composite checks. Inverted vertical input and a dark tower at dusk each passed in the modified native and Node exports. Original native exports rejected both modified expectations. Actual browser rendering remains pending.

VS47 functional review APPROVED and integrity review APPROVED. All six checks passed in 24 seconds, including 275 quick Rust tests. Cross-checks passed for both macOS architectures and Linux x64. No native run on those hosts. P39 remains unchanged.

## VS48 — Create and open from the Windows File menu

Before editing, add distinct Starlock and Tidepost creation commands in the Windows File menu. Reuse the embedded VS47 sources and exclusive numbered project writer. Show the new project name, bind its own controller and recovery key, and discard queued edits on transition. Reject unsaved and recovered drawings, block preview and dragging, skip occupied paths, and retain the current document on failure. Exercise both menu commands, collisions, blocked transitions, backup identity and exact reopened outputs. Run workspace, template replays, cross-checks, guides and RAG and request both reviews. No changes to existing kits.

VS48 candidate passed six menu tests including template switching, occupied paths, blocked gestures, preview, recovered drawings, unsaved edits, failed writes, exact controller bytes, reopen and the new recovery key. Six workspace checks passed in 33.1 seconds with 276 quick Rust tests. The separate hidden Windows GPU window passed in 0.67 seconds. Both built-in template replays and edits passed natively and with Node (40 and 42 composite checks). Both macOS architectures and Linux x64 passed cross-checks. Visible menu interaction, browser rendering and native non-Windows execution remain unverified.

VS48 functional review APPROVED and integrity review APPROVED. The P39 portable kit remains unchanged.

## P40 — Portable template creation

Before editing, produce a fresh P40 kit including VS47 and VS48. Verify that each embedded template independently creates the expected editable pair and produces the same four exported files as the explicit source workflow. Reject reuse. Include English menu and shell directions in the gallery, kit guides and RAG with version-specific paths. Verify generated links, exact inventory, 20 GPU launchers, native and Node playback, retrieval and both reviews before updating the approved kit pointer. Preserve earlier kits.

P40 Windows candidate verified 315 files in 64.6 seconds, 20 RTX 3080 Vulkan launcher runs and 17 byte-for-byte combined exports. Checked all mapped inputs and 13 gallery links and previews. All three guides share six template commands. Ran these with portable Windows binaries in a temporary directory, confirmed 29 Starlock and 30 Tidepost assertions and identical exports. Node passed 463 composite checks plus 46 and 139 for named variants. Edited Scoreboard passed eight checks on each host. Six workspace checks passed in 26.7 seconds with 276 quick Rust tests and 106 retrieval records. P39 retains 315 files. Browser rendering, visible menu use and native non-Windows verification remain pending.

P40 functional and integrity reviews REJECTED the missing shell instructions in the gallery. Added both kit-relative commands as plain text and required each exact command once in the HTML checker.

P40 correction verified. The new checker rejected the earlier staged page. Confirmed the insertion was the only difference before updating the candidate index. All 14 gallery files matched a fresh generation. Eight malformed variants were rejected, including each incorrect template command. Re-ran the six guide commands, checked the two exact gallery command strings against the executed commands, repeated Node and native checks and verified all mapped inputs. The six workspace steps passed again in 23.4 seconds.

P40 functional re-review APPROVED and integrity re-review APPROVED. The approved local Windows kit is target/VetorimPreview-P40. No publication.

## VS49 — Native menu dispatch and scripted template edits

Before editing, exercise the real Studio File menu through a hidden Windows window and native WM_COMMAND dispatch by displayed label. Use a Windows test-only renderer feature without new packages or normal runtime dependencies. Verify exact input delivery for both template actions and reject a missing label. Feed the delivered commands through Studio. In temporary projects, reject an invalid controller reload without changing the accepted program, then apply distinct valid script edits, check gameplay or light state and reopen the saved copy. Verify combined F11 outputs against edited project exports, preserve the original drawings and run the fast suite, GPU smoke test, template replays, cross-checks and both reviews. Keep visible human interaction and real browser rendering distinct from automation.

VS49 candidate. The focused test passed in 0.23 seconds. Added an explicit check for the reload diagnostic, then passed all six workspace checks in 36.9 seconds with 277 quick Rust tests. Native File label dispatch delivered both template events, and a missing label delivered none. In each case the invalid reload retained the accepted program. The edited script changed gameplay or lighting. F7 reopen and all four F11 outputs matched. A separate GPU window check passed in 0.70 seconds. Native and Node template checks passed (40 and 42 composite checks plus edited behavior). Normal Cargo feature resolution excludes menu-test. Apple Silicon, Intel macOS and Linux x64 cross-checks passed. Visible menus, external editor interaction, native non-Windows execution and real browser rendering remain unverified.

VS49 functional review APPROVED and integrity review APPROVED. The portable kit remains P40.

## VS50 — Negate an integer constant

Before editing, allow -STEP and -this.STEP wherever an integer constant operand is legal, including initializers for mutable fields, movement, comparisons, visibility and updates. Preserve literal-only constant definitions and signed literal limits. Reject negating mutable fields, unknown or Boolean values, double signs, and negation of the minimum integer with a positioned diagnostic. Compile equivalent scripts to identical programs with no VM or web format change. Exercise a Starlock variant using one step constant for all four directions. Require exact native and web exports, native and Node replays, fast checks, updated English grammar, RAG and both reviews. Preserve the original template and P40.

VS50 focused test initially used a block comment between the sign and the identifier. The scanner supports line comments only. Replaced the fixture with a line comment and newline without extending the comment grammar. Literal equivalence and positioned failures passed.

VS50 candidate. All six workspace checks passed in 28.8 seconds with 278 quick Rust tests. The grid-step variant matched the original Starlock bytecode, HTML, CSS and JavaScript byte for byte. The template suite passed 40 and 42 composite checks plus edited behavior in native and Node runs. The independent board traversal covered 15 reachable cells with four arrow directions and four pointer controls, 480 checks on each host for the signed variant. Replayed the original and repainted game as well. Browser rendering remains unverified.

VS50 functional review APPROVED and integrity review APPROVED. The source inventory contains the new example. Cross-checks passed on both macOS targets and Linux x64. P40 predates the language change.

## P41 — Desktop source snapshot

Before editing, prepare a fresh Vetorim-Desktop-P41.zip from the explicit source inventory. Require the two scripted launchers, gallery generator, template checks, signed grid example, native dispatch and retrieval guides. Test a clean extraction with offline Cargo, the six workspace checks, native replays and optional Windows template checks using Node and a GPU. Verify the archive against the exact input snapshot and reject reuse. Keep existing distributions unchanged. Update source directions and RAG. Require two reviews. Record the digest outside the ZIP and distinguish native Windows results from cross-checks.

P41 functional review APPROVED and integrity review APPROVED. target/Vetorim-Desktop-P41.zip includes 261 files, SHA-256 2583cc3f2ec25bba4d3fc8b1913da6386657365011fc0b199985f99b63a7a968. Isolated Windows verification passed in 122.9 seconds with 278 quick Rust tests, 109 retrieval records, 23 workflows with 348 assertions, 40 and 42 template composite checks plus edits, and 27 desktop replays with 268 checks. Reconstructed ZIP bytes match and the existing output is protected. Injected failures at both optional checks prevented archive creation. P40 remains the Windows portable kit. No publication, non-Windows execution or browser verification.

## VS51 — Multiline source comments

Before editing, accept non-nesting /* ... */ comments wherever whitespace is permitted. Keep line comments, identifier and operator boundaries, the byte limit, BOM handling and source positions for shared handlers and errors across LF, CRLF and CR. Report an unterminated block at the opening slash, including after a complete class. Test comments adjacent to signs and declarations, deceptive embedded syntax and malformed boundaries. Add a commented grid example, prove export equivalence, rerun template replays, workspace, cross-checks, docs, retrieval and two reviews. Keep P41 and P40 unchanged.

VS51 initial boundary test used the click-only compile_script API for Dispatch, which has arrow bindings. Changed all comment fixtures for that controller to compile_with_locations so invalid-input tests also cannot pass merely because of keyboard bindings.

VS51 candidate. All 34 compiler tests passed, including the byte boundary, split tokens, line endings, BOM, malformed delimiters and shared listener locations. The template harness verified identical bytecode and all three web files for the commented grid variant. Native and Node checks passed with 40 and 42 composite checks plus edits. Six workspace steps passed in 31.9 seconds with 279 quick Rust tests and 110 retrieval records. Both macOS targets and Linux x64 passed cross-checks. Native evidence is Windows only. Browser rendering remains pending.

VS51 functional review REJECTED a stale VS50 example command. Corrected the language guide and grid-step retrieval entry to require VS51 for the commented example and identify the uncommented P41 copy. Added coverage to check both version notes.

VS51 functional and integrity re-reviews APPROVED. Both corrected example guides passed regression checks. Rebuilt the P41 and VS51 variants with matching bytecode and 29 checks each. All six workspace steps passed again in 21.5 seconds. The previously verified P41 digest is unchanged.

## VS52 — Point to the failing script column

Before editing, reopen rejected F4 controller edits at the one-based compiler line and column. Preserve selected-handler navigation, source text, cancel and exclusive save behavior, and the existing public line-only renderer entry point. Map scalar columns to native UTF-16 offsets across CRLF, LF, CR, an initial BOM, tabs, non-BMP text, blank lines, end of line and long sources. Keep positions inside the intended line and use safe fallback coordinates for non-source errors. Require actual hidden dialog insertion tests and Studio retry tests, a quick workspace pass, cross-checks, English documentation and RAG plus independent reviews.

VS52 initial compilation exposed an incomplete replacement of the old line-index call. Replaced the call with a normalized UTF-16 caret offset. The focused Windows dialog and Studio retry tests passed. Verified seven insertion points including mixed endings, Unicode, a tab and BOM, a blank line, trailing newline, invalid row, bounded column and a line beyond 32K UTF-16 units. Cancel left the original project unchanged.

VS52 functional and integrity reviews APPROVED. Six workspace steps passed in 32 seconds, with 281 quick Rust tests and 111 retrieval records. Both macOS targets and Linux x64 passed cross-checks. Native editor tests ran on Windows only.

## VS53 — Check a script draft before saving

Before editing, add a Windows F4 Check script action. Validate both syntax and scene bindings using Studio's existing link path. Return precise errors or explicit success and preserve the draft for correction or saving. Checking must never create a file, attach the draft or alter the current scene. Preserve Cancel, Save project copy and the public legacy renderer APIs. Exercise the native dialog, invalid and valid drafts, cancellation, save after validation, active controller preservation and file inventory. Run workspace checks, cross-checks, documentation, RAG and two reviews.

VS53 initial compilation found an unintended replacement in the handler lookup path. Restored the original location-aware lookup. The dedicated native dialog and Studio tests passed, including exact Unicode insertion after validation, stale feedback clearing, no output on check, invalid syntax, missing scene layer, cancel and separate save.

VS53 candidate. Six workspace checks passed in 32.4 seconds with 283 quick Rust tests and 112 retrieval records. Cross-checks passed for Linux x64 and both macOS targets. The automated Windows control tests and Studio link tests are separate. Manual interaction and native non-Windows verification remain open.

VS53 functional and integrity reviews APPROVED. The workspace build includes Check script. P40 and P41 predate this action.

## P42 — Portable script editing

Before editing, build a fresh P42 Windows kit with VS52 caret navigation, VS53 Check script and the VS51 commented grid example. Provide English directions and exact kit-relative examples in the walkthrough and retrieval guide. Keep both original templates and the offline gallery. Compare the signed project to all four Starlock exports. Require actual kit command replay, invalid script rejection, exact inventory, 20 GPU launchers, Node simulations, full workspace checks and both reviews. Do not change earlier kits or claim visible GUI or real browser testing.

P42 candidate verified 316 files in 64.6 seconds with 20 RTX 3080 Vulkan launcher runs, 18 exact combined exports and rejection of an unfinished grid comment without project creation. P40 retains 315 files. All 13 gallery links, previews and mapped inputs passed. Node passed 463 composite checks and 46 plus 139 for named variants. Ran all nine kit template and grid commands from the guides. Verified original game, original animation and signed grid with 29, 30 and 29 checks. The packaged CLI rejected the Tidepost draft missing a semicolon at 19:5, then accepted the correction. The resulting Player export passed both light checks. Six workspace checks passed in 30.3 seconds, 283 quick Rust tests and 113 retrieval records. Manual clicks and browser rendering remain unverified.

P42 functional and integrity reviews APPROVED. The local Windows kit is target/VetorimPreview-P42. No publication.

## VS54 — Exercise native draft correction end to end

Before editing, drive the Windows Studio F4 path with both embedded templates in temporary directories. Use the existing menu-test dev feature only. Submit an invalid draft in the real native editor, check the exact diagnostic, insert a correction at the returned caret and check again. Confirm stale feedback clears. Test Cancel and Save project copy, unchanged originals, the new controller attachment, changed preview behavior, reopening and all four F11 files. Ensure bounded interaction, no external window control, no production feature dependency, full workspace and cross-checks, English documentation and RAG plus independent reviews.

VS54 focused Windows test passed in 0.23 seconds. Exact errors at 16:9 for Starlock and 19:5 for Tidepost were followed by changed and valid feedback. Cancellation kept the original files and attachment. Saved controllers contained the inserted semicolon at the indicated position. Preview and F11 export checks passed for the modified game and animation. The test uses initialization messages and omits active-owner lookup. It does not verify manual clicks or browser presentation.

VS54 functional and integrity reviews APPROVED. Six workspace checks passed in 34.2 seconds, with 284 quick tests and 114 retrieval records. Normal Studio feature resolution excludes menu-test. macOS x64, Apple Silicon and Linux x64 passed cross-checks.

## VS55 — Scrub the Windows Studio preview

Before editing, give timed or animated previews a visible pointer timeline inside the status strip, outside the 900 by 540 stage. Support press and captured drag in both directions, clamp endpoints, pause on seek and restart simulation as with keyboard inspection. Prefer the scene deadline, then the selected motion, then the longest motion. End timed inspection at the deadline and stop loop inspection at the last millisecond. Preserve stage gestures, editing, undo, keyboard shortcuts, Player behavior and exports. Do not display the track for static scenes or design mode. Test precision, deadline, fresh scene equivalence, pointer capture and painted pixels, workspace, cross-checks, English guides, RAG and both reviews.

VS55 hidden window and Studio seek tests passed. The first Windows GDI pixel check found an unpainted final stage row with the existing null-pen Rectangle call. Changed the background and status fills to FillRect, added bottom-right corner assertions and retained the final row assertion. Both desktop::pixels and the explicit GPU window test passed, including the track, playhead and removal of the strip.

VS55 functional review APPROVED and integrity review APPROVED. Six workspace checks passed in 38.3 seconds, with 286 Rust tests and 115 retrieval records. Cross-checks passed for both macOS targets and Linux x64. Native and Node template suites passed including the 40 and 42 composite checks and both edited controllers. Visible manual interaction and real browser rendering are still unverified. The updated executable is in target/debug. P42 remains the previous portable kit.

## VS56 — Select weighted destinations on the Windows timeline

Before editing, show distinct markers for the selected autoplay track's first-cycle destinations, aligned with Shift+B inspection including weights and the return leg. Exclude loop boundaries and arrivals at or beyond a deadline. Markers must seek to the exact rounded millisecond, pause, support J/L browsing and Space back to editing. Keep both rail endpoints accessible. For overlapping markers use the nearest position then the earlier destination. Retain free scrubbing, other renderer entry points, keyboard navigation, stage input, Player and source history. Test graphics, hidden window dispatch, deadline filtering, nonplaying and unselected tracks, rounding and editing recovery. Run workspace and cross-checks, docs, RAG and both reviews.

VS56 initial focused tests passed. Hidden Windows dispatch selected a marker then clamped the captured drag at both edges. Studio checked a 4801 ms weighted path, exact 2401 ms selection and matching Shift+B, J/L and Space behavior, unselected and disabled autoplay tracks, and deadline filtering. Added a visible tip over the playhead and a pixel assertion for overlap.

VS56 functional and integrity reviews APPROVED. Six checks passed in 39.5 seconds with 288 quick Rust tests and 116 retrieval entries. The explicit GPU test, both template suites and checks for Linux x64 and macOS on Intel and Apple silicon passed. No manual input or native non-Windows execution claimed.

## P43 — Portable Windows timeline

Before packaging, require a fresh kit with VS56 Studio matching the workspace target build, intact FlightStudio.cmd and Orbit input, exact portable directions in START.md and RAG, and unchanged P42. Require inventory verification, 20 GPU launcher runs, gallery and Node checks, template and draft replays, all six workspace checks and two independent approvals. Preserve prior kits and separate automated Windows tests from manual and browser verification.

P43 verified 316 files in 62.1 seconds, 20 RTX 3080 Vulkan launcher runs and 18 matching combined exports. Studio matched the x86_64-pc-windows-msvc target binary byte for byte. The portable Flight launcher matched its template and points to examples/flight.json. Flight and Orbit matched source and passed the packaged CLI with 23 and 42 objects. START.md and RAG include the Orbit command. The P42 path and content digest was identical before and after. All 13 gallery links and previews passed. Node passed 463 composite checks plus 46 and 139 named checks. The nine guide commands passed including 29, 30 and 29 replay assertions. The Tidepost draft failed as expected at 19:5 then passed after correction and replayed both light checks. Six workspace checks passed in 23.7 seconds including 288 quick Rust tests. No manual launcher or browser interaction claimed.

P43 functional and integrity reviews APPROVED. The current local Windows kit is target/VetorimPreview-P43. No publication.

## VS57 — Fine Windows timeline navigation

Before editing, use comma and period for backward and forward inspection by 1 ms, or 10 ms with Shift. Ignore repeats and Ctrl combinations. Start from the displayed loop phase or deadline time, clamp at zero and the final inspectable millisecond, discard the current transport tick, restart simulation like scrubbing, clear destination focus and pause. Keep N as live 100 ms advance. Leave static scenes, design mode, source and history alone. Test Windows mapping, marker transitions, multiple cycles, timed and untimed limits, fresh rendering and existing commands. Require six checks, cross-checks, documentation, RAG and both reviews.

VS57 focused Studio and Windows key tests passed. Compared positions against independent fresh simulation frames. Checked repeat and modifier behavior, multiple cycles, the 4799 ms loop edge, 4999 to 5000 ms round edge, clearing marker focus, static playback and unchanged editing history.

VS57 first review REJECTED by both reviewers. A queued mouse release or standalone Shift press before a timed nudge allowed an unwanted wall-clock tick. Added regressions for both sequences and an earlier gameplay click at the deadline.

VS57 regression reproduced before correction. The timed input scan now skips passive releases, drag notifications and standalone modifiers before transport. A gameplay press still consumes elapsed time. Focused regression and six checks passed in the corrected build, with 290 quick Rust tests, 117 retrieval entries, 29.4 seconds for validation and successful cross-checks for Linux x64 and macOS Intel and Apple silicon. Functional and integrity re-reviews APPROVED. Windows input mapping tested automatically. Manual interaction pending. P43 remains unchanged.

## VS58 — Checked integer constant expressions

Before editing, support earlier private int constants including aliases and this.NAME, signed atoms, parentheses, multiplication before addition and subtraction, and left associativity. Limit nesting to 16 groups and total atoms to 64 per declaration. Reject intermediate signed 32-bit overflow at its operator, unsupported operators, invalid tokens, mutable operands, Boolean values, self references and forward references. Preserve decimal and negation boundaries. Replace the old negative alias case with positive alias coverage and a negative forward reference. Keep Boolean declarations literal-only, ordinary expressions and both runtimes unchanged. Require focused tests, a derived Starlock grid export identical across bytecode and all three web files, native and Node replay, six checks, cross-checks, English reference, retrieval and two reviews.

VS58 test-first run rejected the alias at 3:26. After folding was implemented, 34 compiler tests passed and the old VS50 rejection of -STEP in a later declaration failed. VS58 intentionally enables that declaration. Added equality against the literal program and retained a rejection for -LOW declared later.

VS58 all 35 compiler tests passed. The derived grid matched the original four Starlock artifacts byte for byte. Native replay passed 29 state and 11 pixel checks. Node passed 40 Starlock and 42 Tidepost composite checks. Both edited controllers passed their changed behavior checks.

VS58 functional and integrity reviews APPROVED. Six checks passed in 33.8 seconds with 291 Rust tests and 118 retrieval records. All three cross-checks passed. The new language feature is available in the workspace build. P43 and the public snapshot remain unchanged.

## VS59 — Derived movement offsets

Before implementation, allow checked constant sums and products independently on both moveBy axes, using VS58 syntax and bounds. Preserve movement limits after folding, reject mutable, Boolean and overflow cases, and keep counter and predicate syntax unchanged. Require equality to literal instructions, all four Starlock artifacts from direct axis formulas, native and Node replays, workspace and cross-checks, updated grammar and RAG, and both reviews.

VS59 all 35 compiler tests passed, including independent 64-operand axis budgets and movement range checks. Signed, computed and direct axis variants matched all four original files. Native replays and Node simulations passed with 40 Starlock and 42 Tidepost composite checks plus edited behavior.

VS59 functional and integrity reviews APPROVED. Six checks passed in 35.8 seconds with 292 quick tests and 119 retrieval entries. Linux x64 and both macOS compile checks passed. Browser rendering and native non-Windows playback remain unverified. No publication or changes to earlier kits.

## VS60 — Editable Starlock movement formulas

Before editing, add a separate English controller for the unchanged Starlock scene. Keep all four offsets consistent when one scale changes. Confirm original bytecode, HTML, CSS and JavaScript equality plus native and Node replay. Test Studio with temporary files, invalid overflow reload without state loss, a changed scale moving the ship and child, F7 copy, fresh reopen, unchanged source, restored default and distinct F11 exports. Keep existing templates and kits intact. Document the workflow and retrieval query. Require six checks, cross-checks and both reviews.

VS60 Studio round trip passed. An overflowing SCALE failed F5 while preserving the original compiled controller. F7 and fresh startup retained the 75-pixel step in all four directions for ship and cockpit. Restoring 4 recovered 100 pixels. F11 produced distinct exports and restored all four baseline files. The CLI checked 232 objects and six listeners. The formula project matched all four original Starlock files. Player and Node passed 40 default and six reduced-scale checks each. Tidepost retained 42 checks plus changed behavior.

VS60 functional and integrity reviews APPROVED. All six workspace checks passed in 27.7 seconds with 292 quick Rust tests and 120 retrieval records. Linux x64 and both macOS cross-checks passed. The reduced scale demonstrates offsets only and does not change the board. Browser rendering, manual interaction and non-Windows execution remain unverified. No changes to P43 or publication.

## 2026-12-25 — Session paused at maintainer request

Wait for the maintainer to resume. VS60 is the last approved increment. Both reviewers finished. No active local build, verification or packaging job was detected. P43 remains the latest portable kit. P44 was inspected for planning only and its destination does not exist. No publication. On resume, recheck workspace status and define P44 criteria before editing. Include the fine timeline controls and grid-formulas.vts, test the packaged tools and preserve P43.

## 2026-12-26 — Autonomous development resumed

Approved sequence after P44: VS61 Studio visual workspace, VS62 object properties, VS63 layer hierarchy, VS64 visual keyframe editing, VS65 script highlighting and diagnostics, VS66 reusable components and VS67 real browser verification. Require two independent approvals per increment.

## P44 — Portable Windows formula grid

Before editing, require a fresh Windows kit with GridStudio.cmd opening the separate formula controller, unchanged Flight launcher, fine timeline instructions, matching Studio binary, verified original and scaled replays in Player and Node, rejected overflow without project creation, 19 identical combined exports, 20 GPU launcher checks, exact inventory and unchanged P43 digest. Correct the inaccurate signed-constant note in START.md. Run six workspace checks, verify RAG and require both reviews. Keep the package local.

P44 candidate verified 318 files in 103.2 seconds with 20 RTX 3080 Vulkan runs and 19 exact combined exports. The P43 path and content digest remained a9eb9fb3c8b53897d053152f4b9cc4939cdd9e65beda9ed7cc5275975607a33a. Only examples/grid-formulas.vts and GridStudio.cmd were added to the inventory. The Flight launcher was unchanged, Studio matched the Windows target build, and kit-relative directions were present. Tested packaged tools against both scales, 29 logic and 11 pixel assertions at scale 4 plus six at scale 3, matched in Node. Overflow was rejected without creating a project. Six checks passed in 35.3 seconds, 292 Rust tests, 121 retrieval records and 348 assertions across 23 examples. No manual interaction or browser run claimed.

P44 first review. Integrity approved, functional review rejected the signed movement explanation in the portable guide. The source START.md had already been corrected. Clarified the portable guide and retrieval text with STEP = 100 and the direction signs. Recheck the three affected files and repeat both reviews.

P44 functional and integrity re-reviews APPROVED. Verified that the corrected guide, RAG and corpus match the workspace byte for byte. Both scales passed again. All six checks passed in 19.7 seconds. P44 is the current local Windows kit.

## VS61 — Studio command bar

Before implementation, add a Windows Studio command bar above the stage with distinct Design and Preview actions, highlighted mode and primary action, visible hover and press states and a compact set of labelled buttons. Drive commands through existing Studio input handling. Require release on the original button, cancel on capture loss or mode change, isolate toolbar clicks from the stage and keep the full 900 by 540 stage coordinate system, existing rail and Player intact. Test layout, edge hits, cancellation, hidden native input, pixels and mode switching, six checks, platform compile checks, documentation, RAG and both reviews.

VS61 candidate. Hidden native dispatch exercised activation, release outside, empty gap, capture loss, mode changes, stage origin, timeline midpoint and GDI highlight pixels. Studio exercised creation, undo and redo, pause and resume, stepping, rewind and return to editing. The separate GPU smoke test passed. Added toolbar.rs and the VS60 example to the clean build inventory. Six checks passed in 26.1 seconds with 295 Rust tests, 122 retrieval records and 348 assertions across 23 workflows. Cross-checks passed for Linux x64 and both macOS architectures. Manual interaction remains unverified.

VS61 first reviews REJECTED. The release guard dropped valid rapid clicks and clicks after Shift. An opposite button pressed over the toolbar during stage capture could start an unintended target edit or end the active gesture. Require native regressions for both orders, same-batch commands, a modifier and stale mode commands.

VS61 reproduced the missing second command before correction. Pending commands are delivered in order after rechecking the bar. Opposite button events cannot replace an active stage gesture. Hidden native dispatch tested rapid clicks, Shift, stale commands, and both mouse button orders. Studio verified a single reversible edit for each stage gesture. Four focused tests, explicit GPU smoke, six checks in 25.3 seconds including 296 Rust tests, and three cross-checks passed. Functional and integrity re-reviews APPROVED.

## VS62 — Windows object properties

Before editing, add a right-side inspector in Studio with object identity, parent, shape, color, position and size. Expose position, size, fill and rename actions through existing input handling. Require clear empty and preview states, selection refresh, reversible edits, protection from stale clicks and stage interaction, and unchanged Player, stage and export sizes. Verify native dispatch, pixels, parented motion, undo, redo and persistence, six checks, cross-checks, documentation, RAG and both reviews.

VS62 five focused tests passed. Hidden Windows input exercised the panel in Preview and Design, selection changes during a press, release outside the panel and right-click isolation. GDI confirmed the cockpit swatch and panel extent. Studio checked local and stage position, unchanged motion, size, color, rename, six undos and redos, JSON round trip and selection refresh.

VS62 functional and integrity reviews APPROVED. Six checks passed in 26 seconds including 297 Rust tests and 123 retrieval entries. GPU smoke and three cross-checks passed. Manual review remains pending.

## VS63 — Layer hierarchy

Before editing, show a paged, indented, selectable layer tree below Properties. Use parent-first order, frontmost siblings first, with stable source indices even for parents declared after children. Highlight the selection, follow stage selection and support navigating all pages, including covered objects and partial final pages. Reject stale targets, avoid preview actions, and preserve source, history, Player and stage geometry. Test native dispatch and pixels, selection and paging on Starlock, parent edits and undo, six checks, cross-checks, English documentation, RAG and both reviews.

VS63 six focused tests passed. Hidden Windows dispatch verified selection, next and disabled previous buttons, a stale row after Tab and selection highlight pixels. Studio visited all 232 Starlock objects across 39 pages including the four-row final page. Returning through the pages kept the source and history unchanged. Reversed source order, detachment and undo preserved parent resolution.

VS63 initial validation stopped on a Clippy range-pattern diagnostic in the hidden window test. Used an inclusive range and added explicit sibling order checks. No lint suppression.

VS63 functional and integrity reviews APPROVED. Six checks passed in 29.9 seconds with 298 quick Rust tests and 124 retrieval records. Explicit GPU smoke and three cross-checks passed. Manual interaction, browser rendering and native non-Windows playback remain unverified.

## VS64 — Visual keyframe timing

Before editing, add a Design timeline for selected animated objects. Click a destination to select it and drag to retime it using valid integer leg weights. Keep the total period, order, geometry and other arrival times stable where representable. Show the actual snapped position. Preserve the closing leg, avoid changes on a simple click, cancel stale or interrupted gestures and commit one reversible edit per drag. Keep Preview seeking and Player intact. Test edge drags, unequal weights, hidden window dispatch, selection changes, persistence, replay and export consistency, six checks, cross-checks, documentation, RAG and both reviews.

VS64 focused tests passed. Hidden native clicks selected a stop, committed 375 thousandths, and cancelled on Esc, changed selection and capture loss. GDI pixels confirmed both marker colors. Edge cases covered uneven and saturated weights and exact preservation of all unaffected boundaries. Studio moved the first Orbit destination from 1200 to 1800 ms, undid and redid once, persisted the source and played the combined export. Packaged scene logic was also checked with Player and Node at 1800, 2400, 3600 and 4800 ms. Starlock and Tidepost template suites passed.

VS64 functional and integrity reviews APPROVED. Six checks passed in 23.6 seconds including 300 quick Rust tests and 125 retrieval records. GPU smoke and all three cross-checks passed. Manual and real browser use remain unverified.

## VS65 — Script highlighting and diagnostics

Before edits, color keywords, types, numeric literals and line or block comments in the Windows F4 editor. Show a compiler error at the offending location, clear stale diagnostics after an edit and preserve native text, selection, caret, undo, validation, cancel and save. Keep lexical painting separate from compilation. Test Unicode and CRLF offsets, comments, incomplete input, native editor drawing and correction, six checks and cross-checks. Update English documentation and RAG and require both reviews.

VS65 initial compile caught a missing terminator in the lexical scanner. Corrected before running the editor tests.

VS65 pixel checks passed but a selection replacement followed by one EM_UNDO removed the insertion without restoring the selected prefix. Compare that operation to an unmodified Windows EDIT and independently require exact restoration after a plain insertion.

VS65 five renderer tests and Studio native_script_correction passed. The pixel test found all four token colors, the diagnostic mark and its removal. Selection and native undo behavior matched the original control. Undo after a plain insertion restored the exact text. The selection replacement behavior also occurred in the control without highlighting. Unicode, block comments, save and cancel checks passed.

VS65 functional approval and integrity rejection. Horizontal coordinates from EM_POSFROMCHAR can wrap after 65536 pixels. Added a native hidden-control test for an offscreen keyword and diagnostic mark at one coordinate cycle.

The native offscreen example already returned clean pixels on this Windows build. Added a viewport guard independent of that behavior. Resolve both edges via EM_CHARFROMPOS before coloring text or marking errors. Leave individual rows over 65535 UTF-16 units to the native control.

The added horizontal scrolling test initially sampled only 500 of 600 pixels. EM_POSFROMCHAR located the visible token at x=551. The test now scrolls explicitly and samples the full control width, requiring visible keyword and error colors as well as no offscreen paint.

VS65 functional and integrity re-reviews APPROVED. Native horizontal scrolling and offscreen tests passed along with Studio draft correction, GPU smoke, six checks in 26.7 seconds, 302 Rust tests, 126 retrieval records and three cross-checks. Visible-window testing is still pending. P44 is unchanged.

## VS66 — Reusable component library

Before editing, provide Windows Studio menu actions for saving the selected visual hierarchy as a reusable file and inserting independent copies into a drawing. Preserve relative order, children, motion and internal click references. Keep source controllers separate. Avoid conflicting IDs and shortcuts. Reject incompatible content and external dependencies with clear errors. Preserve existing files, cancel without mutation, commit each insertion as one undoable change. Verify multiple instances in another scene, persistence, runtime and export, negative cases, menu wiring, six checks, cross-checks, English instructions and RAG. Require both independent reviews.

VS66 three focused Studio tests passed. The first template harness used combined CLI export on a JSON drawing, which correctly requires a .vproj directory. Updated the harness to check the drawing, build its Player file and export that file with the web command. Studio F11 separately covers combined export.

VS66 corrected template harness verified independent clicks in both Player and Node and rejected an occupied output without modifying it. The CLI accepted the three-object sample. Retimed Orbit, Starlock and Tidepost checks passed.

VS66 candidate passed four focused tests, Windows GPU smoke, six checks in 28.5 seconds, 306 quick tests, 127 retrieval records and 348 assertions in 23 workflows. All-target checks passed for Linux x64 and both Mac architectures. No native Mac or Linux run.

VS66 functional and integrity reviews APPROVED. The Windows file picker remains manually unverified. Existing kits are unchanged.

## VS67 — Real browser verification

Before editing, exercise fresh Starlock and Tidepost Studio projects, persist controller changes and export both versions. Require matching native and real browser results for arrow movement, clicks, restart, time and Canvas pixels, plus changed behavior in each edited export. Include retimed Orbit and two independent component instances. Record browser version and exact counts. Reject incorrect or missing verdicts. Use only the normal project headless test with standard security settings on fresh test outputs. Respect prior restrictions on embedded file access. No old dashboard access. Node is supporting evidence only. Require documented commands, local checks and two independent reviews before acceptance.

VS67 first normal headless runs on fresh component exports failed before a verdict. Chrome 159.0.8154.113 could not launch Crashpad. Edge 159.0.4402.78 timed out at 15 seconds. No security changes, alternate browser route or access to restricted pages. Added local evidence collection for a standard Windows run.

VS67 supporting checks passed for templates, Player and Node, including edited behaviors. Six checks passed with 306 Rust tests and 128 retrieval records. Added a separate comparison against regenerated exports to detect stale reports.

VS67 readiness only. Two independent regenerations matched across all six distinct players and replay scripts. Six report tests passed including wrong counts, missing and duplicate verdicts, mixed identities, changed player digest and size limit. All six workspace checks passed with 306 Rust tests, 128 records and 348 assertions across 23 workflows. No VS67 browser report yet. Browser acceptance remains open.

VS67 readiness review. Functional READY, integrity REJECTED because the reduced browser user agent cannot establish a full executable version. Add independent product version validation during collection and comparison. Require both readiness reviews again. Final acceptance still requires the real run.

VS67 corrected version checks passed six report tests. Normal Windows file metadata reads returned Chrome 159.0.8154.113 and Edge 159.0.4402.78. Both report creation and comparison reject missing, reduced, malformed or inconsistent versions. No browser launch or acceptance inferred.

Independent VS66 portable verification while browser evidence is pending. Create a fresh target/VetorimStudio-VS66 test copy with the approved Windows Studio and probe example. Check all launcher graphics, combined exports, gallery, packaged component insertion, saved and edited game and animation, English guide, workspace checks and both reviewers. Keep P44 as the numbered baseline and compare its file digest before and after. Initial digest 3b81a7e0c9ec234d5a34cf16f50bd1a820387da918999d6e14ed414a41bfb004.

Corrected VS67 readiness checks passed all six workspace checks in 25.2 seconds. The separate portable test originally omitted the Node fixture from its temporary harness. Supply tests/web_host.js from the workspace for the test only.

VS67 functional and integrity re-reviews APPROVED for collection readiness only. The initial launcher fixture inherited system Program Files values. A temporary copy using explicit fixture paths and batch stubs passed browser selection and error propagation checks. No real browser verdict yet.

VS66 portable candidate verified 319 files in 64.7 seconds with 20 RTX 3080 runs, 19 matching combined exports and 13 gallery checks. The inventory adds only examples/probe.vcomp to the P44 paths. P44 digest unchanged. All three binaries matched the native target build. The corrected temporary harness ran packaged tools and examples with the workspace Node fixture. Both component instances, retimed Orbit, built-in Starlock and Tidepost projects, their changed controllers and all formula cases passed. Six workspace checks passed in 25.2 seconds.

VS66 portable verification APPROVED by both reviewers. Launch target/VetorimStudio-VS66/vetorim-studio.exe. The P44 numbered baseline is unchanged. VS67 is waiting for a real browser run of BrowserCheck.cmd. On resumption inspect the latest target/VS67-*.json, compare it with python -B tests/templates.py --verify-report using the actual path, check the reported version and counts and obtain both final reviews. Do not claim a browser pass from Node or fixtures.

VS67 follow-up. No target/VS67-*.json or active Python or Cargo job found. Fresh temporary test pages for all six cases had a single 900 by 540 canvas, deferred player.js before check.js and valid syntax in all twelve scripts under node --check. No browser launch, rendering evidence or new acceptance inferred. Awaiting BrowserCheck.cmd on the Windows desktop.

VS67 blocked after three consecutive turns without real browser evidence. No running template job or VS67 report was found at the last check. All independent checks are complete. Resume after BrowserCheck.cmd produces a report or the maintainer supplies the launch error. Compare the report with fresh exports and obtain both final reviews before acceptance.

## Approved development sequence after VS66

The maintainer authorized autonomous work across A language, B display transforms, C vector drawing, D animation tracks and E UI and media. Keep VS67 pending separately. Prioritize arrays and floating-point numbers. Continue after both independent approvals at each increment.

## VS68 — Typed Array fields

Before editing, support private mutable Array<int> fields initialized with typed literals, earlier constants and checked expressions. Provide zero-based constant indices, length as a read-only constant operand, element updates, comparisons, helper and event access, isolation, restart and strict bounds. Keep v1 bytecode compatible using the existing 32 private/public integer slots. Reject invalid types, unsupported dynamic access, name collisions and oversized programs without panics. Check Studio project persistence, Player and web logic on a shared example, diagnostics, highlighting, documentation, retrieval, six checks and both independent reviews. Dynamic indexing and resizing are subsequent work.

VS68 focused tests passed for field isolation, 32-slot boundary, typed declarations, out-of-range indices, invalid assignments and helper expansion. The new Inventory project retained the script bytes and passed nine assertions in both Player and Node. Added a lexical pass to keep generated names independent of comments.

VS68 candidate passed all six checks in 35.4 seconds with 308 quick Rust tests, 129 records and 348 assertions in 23 workflows. The portable VS66 Player also ran all nine assertions on freshly compiled Inventory bytecode. No browser result claimed.

VS68 functional and integrity reviews REJECTED. The initial EBNF included declarations but omitted indexed int references and length operands. Corrected the productions for operands, updates, comparisons and visibility thresholds. Added documentation guards without expanding receiver syntax.

VS68 functional and integrity re-reviews APPROVED. Six checks passed in 20.4 seconds with 308 quick tests and all retrieval checks. The workspace compiler includes VS68. Older portable kits remain unchanged.

## VS69 — Number constants and explicit pixel conversion

Before editing, accept private binary64 Number constants, decimal fractions, unary signs on operands, int constants, grouping and checked finite +, -, * and / expressions. Reject malformed decimals, division by zero, unsafe narrowing, nonfinite intermediates and excessive expression complexity. Convert explicitly via Math.round (ties towards positive infinity), Math.floor or Math.ceil at int boundaries. Verify fractional movement calculations in a persisted project, mixed array initializers, keyboard playback, Player and Node, exact v1 compatibility, editor highlighting, EBNF, docs and RAG. Keep mutable Number fields and subpixel rendering separate. Require six checks and both reviewers.

VS69 Fractional preserved the source in a Studio project and passed eight assertions in Player and Node. Right and click apply 8 and -4 pixel offsets from 7.5 and -3.75. Restart restores the initial state. Existing Inventory and template checks passed. The first unit test used compile_script on a keyboard controller. Corrected both tests to use compile_controller so shortcut rejection cannot mask numeric errors. Both passed.

VS69 six workspace checks passed in 35.5 seconds with 310 quick tests, 130 retrieval records and 348 assertions across 23 workflows. The portable VS66 Player also passed the eight Fractional assertions with current compiler output. Browser validation is independent.

VS69 both reviewers REJECTED the missing unary plus. Added a single optional plus or minus on Number atoms and updated the EBNF. A regression compares literal, qualified constant, integer constant and grouped unary plus with the original compiled program.

VS69 both independent re-reviews APPROVED. All six checks passed in 29.9 seconds after the unary plus fix. Number arithmetic is available for constants. The stage still uses integer coordinates.

## VS70 — Live Array<int> indices

Before implementation, support a mutable int field as array index in integer updates, including reads, writes, compound updates and two dynamic operands. Resolve per statement. If either index is invalid skip just that update, preserve all slots and continue the event. Reject dynamic access to empty arrays, non-int indices and unsupported predicates. Validate serialized operands in both branches, keep static programs compatible and require older Players to reject unfamiliar bytecode. Check slot 31, isolation, bad indices, restart, persistence, native and Node parity, docs, RAG and both reviewers.

VS70 compiler and format tests passed, including alternate branch validation. Carousel passed all 16 shared assertions in Player and Node. The additional slot 31 fixture had escaped newlines instead of line separators. Corrected its replay writer.

VS70 corrected last-slot fixture passed both assertions in native and Node playback. It exercises private slot 31, distinct array lengths, self-add, a negative delta, aliasing and an extreme cursor. VS66 Player rejected the new instruction as expected. Inventory, Fractional and template regressions passed.

VS70 six workspace checks passed in 29.3 seconds with 311 quick Rust tests, 131 retrieval records and 348 assertions from 23 workflows. No new browser evidence.

VS70 functional and integrity reviews APPROVED. Both hosts passed live indexing and boundary checks.

## VS71 — Mutable Number fields

Before editing, add separate private binary64 storage, constant initialization, updates by constant expression or another Number field, explicit round/floor/ceil assignment into scalar int fields and restart. Keep finite state, skip invalid live operations without changing the destination, reject malformed programs, incompatible types and conflicting declarations, and preserve old program encodings. Verify exact values through fractional accumulation, typed updates, negative rounding and integer bounds, native and JavaScript, Studio project persistence, older Player rejection, documentation, RAG, six checks and both reviewers.

VS71 focused compiler and format suites passed. Odometer's persisted controller passed 13 assertions in Player and Node, including negative half rounding and restart. Six additional checks covered exact binary64 literals, arithmetic, runtime zero division, upper bound rejection and continued execution. The VS66 Player rejected the new opcode as expected.

VS71 six checks passed in 33.0 seconds with 312 Rust tests, 132 RAG records and 348 assertions in 23 retrieved workflows. Browser rendering is still unverified.

VS71 functional and integrity reviews APPROVED. All six checks passed. Array and Number features are available from the workspace tools.

## VS72 — Runtime movement arguments

Before editing, let either moveBy axis use a live int field, a static or variable Array<int> element, or an explicitly rounded Number field. Preserve constant movement bytecode. Keep displacement integer and bounded. Resolve both axes before moving. Skip the whole movement for a bad index or an out-of-range live distance, then continue the event. Validate field kinds and indices in both branches. Verify independent axis behavior, restart and scene immutability, Studio persistence, native and web replay, docs and RAG, six checks and both reviews.

VS72 the first focused run found an older negative test requiring a plain int movement field to fail. Replaced it with a positive opcode check for the newly supported syntax. Retained rejection of arithmetic on mutable fields and invalid axes.

VS72 a negative format test found that the tagged axis enum accepted positional arrays. Enforced the object-only decoder on each axis before dispatch.

VS72 focused suites passed 50 tests after the fixes. Steps passed 12 assertions in Player and Node and two additional axis tests covered scalar offsets, both rounding directions and invalid vertical movement. Template tests checked the unchanged visual source. Earlier examples passed.

VS72 all six checks passed in 30.1 seconds with 312 Rust tests, 133 RAG records and 348 assertions across 23 workflows. The full 27-project Node harness also passed. The VS66 Player rejected shift as expected. No real browser verification inferred.

VS72 functional and integrity reviews APPROVED. Constant displacements keep the original encoding. Live movement arguments require the current workspace Player.

## VS73 — Fractional arrays

Before implementation, extend the VS68 fixed collection syntax to private Array<Number> fields. Use constant indices, type-checked binary64 initializers, length and updates in handlers, explicit rounding in assignments and movement. Keep a separate 32-value Number budget and allow both array types together. Reject accidental cross-type copies, nested access, malformed indices and unsupported dynamic Number indexing. Check scene persistence, per-event state, reset, both playback paths, EBNF, documentation and RAG. Require both independent reviews. The following increment adds variable indexing to Number arrays.

VS73 all 42 compiler tests passed including simultaneous full 32-element budgets, invalid copies and bounds. Studio retained the exact VectorStep source. Player and Node passed the 11 fractional velocity assertions with repeated right input, a click and restart. All earlier template scenarios passed.

VS73 all six checks passed in 27.7 seconds with 313 quick Rust tests, 134 RAG records and 348 assertions from 23 retrieved workflows. No browser run.

VS73 both reviewers APPROVED. Constant-index Array<Number> reuses VS71 private slots and the existing movement path.

## VS74 — Live fractional array indices

Before editing, support nonempty Array<Number> with a scalar int index for reads, writes, arithmetic, explicit conversion to int and rounded movement. Preserve static encodings. Reject mixed field types and malformed masks or indices in both branches. Skip the whole instruction on invalid runtime indices, including either movement axis. Test aliasing and separate indices, slot 31, negative and large bounds, reset, project persistence, Player and Node. Update EBNF and RAG and require both independent reviews.

VS74 focused compiler and format tests passed. Stride passed 20 Player and Node checks on a persisted Studio project. A separate 32-element fixture passed four checks including self-add at slot 31, index 2147483647, ignored invalid reads and writes, and an invalid vertical distance cancelling the horizontal movement. All previous templates passed.

VS74 all six checks passed in 38.9 seconds, 314 quick Rust tests, 135 retrieval records, 348 assertions across 23 retrieved examples. All-target workspace checks passed on macOS ARM and Intel and Linux x64 targets. No native run on those systems or real browser result.

VS74 both independent reviews APPROVED. Seven new example controllers and 89 corresponding replay assertions passed in both the native Player and the JavaScript host. The VS67 browser test is independent. The portable VS66 build is retained as a compatibility baseline.

## VS75 — Array methods

Before editing, provide in-place reverse() and fill(value) statements for Array<int> and Array<Number> with explicit type checks. Include empty, singleton and full-capacity arrays. Preserve unrelated fields and contiguous logical ordering even with interleaved declarations. Evaluate fill operands once before writing. Reject invalid arguments, undeclared targets and invalid serialized masks. Verify restart, persistence, VM and Node equivalence, documentation, RAG, six checks and both reviewers. Continue with bounded resizing after acceptance.

VS75 the first format rejection test found that a unit variant ignored an extra mask on the empty operation. Use a strict empty struct variant so malformed keys fail in both branches. All 44 compiler tests passed.

VS75 corrected format and compiler suites passed 52 tests. PaletteSteps retained exact controller bytes and passed 17 assertions in Player and Node, including reset, sentinel fields and self-sourced fills. Empty, singleton and 32-element fixtures passed two checks each on both hosts. Added negative live source coverage.

VS75 four additional assertions verified invalid-source fills in Player and Node. The VS66 Player rejected the new instruction. All six workspace checks passed in 32.2 seconds with 315 Rust tests, 136 RAG records and 348 assertions across 23 workflows.

VS75 functional and integrity reviews APPROVED. Both methods preserve array length. The VS67 real browser check is independent.

## VS76 — Bounded mutable lengths

Before editing, add opt-in Array.withCapacity(n) initializers for both numeric element types. Start empty. Provide statement push(value), pop() and clear(), read-only live length and fixed capacity, and support variable indexing, reverse and fill on active elements only. Use one private integer length slot per bounded collection. Reject zero or excessive capacity, mixed types, malformed storage metadata and attempts to resize fixed arrays. Full pushes, empty pops and accesses outside the live length must not corrupt other fields. Preserve legacy encodings, reset lengths and state, verify both hosts, persisted projects, examples, documentation, retrieval and both reviews. In this increment require a scalar int cursor to index bounded arrays. Constant index support and returning removed values follow separately.

VS76 Trail exceeded the 16-instruction budget in its initial two-way handler. Move empty-read sentinels to the removal handlers. Use isolate_lowest_one to satisfy Clippy. Added explicit protection against unmasked backing slot reads. The compiler and format suites passed 53 cases. The Studio project preserved controller bytes, Player and exported Node passed 28 Trail assertions, two each at capacities 31 and 32, plus four temporary self-source and removed-cell checks. The older VS66 Player rejected the new encoding. All six checks passed with 316 Rust tests, 137 records and 348 assertions in 23 retrieved workflows. Cross-checks passed for both Mac architectures and x64 Linux. Native runs there and real browser verification remain pending.

VS76 functional and integrity reviews APPROVED.

## VS77 - Constant indices and typed pop results

Before editing, accept literal and named constant indices within bounded capacity wherever a cursor works. Retain active-length checks and reject invalid constants. Share one private int cursor per distinct constant index across handlers and element types. Report exhausted storage before emitting programs. Support reading the removed element via a matching scalar assignment from pop(), preserving the destination on empty arrays. Reject type confusion, fixed receivers, indexed destinations and forged destinations in either branch. Verify persisted Studio projects, native and exported replay parity, restart, examples, grammar, architecture, retrieval and both reviews.

VS77 compiled and persisted UndoSteps with 27 assertions in both Player and exported Node. All six workspace checks passed with 317 Rust tests, 138 records and 348 assertions across 23 retrieved workflows. VS66 rejected the newer program. Cross-compilation checks passed for Apple Silicon, Intel Mac and x64 Linux. Native platform execution outside Windows and VS67 remain unverified.

VS77 functional and integrity reviews APPROVED.

## VS78 - Live Number formulas

Before editing, combine Number fields, numeric constants and Number elements with unary signs, parentheses and arithmetic precedence in assignments, compound updates, pushes, fills and rounded conversions including movement. Keep existing constant folding and direct encodings. Reject wrong types, constant division by zero, invalid slots and malformed expression stacks. Read before writing and skip the whole instruction on missing operands or nonfinite intermediate results. Check persisted Studio projects and native and Node replay parity, restart, grammar, architecture, retrieval and both reviews.

VS78 passed both reviews. All six checks passed with 318 Rust tests, 139 retrieval records and 348 assertions in 23 workflows. The Acceleration project passed 27 assertions in Player and exported JavaScript under Node. A temporary scalar-only Odometer variant using compound expressions passed all 13 checks in both hosts. The VS66 Player rejected the new encoding. Mac and Linux compile checks passed. No new real browser or native Mac or Linux evidence.

VS78 functional and integrity reviews APPROVED.

## VS79 - Structured collections design review

Evaluate the proposed struct, record arrays and rectangular arrays of rank three or higher. Separate supported syntax from proposed syntax. Compare memory and addressing costs, type safety, native and web parity, earlier files and reset semantics. Define testable acceptance cases including out-of-range and allocation overflow. Keep this a design proposal, with no new grammar accepted by the compiler at this point. Review it independently before the next language increment.

VS79 functional and integrity reviews APPROVED for the design only. Checked example offsets 220 and 1535 and storage sizes 10496, 12288 and 960 bytes. Architecture and retrieval verification passed with 15 packages, 28 dependencies and 139 records. No new syntax or runtime support. The proposed storage limits remain open for measurement. VS78 is the latest implemented language version.

## VS80 - Number math functions

Before editing, extend the existing Number expression parser and evaluator with Math.abs, Math.min and Math.max for constants and live Number operands. Enforce arity, type and depth limits. Preserve signed zero semantics and invalid-operand atomicity in native and web execution. Cover nested bounds on movement, scalar and array inputs, malformed bytecode, restart and persisted projects. Update documentation and retrieval. Require both reviews.

VS80 initial integrity review APPROVED. Functional review REJECTED because 16 operands with 16 abs calls each need 287 postfix steps despite meeting the operand and nesting limits. Keep the existing 255-step bytecode bound, share it with the compiler and test exact boundaries. Document the additional constraint.

VS80 corrected compiler and decoder accept 255 compiled steps and reject 256. Both functional and integrity re-reviews APPROVED. All six checks passed with 319 Rust tests, 140 records, 348 assertions in 23 workflows and 22 SpeedLimit assertions per host in the separate template suite. VS66 rejected the new program. Mac and Linux cross-checks passed before the diagnostic update. No real browser claim.

## VS81 - Fixed-step events and periodic timers

Before editing, support Event.ENTER_FRAME every 20 ms and TimerEvent.TIMER at positive 20 ms multiples through 60000 ms. One registration per object, up to eight timed listeners per scene. Type-check handlers, exclude timed button, collection and keyboard targets, and keep timed owners transparent to click delegation. Advance tracks before dispatch in scene order. Run no callbacks at the deadline, while globally paused or after completion. Restart resets phase. Process at most 250 time boundaries per advance, advancing tracks over the remaining gap without callbacks. Verify partitioning below the cap, boundary ordering, reset, input isolation, invalid storage, saved Studio projects, Player and web export replay parity. Update grammar, architecture, retrieval and both reviews.

VS81 first integrity review APPROVED. Functional review REJECTED. A 1 ms native input update after 19 ms could freeze a frame before the callback while web advanced first. Replay commands had separated input and elapsed time. Apply the same pre-input ordering as deadlines to timed scenes and add combined-batch Player and Studio regressions.

VS81 corrected both desktop input hosts and added 19 + 1 ms boundary regressions. Functional and integrity re-reviews APPROVED. Six checks passed with 323 Rust tests, 141 records and 348 assertions in 23 workflows. SunClock passed 30 checks in Studio preview, Player and exported Node. The Studio harness also verified Trail, UndoSteps, Acceleration and SpeedLimit. Additional native and Node checks covered timeouts and wins (7) and temporary simultaneous collision and track pause (5). The Node web suite passed. VS66 rejected every_ms. Both Mac targets and x64 Linux passed compile checks. Real browser acceptance remains independent.

## VS82 - Number comparisons

Before editing, compare scalar Number fields and fixed, statically addressed Number elements with each other or finite constant expressions in conditions and early returns. Support equality, strict spelling, inequality and ordered comparisons with exact binary64 semantics. Preserve signed zero equality. Reject implicit live int conversion, invalid encodings, nonfinite operands and protected bounded cells. Verify fractional threshold behavior on frame callbacks, both branches, restart, Studio preview, persisted projects, native and web replay, reference grammar, retrieval and independent reviews.

VS82 the initial decoder fixture omitted the required empty otherwise list on a guard. Corrected the fixture. All 246 active compiler, format and Studio checks passed, including 20 Shuttle preview assertions.

VS82 functional and integrity reviews APPROVED. All six checks passed with 324 Rust tests, 142 records and 348 assertions in 23 workflows. Shuttle passed 20 assertions in Studio preview, Player and Node. A separate persisted precision fixture verified all four comparisons involving 0.1 + 0.2 and 0.3 in both hosts. Both Mac targets and x64 Linux passed compile checks. VS67 remains independent.

## VS83 - String state

Before editing, add private String fields and constants, quoted UTF-8 literals, field copies, append, length in Unicode scalar values and exact equality or inequality. Allow 32 mutable String fields per scene, 256 literals per program and 1024 UTF-8 bytes per value. Reject malformed literals, cross-type references, protected writes and invalid compiled operands. An excessive append must preserve the destination. Support restart and Studio field inspection. Verify saved projects, native and exported replay, examples, grammar, architecture, RAG and both reviews.

VS83 functional and integrity reviews APPROVED. All six checks passed with 326 Rust tests, 143 records and 348 assertions in 23 workflows. LaunchState passed 19 assertions in Studio preview, Player and exported Node, with additional String watch and restart tests. A four-check fixture verified the 1024-byte boundary in both hosts. The existing Signal recipe and replay were preserved. VS66 rejected String metadata. Node web checks and Mac and Linux compile checks passed. Real browser and native non-Windows verification remain independent.

## VS84 - Numeric block-local variables

Before editing, implement typed int and Number locals declared in action blocks. Require an initializer, reset storage before each declaration, ensure invalid live reads cannot expose an earlier value and enforce lexical scope in handlers, branches and helpers. Reject this-qualified locals, shadowing, self-reference and invalid types. Retain field layouts across listeners and enforce slot and handler budgets. Demonstrate repeated calls, helper isolation, arrays, restart, Studio preview, Player and exported JavaScript replay. Document scope and costs, verify retrieval and request both reviews.

VS84 functional and integrity reviews APPROVED. All six checks passed with 327 Rust tests, 144 records and 348 assertions in 23 workflows. LocalSteps passed 20 checks in Studio preview, Player and exported Node. A shared-handler and bounded-array fixture passed five extra native and Node checks. Both Mac targets and x64 Linux passed compilation only.

## VS85 - Typed numeric parameters and returns

Before editing, allow numeric parameters on private helpers and support return-only int and Number functions used as the right side of a matching scalar assignment or local initializer. Bind arguments by value and preserve caller locals. Lower calls to bounded instructions with no recursion. Reject missing, extra or mistyped arguments, invalid return types, nested calls, shadowing, stale arguments and over-budget expansion. Verify live and constant arguments, arrays, restart, Studio preview and persisted Player and exported Node behavior. Update reference grammar, architecture and RAG and require both independent reviews.

VS85 functional and integrity reviews APPROVED. All six checks passed with 328 Rust tests, 145 records and 348 assertions in 23 workflows. ScaledSteps passed 19 assertions in Studio preview, Player and Node. Both Mac targets and x64 Linux passed compilation only.

## VS86 - Bounded for loops

Before editing, implement for (var i:int = 0; i < limit; i++) with a read-only block-local cursor. Snapshot a literal, int constant, array length or scalar int limit once at entry. Accept 0 through 32, reject larger or negative constants and skip invalid live limits. Allow a nonempty action body, block locals and ordinary helper calls from handlers. Reject nested loops, index assignment, malformed bytecode spans and invalid targets in either branch. Count the header and body toward the 16-instruction encoded budget. Test empty, full and shortened arrays, snapshot behavior, slot bounds, reset, Studio preview, saved projects and both hosts. Verify grammar, retrieval, architecture and two reviews.

VS86 first template run caught a web regression in Inventory. String opcodes inherited String.prototype.repeat, so the loop dispatcher misclassified them as headers. Require an object opcode before inspecting repeat. Rerun all templates and the wider web suite.

VS86 functional and integrity reviews APPROVED. All six checks passed with 329 Rust tests, 146 records and 348 assertions in 23 workflows. PathSum passed 19 assertions in Studio preview, Player and Node. The alternate-branch fixture added seven snapshot and limit checks per runtime. The web regression suite passed with Node. VS66 rejected the new opcode. Cross-compilation checks passed for both Mac targets and x64 Linux.

## VS87 - Fractional display object coordinates

Before editing, let scripts read an object's current local x or y into a scalar Number and set or update either axis with finite Number expressions. Include current track displacement and exclude ancestors. Keep the authored drawing intact, preserve fractions between operations, retain the +/-10000 script offset range, and round only for the existing integer display and hit-testing pipeline. Keep moveBy compatible and avoid unintended changes to the other axis. Test missing operands, malformed operations and slots, parent movement, currentTarget, timed updates, reset, clicks and motion. Verify Studio preview, saved projects, Player and exported JavaScript, reference grammar, architecture, retrieval and two reviews. Other A features remain open alongside B.

VS87 functional and integrity reviews APPROVED. Six checks passed with 330 Rust tests, 147 records and 348 assertions in 23 workflows. LocalPosition passed 19 checks in Studio preview, Player and Node, including saved-project exports. The Node regression suite passed. VS66 refused an isolated position opcode. Cross-checks passed for both Mac targets and x64 Linux. Reviewers identified a redundant unreachable coordinate branch in array pop for removal in VS88. Real browser verification remains pending.

## VS88 - Display alpha

Before editing, support scalar Number reads and assignments for alpha, including currentTarget. Clamp finite updates to 0..1, skip invalid operands and reset to opaque. Multiply parent and child values before quantization, preserve visibility and picking, and keep existing assets opaque. Verify overlapping colors, draw order, cached mesh reuse, Windows fallback, GPU if available, SVG and web canvas output. Test malformed instructions, preview, project exports, Player, Node, docs and retrieval. Remove the VS87 unreachable array branch. Require both independent reviews.

VS88 validation initially stopped on the Clippy fixed-size chunk rule in the fallback compositor. Switched to four-byte array slices and repeated validation.

VS88 functional and integrity reviews APPROVED. Six checks passed in 38.8 seconds with 332 Rust tests, 148 records and 348 assertions in 23 workflows. Fade passed 14 checks in Studio preview, Player and Node. The RTX 3080 Vulkan adapter passed stage_pixels and eight Player color assertions. Node passed the eight simulated samples and web regressions. Software blending was unit tested without forcing GPU failure in a live window. VS66 refused the new program. Both Mac targets and Linux x64 passed compile checks only. Removed the redundant VS87 VM branch. Browser verification remains pending.

## VS89 - Affine transforms for display objects

Before editing, define and verify shared 2D affine composition for rotation and independent scales around the local origin. Preserve translation-only behavior. Include nested translations under rotation, nonuniform scale, reflections, zero scale, inverse point mapping and transformed bounds. Guard deep hierarchies against nonfinite or unsafe world coordinates. Check exact quarter turns, intermediate angle tolerance and offstage bounds. Document conventions and limits before integrating with rendering, picking and scripts. Require both independent reviews.

VS89 functional and integrity reviews APPROVED for geometry. All six checks passed, 337 Rust tests, 149 records, 348 assertions from 23 retrieved workflows and cross-checks for Linux x64 and Intel and Apple Silicon Mac. No new script syntax in this increment.

## VS90 - Native transformed rendering and input

Before editing, connect runtime-local rotation and independent scales to native rendering, stage positions, inverse picking and axis-aligned overlap. Respect VS89 limits, reset, child order, exact translation behavior, negative and zero scales. Preserve geometry reuse, SVG output and software fallback. Verify GPU pixels where available, offstage and collapsed branches, rotation with nested children, invalid updates and existing scene regressions. Document runtime scope and require both independent reviews before exposing script operations and browser parity in VS91.

VS90 functional and integrity reviews APPROVED. All six checks passed with 338 Rust tests, 150 records, 348 assertions from 23 retrieved workflows and cross-checks for Linux x64 and both Mac targets. Explicit Vulkan stage_pixels passed on RTX 3080. Software rendering covered by unit tests. Very large ellipses can show the local mesh edges. Script and web bindings follow.

## VS91 - Script and web transforms

Before editing, expose rotation, scaleX and scaleY through typed local reads, finite numeric writes and compound updates. Respect VS89 and VS90, including limits, reflections, zero scale, restart and parent transforms. Reject invalid opcodes and operands. Verify parent and child origins, overlap, clicks, out-of-range updates, missing indices, saved projects, Studio preview, Player and exported JS under Node, with native and simulated pixel checks. Update grammar, architecture, English example and RAG. Require two independent reviews. VS67 remains separate.

VS91 first Pivot fixture exceeded the existing handler budget. Moved invalid-input probes into the reflection handler. The first background sample and click landed on a rope behind the collapsed basket. Separated the empty area from that rope and kept an explicit click-through assertion on the rope.

VS91 functional and integrity reviews APPROVED. All six checks passed with 339 Rust tests, 151 records, 348 assertions in 23 workflows and the three cross-check targets. Pivot passed 22 assertions in Studio preview, Player and Node from saved-project exports, including click-through to the rope. Six pixel checks passed on RTX 3080 Vulkan and in simulated Canvas. The Node regression suite passed. VS66 rejected the program. Browser execution and near-edge raster parity remain unverified.

## VS92 - Typed class instances and inherited numeric fields

Before editing, allow earlier script-local class definitions with public int and Number fields, explicit initializers and single inheritance from an earlier class. Instantiate private controller fields with matching new expressions, resolve inherited and own members statically, preserve independent state across handlers and reset each instance on restart. Reject invalid types, missing members, duplicates, cycles, unbounded storage, reassignment, shadowing and mixed numeric types. Keep generated names isolated, handler locations correct and compiled programs compatible. Verify Studio, saved projects, Player, web logic, English docs, RAG and two independent reviews. No dynamic allocation or methods in this increment.

VS92 functional and integrity reviews APPROVED. All six checks passed in 37.8 seconds, 340 Rust tests, 152 records, 348 assertions from 23 retrieved workflows. TwinDrift passed 23 checks in Studio preview, Player and Node including saved-project exports. Both Mac and Linux x64 cross-checks passed. Browser execution remains pending.

## VS93 - Instance methods on typed data classes

Before editing, support public zero-argument void methods with ordered updates on numeric fields of this, including inherited methods and separate instance state. Keep methods bounded, check unused declarations, preserve source locations and existing bytecode. Reject shadowing, calls with arguments, recursion, access to controller state, mixed types and excessive expansion. Test two independently moving instances, inherited behavior, reset and project export in Studio, Player and Node. Update docs, RAG and architecture and require both reviews.

VS93 first negative test hit the existing full-handler check after exactly 16 updates. Retained it with the matching diagnostic and added a 15-to-17 expansion test that exercises the method-specific check.

VS93 functional and integrity reviews APPROVED. All six checks passed with 341 Rust tests, 153 records and 348 assertions from 23 retrieved workflows. FlightCrew passed 20 checks per host in Studio preview, Player and Node, including saved project exports. Methods compiled to the same programs as direct field updates. Both Mac and Linux x64 compile checks passed. No browser evidence. The class subset has static receivers and no method arguments, custom constructors, polymorphic dispatch or dynamic allocation. Structured collections remain a separate proposal.

## VS94 - Closed vector paths and editable cubic geometry

Before editing, provide a bounded geometry model for one closed filled contour with straight and cubic segments. Preserve anchor and handle data when moving vertices and resizing. Support exact straight edges, editable control points, closing edges and deterministic curve sampling for downstream hit testing. Validate coordinate bounds, malformed or degenerate geometry, resource limits, edit rejection without mutation, and round-trip control data. Document the geometry convention and scope. Require both independent reviews before connecting scene storage, rendering, input and Studio authoring. Existing primitive shapes and projects must remain compatible.

VS94 functional and integrity reviews APPROVED. All six checks passed with 346 Rust tests, 154 records, 348 assertions from 23 retrieved workflows and three cross-check targets. Validation and rendering use the sampled contour. Tiny features between samples remain a limitation.

## VS95 - Path scenes and playback

Before editing, bind the VS94 closed path to the scene format and preserve legacy shapes. Require strict decoding, bounded scene geometry, lossless control rows, contour rendering, inverse picking, transforms and color in native and exported runtimes, SVG and cache invalidation. Include a scripted example, Studio preview, saved-project round trip, Player, GPU and simulated Node checks. Reconcile the clean-build source inventory with the new modules. Update architecture, guide and retrieval, and require both independent reviews before Studio drawing tools.

VS95 conversion to shared path data exposed copy assumptions in primitive tests. Updated them to borrow or clone. The clean build inventory now includes affine.rs, path.rs and software.rs. Initial clean-build startup failed when Cargo interpreted braces in the temporary directory as a variable. Retried using temporary storage under the workspace target directory.

VS95 functional and integrity reviews APPROVED. All six checks passed with 349 Rust tests, 155 records and 348 assertions from 23 retrieved workflows. Harbor passed nine assertions in Studio, Player and Node plus nine Vulkan RTX 3080 and simulated Canvas samples. Saved projects retained control rows. templates.py, web.py and Mac and Linux cross-checks passed. Cold build under target took 34.6 seconds and matched five bundled exports. Browser rendering remains unverified.

## VS96 - Studio pen for closed paths

Before editing, allow a user to draw a filled path with stage clicks, drag to shape a curve, see draft guides, remove the last point, cancel without committing or finish as a single undoable layer. Keep incomplete geometry out of source, playback and exports. Preserve existing projects and recovery data, validate the layer before committing, reject invalid contours and respect limits. Cover keyboard and menu reachability, preview, save and reload, undo and redo, guide isolation, draft cancellation and errors. Update English docs, RAG, clean inventory and obtain both reviews.

VS96 functional and integrity reviews REJECTED the same recovery failure scenario. The generic save prompt obscured pen validation while saving was blocked. Added a mode-specific recovery warning with finish, cancel, subsequent save and active validation details. Added a combined dirty scene, rejected contour and recovery warning regression.

VS96 functional and integrity reviews APPROVED on repeat. Recovery warning now preserves pen errors and explains Enter, Esc and subsequent saving. Four focused tests and all six checks passed in the revised workspace with 353 Rust tests, 156 records and 348 assertions from 23 retrieved workflows. All three compile targets passed. Studio input was exercised through event tests. No manual window test.

## VS97 - Studio vertex and Bezier handle editing

Before editing, offer a mode to select an existing path and adjust anchors and both handles with pointer or keyboard. Preview the edited contour and guides in place, retain the local box, support nested layers, preserve unrelated controls and links, reject invalid changes, commit as one undoable transaction or cancel without changing source. Keep exports and recovery isolated, preserve edit errors during recovery failures and verify save, reload, undo, redo, preview and earlier pen behavior. Update English authoring docs, architecture, RAG and inventory. Require both reviews.

VS97 functional and integrity reviews APPROVED. All six checks passed with 355 Rust tests, 157 records and 348 assertions from 23 retrieved workflows. Nested handles, cancellation, rejected edits, recovery guidance, history and reopened Harbor playback passed headless Studio tests. Both Mac and Linux x64 compile checks passed. Manual desktop interaction and browser execution remain unverified.

## VS98 - Authored opacity

Before editing, allow each scene layer to set initial opacity as integer percent 0 through 100. Preserve old files by omitting the opaque default. Support Studio keyboard, menu and recipe edits, history, save and reopen. Initialize and restart local script alpha from the authored value. Verify inherited opacity, zero-opacity picking, invalid input, preview, scripted exports, Player, GPU and simulated Canvas. Update grammar guidance, example, RAG and architecture. Require two independent reviews.

VS98 functional and integrity reviews APPROVED. Studio events, recipe checks, history, project export, omission of default opacity and restart passed. Glass passed nine behavioral checks and nine RTX 3080 Vulkan pixel checks, with matching Node simulated Canvas checks. All six checks passed with 358 quick tests, 158 records and 348 assertions from 23 workflows. Cold build matched five bundled exports. Linux x64 and both macOS targets passed compile checks only. Manual desktop interaction and real browser playback remain unverified. The last recorded public baseline is 5441a62. GitHub DNS resolution failed and this workspace is not a Git checkout. No publication.

## VS99 - Linear gradient rendering

Before editing, support an optional validated second RGB color and horizontal or vertical direction in local layer space. Keep solid fills unchanged. Verify gradient orientation under transforms, cache reuse, opacity, paths, software rasterization, SVG, Studio preview, Player GPU and simulated Canvas. Reject malformed data. Update examples, English guidance, architecture, RAG and inventory. Require both reviews before adding interactive gradient controls.

The maintainer authorized publishing the approved VS98 update. The desktop Git client pushed main from 5441a62 to 145a783 without force. The clone is clean and origin/main matches HEAD. All 330 source inventory files matched the VS98 snapshot allowing Git newline normalization. In-progress VS99 changes, recovery data and build outputs stayed local.

VS99 cross-check exposed a Linux-only Figure fixture missing the new field. Set the test layer to a solid fill and repeat all target checks.

Both VS99 reviewers REJECTED positional gradient arrays and object-form axes accepted by the default Serde representation. Require a named object with string fields and test both scene and compiled inputs.

VS99 repeat functional and integrity reviews APPROVED. The corrected format rejected positional gradients, object axes and duplicate keys in source and compiled scenes. All six checks passed with 361 Rust tests, 159 retrieval records and 348 assertions across 23 workflows. Prism passed six inputs and nine Vulkan samples on RTX 3080 with corresponding simulated Canvas and project export tests. Linux x64 and macOS Intel and Apple Silicon compile checks passed. No real browser or native non-Windows playback claim.

Repository maintenance is independent of VS100. Root Git metadata creation was denied by workspace permissions. An isolated Windows migration preserved all 667 fixture files, verified the Git history and clean index, and refused a repeated setup or publication from a dirty tree. Push confirmation was simulated only. The original publication clone remains under target. Preserve it until root migration is verified.

## VS100 - Studio gradient controls

Before editing, support adding and editing a second stop in Design, changing the axis and restoring solid color. Use the Windows picker, inline hex input, keyboard, menus and recipes. Verify cancellation, history, invalid input, preview isolation, serialization and project export. Preserve scripted links, opacity and existing fills. Update English guidance, architecture and retrieval. Require two independent reviews.

VS100 functional APPROVED. Integrity REJECTED the missing input-batch guard after a failed Shift+I. A digit could create a shape when no layer was selected. Stop the inline input batch on failure and check unchanged drawing, undo and redo stacks.

VS100 functional and integrity re-reviews APPROVED. All six checks passed with 365 quick tests, 160 records and 348 assertions across 23 workflows. Picker and inline input tests, recipe export, scripted playback, three edited Prism Vulkan pixels and Node Canvas simulation passed. Linux x64 and both Apple targets compile. Manual picker, browser rendering and non-Windows execution remain unverified.

## VS101 - SVG shape import

Before editing, import a bounded SVG subset in Studio Design on Windows and through --import-svg. Preserve document order, local IDs, solid RGB, opacity and integer coordinates for rectangles, circles, ellipses and polygons. Reject unsupported graphics, unsafe features, malformed input and collisions atomically. Keep existing scene and controller data, support undo and redo as a single operation and verify editable JSON, Player and web outputs. Add English documentation, sample, retrieval, build inventory and negative tests. Require two reviews.

VS101 offline workspace lock resolution attempted to select a yanked transitive version. Preserved the original dependency graph and merged the isolated Cargo-generated xml-rs record from the local cache. Verify with locked Cargo checks.

VS101 functional and integrity reviews APPROVED. All six checks passed with 368 Rust tests, 161 retrieval records and 348 assertions across 23 workflows. Capsule imported eight editable layers. Player and simulated Canvas passed seven behavior and nine color assertions with native samples on RTX 3080 Vulkan. The clean build finished in 43.3 seconds with five matching exports. Both Apple targets and Linux x64 compile. Native non-Windows execution, the Windows file picker and real browser rendering remain unverified.

## VS102 - Closed SVG paths

Before editing, extend the bounded SVG profile to a single closed contour using absolute move, line and cubic commands. Preserve incoming and outgoing handles including a curved closing segment. Reject ambiguous, unsupported, malformed or excessive input without inserting any layers. Verify vertex editing, undo, persistence, script links, native and simulated web playback. Update the SVG profile, example, guide and retrieval. Require both reviews.

VS102 functional and integrity reviews APPROVED. All six checks passed with 370 Rust tests, 162 records and 348 assertions across 23 workflows. Drop passed eight behavior checks and nine Vulkan samples on the RTX 3080, plus Node simulated Canvas. Editing the closing handle, undo, redo, reload and scripted playback passed headless Studio checks. Both Apple targets and Linux x64 compile. Manual window and browser rendering remain unverified.

## VS103 - Nonpainting display groups

Before editing, add a group shape as a transform and event parent with no painted pixels or direct hit area. Preserve layer indices and paint order in Studio, apply inherited transforms, alpha and visibility to descendants, and allow scripted motion and routed clicks from children. Verify empty groups, overlap and empty-space picking, nesting, restart, serialization, Studio preview, Player, SVG and simulated Canvas. Keep older scenes unchanged. Update example, English guide, architecture and retrieval. Require both reviews before adding Studio group and ungroup commands.

VS103 validation initially encountered a Windows lock on the CLI executable during template replay. Repeated validation after the replay process exited. The Lamps controller also moved its overlap condition to the supported leading branch position.

VS103 functional and integrity reviews APPROVED. All six checks passed with 372 Rust tests, 163 records and 348 assertions across 23 workflows. Lamps passed 18 behavior checks and ten RTX 3080 Vulkan pixel samples with matching simulated Canvas checks. Both Apple and Linux x64 compile checks passed. Manual windows and browser rendering remain unverified.

## VS104 - Studio grouping and ungrouping

Before editing, support choosing multiple sibling layers, grouping in one undoable transaction and dissolving a static neutral group without changing child positions or paint order. Support nested groups, cancellation, selection feedback, history, recipe replay, persistence and scripted export. Protect controller references and group behavior from destructive ungrouping. Reject invalid input, limits and cross-parent membership atomically. Maintain English documentation, RAG and inventory. Require two independent reviews.

VS104 integrity APPROVED. Functional REJECTED a lost pointer release on failed grouping during a drag. Preserve queued Up events while ignoring unrelated edits. Cover both drag buttons and both grouping shortcuts, undo and immediate re-entry.

VS104 repeat functional and integrity reviews APPROVED. All six checks passed with 376 Rust tests, 164 records and 348 assertions across 23 workflows. Grouped Prism retained its script and all nine Vulkan and simulated Canvas samples. Restoring the group members reproduced the original drawing. Nested, failed, cancelled and history edits passed Studio event tests. Both Mac and Linux x64 compile checks passed. Manual desktop and real browser interaction remain unverified.

## VS105 - Authored layer transforms

Before editing, persist an optional initial local rotation and independent signed scale values. Omit the identity by default. Validate finite bounded values and composed transforms for authored scenes. Initialize script readback and restart from source in both hosts. Preserve group inheritance and picking, protect ungroup and reparent operations against geometry loss, and ensure Studio cannot silently corrupt layers during coordinate edits. Verify save and reopen, preview, SVG, Player and web export. Add English guidance, example and retrieval tests. Require two independent reviews before adding interactive transform handles.

VS105 first functional review REJECTED. A recipe could skip a blocked drag under a transformed parent and save a later opacity edit. Integrity review APPROVED. Check the picked parent before starting a recipe drag and explain the restriction in Design. Verify the mixed recipe fails at line one without creating output while selection and opacity still work. Earlier build visibility and a test that skipped semantic validation were corrected before review.

VS105 repeat functional and integrity reviews APPROVED. Six checks passed with 381 quick tests, 165 retrieval records and 348 assertions in 23 workflows. Vane passed 13 playback assertions and six Vulkan and simulated Canvas samples after script and project export. Studio preview, undo, reload, SVG, invalid hierarchy and no-partial-output regressions passed. Both Mac and Linux x64 compile checks passed. No manual desktop or real browser verification.

## VS106 - Studio transform handles

Before editing, give selected layers and groups an interactive Design mode for local rotation, independent scaling, mirroring and identity reset. Provide visible mouse handles, keyboard precision and a live preview including children. Keep the original scene intact until Enter commits one undoable edit. Esc discards changes. Reject invalid values, prevent tool conflicts and preserve queued pointer releases on failed entry. Verify nested layers, history, cancel, failed edits and Vane playback. Update English architecture, RAG and tests. Require both reviews.

VS106 first functional review REJECTED. The integrity review APPROVED and also noted a lost validation message. A queued release cleared invalid scale feedback and a recovery warning hid it. Preserve errors through release and modifiers and include them in the recovery warning. Exercise a zero-scale gesture through release in one batch and a subsequent correction.

VS106 repeat functional and integrity reviews APPROVED. Seven transform tests and all six checks passed with 384 quick tests, 166 records and 348 assertions in 23 workflows. Studio event tests covered control positions, nested layers, live preview, single undo and redo, cancel, invalid scale feedback and queued release. Vane retained 13 playback assertions and six Vulkan and simulated Canvas samples. Both Mac and Linux x64 compile checks passed. Manual desktop and real browser interaction remain unverified.

## VS107 - Vector lettering

Before editing, introduce a bounded single-line display shape with original vector lettering for uppercase English labels, digits and selected punctuation. Preserve editable text in scenes and compiled programs. Use shared geometry for scalable native and Canvas rendering, picking and SVG. Support transforms and inherited opacity. Reject unsupported characters, empty labels and excessive geometry. Verify a scripted example in Studio preview, Player, Vulkan pixels and exported JavaScript, including negative-space clicks. Update English guidance, architecture and retrieval. Require both reviews before adding Studio text editing.

VS107 functional and integrity reviews APPROVED. Six checks passed with 387 quick tests, 167 retrieval records and 348 assertions in 23 workflows. Marquee passed 11 input assertions and nine Vulkan and simulated Canvas samples including glyph gaps, scaling, inherited opacity and movement. Source validation, geometry limits, serialization, SVG and Studio preview passed. Both Mac and Linux x64 compile checks passed. Initial serialization derive, exhaustive matching and test type errors were resolved before review. Manual desktop and real browser interaction remain unverified.

## VS108 - Studio lettering editor

Before editing, add Windows Shape menu actions for creating and editing a text layer and equivalent portable recipes. Allow spaces and punctuation without silently changing casing or truncating content. Reject invalid text and non-text selections. Preserve identity, geometry, style, hierarchy and controller bindings on edits. Verify cancel, unchanged input, failure, undo, redo, save and reopen, native dialog round trips and edited Marquee playback in both hosts. Update architecture and retrieval guidance. Require both independent reviews.

VS108 functional and integrity reviews APPROVED. Six checks passed with 390 quick tests, 168 retrieval records and 348 assertions in 23 workflows. Automated Windows native dialog, recipe, controller, persistence, failure and history checks passed. Editing GO! to GO. preserved the layout, controller and 11 input assertions. Nine edited pixel samples passed in Vulkan and simulated Canvas. Both Mac and Linux x64 compile checks passed. Manual desktop and real browser interaction remain unverified.

## VS109 - Timeline opacity keyframes

Before editing, add optional linear opacity keyframes to individual motion clocks. Use strictly increasing integer positions from 1 to 999 thousandths of a cycle and percentages from 0 to 100. Bound key counts and reject malformed data. Start and finish at full strength. Multiply the animated factor by the local authored or scripted alpha before parent inheritance. Preserve base Script readback, picking and existing projects. Verify independent tracks, exact keys, interpolation, loop, pause, reverse, reset, hierarchy, saved projects, Studio preview, Player and export with Vulkan and simulated Canvas samples. Update English architecture, examples, scripts and retrieval. Require both reviews before timeline editing controls.

VS109 functional and integrity reviews APPROVED. Six checks passed with 393 tests, 169 records and 348 assertions in 23 workflows. Pulse passed 11 logic and 16 Vulkan and simulated Canvas assertions for independent tracks, pause, reverse, reset, click-through visibility rules and base readback. A parallel template run hit WinError 2 during validation. Standalone template and web reruns passed. Both Mac and Linux x64 compile checks passed. No manual desktop or real browser evidence.

## VS110 - Studio opacity curve editor

Before editing, let designers add, select, move, precisely adjust and delete local opacity keys with a visible graph. Preview the selected track in isolation at the nearest playable millisecond. Preserve motion data, script links and other layers. Allow first use on a static layer, one undo per commit, no changes on cancel or empty first use. Protect against modal conflicts, out-of-range keys, collisions, over-capacity and lost pointer releases. Add recipe editing and verify saved edits through Player and export. Update English documentation and RAG and require both reviewers.

VS110 first functional review REJECTED. Integrity review APPROVED. Windows Ctrl+A and Ctrl+Shift+A fell through to plain A and could change motion. Ignore both combinations and test plain A, Shift+A, control combinations and repeats. A menu test compile error was corrected before review.

VS110 repeat functional and integrity reviews APPROVED. Eight shortcut checks, three graph regressions and all six technical checks passed with 396 tests, 170 records and 348 assertions in 23 workflows. Edited Pulse retained 11 behavior assertions and passed 16 revised samples in Vulkan and simulated Canvas. Both Mac and Linux x64 compile checks passed. No manual desktop or real browser verification.

## VS111 - Rotation keyframes

Before editing, add bounded signed local rotation offsets to motion clocks. Interpolate explicit degrees linearly, including full turns, with zero offset at both loop boundaries. Keep Script base rotation reads and writes separate from the animation. Preserve opacity and position tracks and existing data. Verify negative and multi-turn values, fractional times, pause, reverse, reset, restart, child positions and transformed picking, malformed input, combined tracks, SVG, Studio preview, saved project, native Player and web export. Update English architecture, example, RAG and tests. Require two approvals before editing controls.

VS111 functional and integrity reviews APPROVED. Six checks passed with 400 quick tests, 171 records and 348 assertions in 23 workflows. Rotor passed 20 behavior assertions, 11 Vulkan and simulated Canvas samples, Studio preview and SVG checks. A fractional interpolation expectation was corrected to subtract the remaining 111 units from 899. Both Mac and Linux x64 compile checks passed. Manual desktop and real browser interaction remain unverified.

## VS112 - Studio rotation curve editor

Before editing, share the curve editor across rotation and opacity. Let designers place, select, drag, nudge and remove signed rotation keys with visible units, preview a layer and descendants in isolation and apply or cancel a single transaction. Include whole-degree and quarter-turn adjustments. Preserve script links, other curves and motion, guard against invalid times and angles, collisions, modal conflicts and unintended keyboard edits. Verify recipes, static initialization, history, persistence, native and web playback of edited Rotor and existing Pulse. Update English guidance, architecture and retrieval. Require two independent approvals.

VS112 first functional review REJECTED. Integrity review APPROVED. A recovery failure could replace the active curve readout with an empty message, obscuring single-degree nudges. Share the key readout between frame and recovery status and retain validation feedback. Exercise dirty Rotor with a one-degree change at an unchanged handle pixel followed by a collision.

VS112 repeat functional and integrity reviews APPROVED. Seven graph tests and all six checks passed with 404 quick tests, 172 records and 348 assertions in 23 workflows. The initial release test picked a child whose rotated parent prevents stage dragging. The corrected test uses a draggable root and checks its position. Edited Rotor retained 20 behavior assertions and 11 revised samples in Vulkan and simulated Canvas. Pulse still passed. Both Mac and Linux x64 compile checks passed. Manual desktop and real browser behavior remain unverified.

## VS113 - Path shape tweens

Before editing, support an optional target closed path on a motion track. Interpolate corresponding anchors and handles to the target at midcycle and back to source at loop end. Use a bounded set of discrete poses, validate each before playback and reject incompatible counts, invalid intermediate shapes and excessive geometry. Preserve source paths and scripts. Use the same pose in picking, rendering, SVG and web export. Verify curved paths, timing, restart, transforms, negative-space clicks, legacy projects, Studio preview, Player, Vulkan and simulated Canvas. Update English architecture, example and retrieval. Require both approvals before editing controls.

VS113 functional and integrity reviews APPROVED. Six checks passed with 408 quick tests, 173 records and 348 assertions in 23 workflows. Swell passed 12 behavior assertions and 11 Vulkan and simulated Canvas samples. Intermediate geometry rejection, budget, timing, SVG and Studio preview passed. Both Mac and Linux x64 compile checks passed. Manual desktop and real browser interaction remain unverified.

## VS114 - Studio shape target editing

Before editing, allow a selected path to acquire, modify or remove its target without changing the source or other tracks. Reuse the point editor with transformed coordinate mapping for both endpoints. Verify nested scale, reflection, rotation and extreme pointer input. Keep draft edits isolated until validated, reject invalid in-between geometry without losing the draft, guard failed entry and queued edits, support cancel, history, reload and attached scripts. Provide recipe control, English architecture and RAG guidance and replay edited Swell in Player and web export. Require both reviews.

VS114 first review. Integrity APPROVED. Functional REJECTED because a recovery failure hid pending target removal and the restore command. Share the removal hint between the draft and recovery warning. Exercise restore and cancel after a dirty edit. The initial mirrored drag test also expected the wrong direction after reflection and rotation. Corrected the expectation.

VS114 functional and integrity reviews APPROVED after correction. All six checks passed with 411 quick tests, 174 records and 348 assertions across 23 workflows. Five focused vertex tests passed. Edited Swell passed 12 behavior assertions and 11 Vulkan pixel checks. Both Mac targets and Linux x64 passed compile checks. Template and simulated web suites passed again after review. Manual interaction, native Mac execution and real browser interaction remain unverified.

## VS115 - Studio timeline track overview

Before editing, inspect current timeline controls. Show the selected layer's authored position, opacity, rotation and shape tracks with timing and clear empty states. Preserve scene data, selection, undo and preview state. Verify static layers, multiple tracks, long identifiers and dismissal. Require both reviews.

VS115 functional and integrity reviews APPROVED. Removed a redundant cast flagged by Clippy. Two focused tests, six checks with 413 quick tests, 175 records, 348 retrieved assertions and all three cross checks passed. Static layers, paused tracks, long names, weighted timing and guarded dismissal covered. Manual window interaction remains unverified. The earlier VS114 Mac source archive passed transfer integrity. Native testing initially stopped at an outdated offline dependency cache.

## VS116 - Track key navigation

Before editing, let authors step in both directions through all distinct local key times without relying on pixel precision. Include paused position tracks, shape, rotation and opacity. Round to the nearest available millisecond, merge coincident samples and wrap through cycle start. Preserve existing manual scrubbing and empty states. Check a dense short cycle, weighted asymmetric motion, a long cycle, and GPU pixels. Require both reviews.

Native milestone on 2026-12-26. The VS114 archive passed 374 Rust tests and 27 headless replays with 268 assertions on Apple Silicon after a locked dependency fetch. Verified the report against the archived source fingerprint and exact replay map. See [platforms](platforms.md). This result does not cover later changes.

VS116 functional and integrity reviews APPROVED. Four focused tests including GPU playhead and marker pixels passed. All six checks passed with 414 quick tests, 176 records and 348 assertions across 23 workflows. Both Mac targets and Linux x64 passed compile checks. Manual desktop interaction and native execution of VS116 remain unverified.

## VS117 - Symbol playback controls

Before editing, inspect existing component and group semantics. Provide explicit playback control for an instance hierarchy with multiple internal motion clocks. Keep ordinary single-track calls unchanged. Test two independent instances, nested children, paused and static layers, unknown targets, restart and controller linking. Require equivalent Studio preview, Player and simulated web results plus both reviews.

The maintainer authorized ongoing publication of approved updates to the public main branch. The VS116 snapshot excludes the in-progress VS117 implementation.

Published VS116 on 2026-12-26. The 373-file publication clone passed all six checks including 414 quick tests. Git Extensions pushed 145a783 to d714877 on main without force after terminal DNS resolution failed. Verified clean status and matching HEAD and origin/main. No recovery data or VS117 code was included.

VS117 functional and integrity reviews APPROVED. A shared Cargo output directory initially reused the publication clone binaries and selected zero new tests. Rebuilt affected packages and confirmed both new tests executed. Use separate build directories for future clone checks. Duplex now requests linear easing explicitly to match its expected positions. Six checks with 416 quick tests, 177 records and 348 assertions passed. Player and simulated web passed 21 behavior checks and 10 pixel checks each. Template and web suites plus all three cross checks passed. Native Linux and manual desktop and browser execution of Duplex remain unverified.

## VS118 - Scene frame scripts

Before editing, support a one-shot Event.AT_FRAME handler on a non-button at a positive scene frame number on the 20 ms clock. Preserve periodic timers, event order, pause, restart and older projects. Avoid losing one-shot scripts during long advances beyond the periodic catch-up limit. Reject invalid frame indices and conflicting schedules. Check Studio, native Player, export and simulated web. Require both reviews.

VS118 functional and integrity reviews APPROVED. Six checks passed with 417 quick tests, 178 records and 348 assertions across 23 workflows. Daybreak passed 22 checks in Studio, Player and simulated web, including long advances across two late cues. Template, Node web and all three cross checks passed. Real browser and manual desktop testing remain unverified. The Ubuntu 26.04 VM is registered. Local VirtualBox management returned access denied. No native Linux result claimed.

## VS119 - Named scene frame cues

Before editing, allow an optional unique label on a scene frame handler. Preserve labels through linked bytecode and web export. Let Studio preview navigate labeled frames in chronological order with a visible name and replay through the cue. Verify invalid, duplicate and missing labels, simultaneous cues, pause, restart, scene limits, undo isolation and compatibility with unnamed events. Require both reviews.

VS119 first review. Integrity APPROVED. Functional REJECTED because eight simultaneous maximum-length labels exceeded the status area. Give each its own stop in layer order. Add coverage of all eight names forward and backward. Also fixed the menu binding test and kept menu actions separate from design layer ordering. Refreshed stale build inputs after detecting a renderer from the prior publication clone.

VS119 functional and integrity reviews APPROVED after correction. Four focused tests, 419 quick tests, all six checks, 179 records and 348 assertions across 23 workflows passed. The maximum-length regression accounts for the Studio VTS prefix and checks that all eight handlers execute. Both Mac targets and Linux x64 passed compile checks. Templates and Node web passed. Manual desktop and real browser checks remain unverified. Plan headless testing on the Ubuntu guest without requiring graphics.

## VS120 - Named scene groups

Before editing, support a set of explicitly named top-level scene groups and a script operation to switch which one is active. Keep shared layers visible and preserve ordinary groups. Verify single active scene, invalid references, hidden input, independent clock behavior, restart, serialization and parity between Studio, Player and simulated web. Require both reviews.

Ubuntu 26.04 x86-64 passed the VS119 headless native run with Rust 1.99.1 on 2026-12-26. Verified the archive input fingerprint and all 27 replay counts (268 assertions) alongside 383 native tests. No graphics or interactive checks. Debian remains pending.

VS120 functional and integrity reviews APPROVED. Studio rejects reserved scene metadata in source drawings to protect design indices. Outpost passed 26 logical assertions and 10 pixel checks on Windows Vulkan and simulated web. All six checks passed with 420 quick tests, 180 records and 348 assertions across 23 workflows. Templates, Node and both macOS and Linux x64 compile checks passed. Real browser and manual desktop interaction remain unverified. Native headless results cover VS119 on Ubuntu and VS114 on Apple Silicon.

## VS121 - Scripted vector labels

Before editing, bind Label to vector text and allow a handler to assign a supported text literal. Verify geometry, hit testing, restart, independent labels and equivalent native and web playback. Reject invalid glyphs and incompatible targets. Require both reviews.

VS121 functional and integrity reviews APPROVED. Switchboard passed nine behavior checks in Studio, Player and Node and nine pixel samples on Vulkan and simulated web. All six checks passed with 421 quick tests, 181 records and 348 assertions across 23 retrieved workflows. Templates, Node and three desktop cross checks passed. Label accepts constant text within the vector alphabet. Manual desktop and real browser interaction remain unverified.

## VS122 - Reusable CheckBox controls

Before editing, provide a reusable CheckBox with a visible mark and typed checked state. Verify two independent controls, pointer and keyboard activation, disabled input, restart and invalid bindings. Check Studio, Player and web output and require both reviews.

VS122 functional and integrity reviews APPROVED. Overlays passed 20 checks in Studio, Player and Node and eight pixel checks on Vulkan and simulated web. Shared handlers, disabled input, independent state, reset and invalid bindings passed. All six checks passed with 422 quick tests, 182 records and 348 assertions across 23 retrieved workflows. Templates, Node and three desktop cross checks passed. Manual desktop and real browser interaction remain unverified.

## VS123 - RadioButton selection groups

Before editing, support typed RadioButton choices with one selected mark per group. Verify two independent groups, repeated selection, pointer, keyboard, disabled input, initial state, restart and malformed bindings. Check Studio, Player and exported web behavior and require both reviews.

VS123 functional and integrity reviews APPROVED. Presets passed 22 behavior checks in Studio, Player and Node and ten pixel checks on Vulkan and simulated web. All three desktop cross checks, templates and Node passed. Cargo exited 101 during the first retrieval build. The cause was not established. The isolated retrieval check and the full rerun passed without source changes. Six checks, 423 quick tests, 183 records and 348 assertions across 23 workflows passed. Manual desktop and real browser interaction remain unverified.

## VS124 - ComboBox selection

Before editing, support a typed ComboBox with a collapsible option list and a selected caption. Verify pointer and keyboard, hidden options, reopening, restart, independent controls and invalid bindings. Check Studio, Player and web parity and require both reviews.

VS124 functional review REJECTED the accepted layer order when an opaque header covered its caption. Integrity review APPROVED. The linker now requires the caption after the header and a Studio regression swaps those two layers. Repeat validation and both reviews.

VS124 functional and integrity reviews APPROVED after the caption order correction. Studio, Player and simulated web passed 21 behavior checks, with 11 pixel checks on Vulkan and simulated web. All six checks, 424 quick tests, 184 records, 348 assertions across 23 workflows, templates, Node and three cross checks passed. Controllers supply constant captions. Manual desktop and real browser interaction remain unverified.

## VS125 - Horizontal Slider controls

Before editing, provide typed horizontal Slider controls with bounded values, movable thumbs and script access. Check independent controls, track input, bounds, disabled input, restart and malformed bindings in Studio, Player and web. Require both reviews.

VS124 passed on Ubuntu 26.04 x86-64 with Rust 1.99.1 on 2026-12-26. The maintainer launched the transfer and headless validation from Windows. Verified the archive checksum, returned input fingerprint, 388 native tests and 268 assertions in 27 replays. Linux graphics and manual interaction remain unverified.

VS125 Mixer logic passed but the first Vulkan check after a drag sampled the previous frame. Added drag to the replay pixel cache invalidation list. The regression samples the old and new thumb positions.

Linux Player previously subscribed only to button presses. Enabled motion and release events in both desktop hosts and extended the Linux pointer regression. Native Linux window interaction remains unverified.

VS125 functional and integrity reviews REJECTED a drag that resumed on web after a disabled move. Integrity review also identified a ReadSlider destination that could overwrite a loop cursor. Cancel captured drags on disabled or hidden movement in both hosts. Reject writes via cursor slots in both branches. Add native and simulated pointer regressions and positive and negative bytecode cases.

VS125 functional and integrity reviews APPROVED after both fixes. Mixer passed 19 behavior checks in Studio, Player and simulated web plus ten pixel checks on Vulkan and simulated web. Both hosts cancel a disabled drag. Loop tests reject slider cursor writes in primary and alternate branches. All six checks passed with 425 quick tests, 185 records and 348 assertions across 23 workflows. Templates, Node and three desktop cross checks passed. Manual desktop, Linux graphical interaction and real browser behavior remain unverified.

## VS126 - TextInput editing

Before editing, support focused single-line input with the vector alphabet, visible updates, bounded editing, deletion, commit and typed String access. Check independent fields, shortcut isolation, disabled input and reset. Verify Studio, Player and web parity and require both reviews.

VS126 the initial focus pixel was sampled on the blank first row of the plus glyph. Moved the probe to its vertical stroke. The Player replay restart command now resets independently of the focused R key. Added focused restart checks.

VS126 functional review REJECTED two input discrepancies. A consumed R or Space could skip an untimed Player interval. The web host could keep focus when a timed handler disabled and immediately restored a field. Count only actual transport actions and check focus after individual state changes. Added Player, Studio and Node regressions.

VS126 integrity review REJECTED control-modified keys reaching focused fields and the focus issue above. Filter extra modifiers in Windows and Linux keyboard handling, with Windows Ctrl+S and Ctrl+Enter regressions.

VS126 functional and integrity reviews APPROVED after focus, timing and modifier fixes. Manifest passed 15 behavior checks and ten pixel samples on Windows Vulkan and simulated web. Focused regressions and all six checks passed with 427 quick tests, 186 records and 348 assertions across 23 workflows. Templates, Node and three desktop cross checks passed. TextInput supports 12 alphanumeric characters including spaces and normalizes letters to uppercase. Manual desktop and real browser behavior remain unverified.

## VS127 - Image import and playback

Before editing, enable importing a small bitmap into an editable drawing and controlling the Image as a unit. Preserve colors, orientation, position and input through Studio, Player and exported web. Test malformed data, size and output limits and verify playback without external files. Require both reviews.

VS127 functional review REJECTED the shared extension check. A shadowed variable compared each extension with itself. Compare against the requested format and reject valid BMP and SVG content renamed to .txt without writing output. Clippy also requested typed chunks in the orientation test.

VS127 integrity review independently REJECTED the same extension regression. Exercise both extensions with a pending redo and assert the drawing, undo and redo state remain intact.

VS127 functional and integrity reviews APPROVED after the extension fix. Lagoon passed ten behavior checks and eleven color samples in Windows Vulkan and simulated web playback. The four focused tests, all six technical checks, 431 quick tests, 187 records, 348 assertions across 23 workflows, templates, Node and three desktop cross checks passed. Windows picker interaction and real-browser behavior remain unverified. Only opaque 24-bit BMP icons up to 64 pixels per side and within the scene object budget are supported.

## VS128 - Audio cues

Before editing, add a typed Audio control for short, embedded sound effects. Play, retrigger and stop through script in Studio preview, Player and V06 web playback. Clear playback on restart and preview exit. Bound and validate audio data, keep headless tests silent and verify cue routing and exported content independently of audio hardware. Preserve old projects. Distinguish device evidence from simulated playback and require both reviews.

VS128 functional and integrity reviews APPROVED. Airlock passed seven behavior checks and six color samples on Windows Vulkan and simulated web. The exported native file and Web Audio mock matched all 3200 original samples. The mock checked retrigger, stop and restart. Studio and Player covered silent command routing and preview exit. All six checks passed with 435 quick tests, 188 records and 348 assertions across 23 workflows. Templates, Node and three desktop cross checks passed. Device output and real browser playback remain unverified. Desktop sound output is Windows-only and clips share one channel.

## VS129 - Video playback

Before editing, import an ordered sequence of small BMP frames into an editable drawing as a silent, self-contained Video. Provide typed play, pause and reset controls. Verify first frame, timing boundaries, looping, hit routing, pause, restart and playback without external files in Studio, Player and V06 export. Reject malformed or mismatched frames and excessive output without replacing files. Document limits, including the lack of compressed video decoding. Require both reviews.

VS129 functional review REJECTED video-only input ordering. At 199 ms a pause arriving with 1 ms of elapsed time froze the previous frame on desktop. Include video clocks in advance_before_input and test both play and pause boundaries through Studio and Player updates.

VS129 integrity review APPROVED the initial revision. The updated revision adds the matching 199 + 1 ms keyboard case to the Node host. Repeat both reviews after checks.

VS129 functional and integrity reviews APPROVED after the same-update input fix. Scanline passed 19 behavior checks and ten pixel samples in Windows Vulkan and simulated web playback. Studio, Player and Node covered the 199 + 1 ms boundary. Import checks covered mismatched or malformed frames, overflow, exclusive destination creation and independent playback. All six checks passed with 438 quick tests, 189 records and 348 assertions across 23 workflows. Templates, Node and three desktop cross checks passed. Video is a silent BMP sequence. No compressed video decoding, manual desktop or real-browser verification is claimed.

## VS130 - Five-workflow acceptance

Before editing, verify the current source inventory with a clean build and standalone playback. Give users a short English entry point for each of the five approved areas, with working examples, script controls, export steps, practical limits and links. Check the examples against the current Studio, Player and simulated web evidence. Separate proposals, real device results and host simulations. Require both independent reviewers to assess the five workflows. VS67 remains independent.

VS130 cold build initially failed before compilation. Cargo interpreted a brace-delimited temporary directory name as a build-dir variable. Use a unique temporary subdirectory in target when the system temporary path contains braces. Keep the existing separate build outputs and preserve other target contents.

VS130 functional and integrity reviews APPROVED. The fresh offline Windows build took 32 seconds. All five bundled exports matched. The relocated standalone Player passed Catch and Signal. The expanded workflow suite built 29 Studio projects covering six scripting, two display, six drawing, six timeline and nine component examples. Player and the Node simulation each passed 461 behavior assertions. Source drawings and controllers were unchanged. Separate Windows GPU replays passed 209 assertions across 22 pixel scripts. All six workspace checks passed, including 438 quick tests, 190 retrieval records and 348 assertions across 23 retrieved examples. The source inventory included 431 files. Local guide links resolved. See [the five workflows](workflows.md).

This concludes the five approved areas at preview scope. No public update or portable kit replacement. VS67 remains open. There is no new manual desktop, real-browser, speaker or native macOS/Linux evidence for this revision. Structured collections remain a proposal. For Vane, click the blade and use Shift+P to select the hub before opening the transform handles.

## VS131 - Ubuntu verification from Windows

Before editing, provide one explicit command to stage only the source inventory, transfer over an existing verified SSH alias, validate the archive, run the headless native suite and return a fingerprint-checked report to Windows. Preserve existing files, limit execution time, and expose progress in Status.cmd. Let the maintainer opt into a read-only Codex CLI summary on the VM. Tests must decide the result even when the assistant fails. Exercise digest mismatch, failed SSH, mismatched reports, stale inputs, and optional analysis offline. No scheduled service, credential handling, GPU requirement or security changes. Require both independent reviews. Record real Ubuntu verification only after receiving the new report.

VS131 functional review REJECTED a collision between the new dashboard key and target/ubuntu.json. Use ubuntu-ssh for the dashboard. Validate the actual remote report argument with native.validate_path and an isolated target in the regression fixture.

VS131 integrity review independently REJECTED the same dashboard collision. Both the Ubuntu runner and native report contract tests passed with separate output paths.

VS131 functional and integrity reviews APPROVED after dashboard separation. Seven offline Ubuntu tests, five native contract tests, all six workspace checks, 438 quick tests, 190 retrieval records and 348 replay assertions passed. No live Ubuntu or Codex execution claimed.

## VS132 - Parallel Mac and Ubuntu checks

Before editing, extend the explicit runner to send the same snapshot to Ubuntu and an optional Apple Silicon Mac. Keep separate reports, progress and error handling, with optional analysis only on Ubuntu. Test host mismatches, capture of a successful peer when one fails and unchanged Ubuntu-only behavior. Run native Windows checks and require both reviews. Actual remote checks depend on the maintainer's PowerShell SSH access.

VS132 first fixture expected the fetch flag last. The target triple is now last. Assert the complete fetch and host pair to cover both values.

VS132 functional and integrity reviews APPROVED. Eight offline automation tests and all six workspace checks passed. Native Windows x64 passed 438 tests and 268 replay assertions. The two remote systems remain unverified for this revision. SSH connection attempts from the managed session failed before authentication. Use the trusted PowerShell session to start the on-demand checks. Only the Ubuntu host runs optional Codex analysis.

VS132 live evidence on 2026-12-26 supersedes the pending remote status above. The maintainer launched both remote checks from PowerShell. The 433-file pre-update ZIP matched SHA-256 8d2f2b934b4140fd633d50a582214f4e01a24ebe41ff935723ac746c3c85ac92. Windows x64 (438), Ubuntu 26.04 x86-64 (402) and macOS 27.3.1 arm64 (401) shared native input fingerprint 5d65070e13bd309f5f1a077d71368ab8a44da97d1e453336f0da6f11cad9e6df. All three replay maps exactly matched the 27 expected scenarios and 268 assertions. The Ubuntu CLI summary agreed. No graphics or visible interaction evidence was collected in these runs.

## VS133 - Metal offscreen stage

Before editing, enable wgpu Metal on macOS for the shared stage, Player replay and Studio capture. Require explicit Metal adapter evidence in opt-in native checks, reject missing suites or incorrect backends and keep default host checks headless. Reuse the lockfile and preserve Windows and Linux behavior. Test dependency resolution, cross-target compilation, Windows pixel regressions, report validation and the remote launch contract. Separate native Mac evidence from static checks. Require both independent reviews before window work.

VS133 functional and integrity reviews APPROVED for the offscreen source. The maintainer populated the Windows Cargo cache. The lock adds Apple dependencies without upgrading prior versions. Initial capture tests omitted the first output on Mac. They now inject a destination. All 34 Python tests and six workspace checks passed. Locked all-target checks passed on Apple Silicon, Intel Mac and Linux x86-64. Windows native passed 438 tests and 268 replay assertions with discrete Vulkan evidence in all three graphics suites. Input fingerprint 769fcde93a48caf1cee608db30aa8204cab095ff95e5480b466fb9a2d730352d. Native Metal requires the maintainer's SSH session. No window or native Mac claim.

## VS134 - AppKit desktop host

Before editing, add a fixed-size main-thread AppKit window for Player and Studio, presenting cached Metal stage pixels with separate editor guides and status. Share input semantics, support keyboard and pointer actions, suspend timing on minimize and guard unsaved close. Use numbered Studio captures and the portable source browser. Test translations without a display, cross-check both Mac targets and Linux, run Windows regression checks and seek two independent reviews. Keep native visual checks separate.

VS134 first reviews REJECTED. AppKit retains Shift in charactersIgnoringModifiers, which could hide digit commands. Resolve characters with empty modifiers first and test the shared shifted digits. The fresh bitmap also needed initialization before any Rust byte references. Write four-byte pixels directly into checked AppKit storage. Repeat both reviews.

VS134 functional and integrity repeat reviews APPROVED. All six local checks passed. Windows native recorded 439 passing tests and 268 replay assertions, plus three discrete Vulkan suites before the Mac corrections. After the corrections, locked Clippy with warnings denied passed both Mac targets and Linux x86-64. The focused shortcut regression passed on Windows. Cargo offline resolution initially selected a yanked transitive version. Merging only the six new packages from an isolated Cargo lock preserved all prior versions. Native AppKit execution remains pending.

## VS135 - Hidden AppKit checks

Before editing, run both applications in isolated main-thread window checks from the opt-in Mac graphics suite. Require a hidden AppKit window, Metal stage image, status and close delegate evidence. Reject missing or duplicate host markers, preserve headless checks and distinguish visible interaction. Verify cross builds, offline fixtures and the Windows native report before independent reviews.

VS135 functional and integrity reviews APPROVED for source. The hidden host uses accessory activation, retains a hidden window and requires the close delegate. The Python suite passed 34 tests and all six workspace checks passed. After the final activation change, locked all-target Clippy passed with warnings denied for both Mac targets and GNU/Linux x64. Windows native passed 439 tests, 268 replay assertions and three discrete Vulkan suites on input fingerprint ddc3eab156bc09f87e780670b6b6c58472bc0da9c5a4990de60b1a24fab1a74e. The SSH session available to the maintainer is needed for the Mac check in docs/platforms.md. Hold source inputs stable for comparison. Actual Metal, hidden AppKit execution and visible interaction remain unverified.

VS135 native evidence on 2026-12-26 supersedes the pending status above. The Apple Silicon macOS 27.3.1 report with Rust 1.100.1 matched the Windows source fingerprint and all 27 expected replay counts (268 assertions). It passed 402 tests, reported integrated Metal hardware for render, Player and Studio and passed both hidden AppKit checks. Windows passed 439 tests with discrete Vulkan. Visible interaction and the packaged Mac kit remain unverified.

## VS136 - Portable kit graphics verification

Before editing, enable the optional graphical kit check on native Apple Silicon and Intel hosts. Require exactly one hardware Metal diagnostic for each of the 20 bundled pixel replays and two BMP captures. Preserve default headless runs, reject wrong architectures and incomplete or unsolicited evidence, and exercise a temporary kit via an explicit Mac-only SSH option. Verify offline fixtures, a real Windows kit and workspace checks. Require two independent reviews. Keep visible interaction and native Mac kit evidence separate.

The first VS136 offline run detected an indentation error in the embedded SSH script. Headless jobs skipped execution and returned no report. Keep all modes within the temporary checkout and run the isolated fixture for Ubuntu, Mac Metal and Mac Metal with the kit.

VS136 local evidence before review. Windows x64 with discrete Vulkan on the RTX 3080 passed the graphical kit in 104.4 seconds. The 411-file kit passed 20 bundled replays with 194 pixel probes among 229 assertions, two BMP captures and six deliberate pixel mismatch cases. The 36 offline Python tests include translated Python rejection. No native macOS kit result is claimed.

VS136 functional and integrity reviews APPROVED. Six workspace checks passed, including 23 retrieved workflows and 348 assertions. The Windows kit was built before the final Mac-specific RAG text refresh. The report contract now distinguishes the metal_kit name lists from the graphics device records. The optional --mac-kit path uses the maintainer's trusted SSH session. Visible Mac input and native Mac kit execution remain separate checks.

## VS137 - Portable kit handoff

On resumption no local job was active. The panel rejected the approved VS136 directory because it recognized only legacy preview names. Restore the explicit Windows shortcut for VS numbers with a 32-character lowercase hexadecimal suffix, retain legacy names and reject malformed or ambiguous entries. Document a repeatable visible Controls test for Mac, including disabled input and restart. Keep automated results separate from human observations. Verify the dashboard, offline tests and workspace before both reviews.

VS137 functional and integrity reviews APPROVED. Both reviews inspected the current Windows paths. All six checks passed, including 439 Rust tests and 348 retrieved assertions. All 36 Python tests passed. The visible Mac checklist awaits a desktop run.

## VS138 - Controls input replay

Verify the manual sequence in the generated starter, saved program and bundled launcher. Assert repeated input suppression, mixed mouse and keyboard resume, global pause isolation and reset. Reject an intentionally wrong counter. Replay restart bypasses the physical R key. Keep native report counts separate. Check the portable workflow, workspace and two independent reviews before staging an offline source transfer.

VS138 functional and integrity reviews APPROVED. The fresh 412-file Windows kit passed without graphics, including all three mixed input runs and both negative cases. All 36 Python tests and six workspace checks passed. Native input fingerprint a3fab55a7f4e00410f9fb22698c4110321cfb74cac3c21585b310c5b18e4bc42. The managed session received permission denied on Ubuntu SSH port 22 before authentication. Retry python -B tests/ubuntu.py --run from the trusted PowerShell session. Use docs/author-kit-macos.md on the Mac desktop. Keep this snapshot stable for comparison.

VS138 transfer evidence. The verified 437-file target/Vetorim-VS138.zip predates this log update. SHA-256 0ce921272573f660ea78be1a068c442df5e0911f0c73d28b4f552fc871cf46f3. The clean offline extraction passed. The first Windows graphics run failed for an undetermined reason. The isolated graphics run and full repeat passed with discrete Vulkan in all three suites, 439 tests and 268 assertions in target/windows-vs138.json. The maintainer reached the relocated Ubuntu VM using its existing host key. It verified the same ZIP but lacked the wgpu-core-deps-apple index entry offline. Retry with --run --fetch. Documentation changes affect the archive hash but leave native inputs unchanged.

VS138 Ubuntu verification complete. Both --fetch runs on Ubuntu 26.04 x86-64 passed 403 tests. Reports target/ubuntu-0872b10c65df49a4980a2e24a098b44a.json and target/ubuntu-9c89e4e6d7594cdcac7f2c33b866531b.json match the Windows input fingerprint and all 27 expected replay counts (268 assertions). The SSH snapshot 99ba840b72949ff19504beca1dc48c24b12a7fa3b6d9e0541ef0640922deca9a differed from the transfer ZIP only in this log. No Ubuntu graphics or visible interaction was tested. The temporary SSH address override did not change the saved alias.

VS138 Mac kit evidence from the maintainer's terminal transcript. The native aarch64-apple-darwin build verified 408 files, 20 Metal launchers on Apple M1, two BMP captures and six intentional graphics failures. Controls passed its automated input checks. Rust warned of future incompatibility in block v0.1.6. The transcript does not verify a source fingerprint or physical input. Use the visible native input checklist in docs/author-kit-macos.md.

VS138 manual acceptance on 2026-12-26. The maintainer reported that the visible Controls Player sequence requested in chat worked as expected on the Mac mini M1. The requested sequence covered mouse clicks, arrow keys, Space, R and window closure. This is a single manual confirmation without a screenshot or per-step telemetry. It does not establish visible Studio or Intel Mac behavior. Keep automated report fields unchanged. Reconcile the platform documentation with this evidence and check that the distinction survives review.

First documentation review: functional REJECTED, integrity APPROVED. The original wording suggested the entire guide had been followed. The revised record excludes input during global pause and Left immediately before R from manual acceptance. Both remain logical replay cases only. No VS67 report was present in target.

Corrected manual evidence record: functional APPROVED and integrity APPROVED. All six workspace checks passed. Native input fingerprint unchanged. No further Mac action is required for the requested sequence.

## VS139 - Compare browser reports against one export set

Before editing, preserve the VS67 collection path and single-report command. Allow repeated explicit report arguments to reuse one fresh six-case baseline. Require every report to match independently and withhold success output until all pass. Exercise different browser versions, a stale second export, invalid counts and missing input. Leave reports unchanged. Never infer browser execution or distinct browsers from comparison alone. Review the tooling separately from actual VS67 acceptance.

VS139 functional and integrity reviews APPROVED. Seven offline report tests and all six workspace checks passed. An end-to-end CLI check accepted two temporary fixtures using different major versions and rejected a changed player.js digest in the second edited Tidepost record without printing a batch verdict. These were synthetic reports outside target. No VS67 browser acceptance is inferred. On receipt of real reports, compare the named files with repeated --verify-report options, check executable versions, inspect all six cases and require both VS67 reviews.

## VS140 - Automated Windows browser checks

The managed shell built the workspace. Chrome failed at Crashpad startup and Edge timed out before the first verdict. No browser report was generated. Build a dedicated Windows entry point for both browsers and a public main branch CI job. Require a locked build, independent attempts, fresh reports only, shared export verification and explicit failures. Preserve the single browser launcher and standard browser security. No background service, privileged execution or private runner billing. Test failure isolation, stale data exclusion and successful comparison. Both reviews must distinguish orchestration from VS67 evidence.

VS140 first reviews both REJECTED. Cargo environment overrides could redirect the build while checks copied old binaries. The pair now sets an explicit target, directory and dev profile, passes that output directory into each fresh run and tests both overrides. The original single-browser path is unchanged.

VS140 functional and integrity re-reviews APPROVED. All six workspace checks and nine web report tests passed. The 440-file source inventory includes the launcher, runner and workflow. A Windows run with both Cargo overrides still built and attempted both browsers. Chrome 159.0.8154.113 failed at Crashpad startup. Edge 159.0.4402.78 timed out at 15 seconds. No report was accepted. Git could not resolve github.com and the GitHub API was unreachable from the shell. No publication or Actions run occurred. The public main workflow still requires remote verification and a successful hosted run. No browser or machine security settings changed.

## VS67 - Hosted Windows acceptance after VS140 publication

Published the 440-file VS140 inventory on main as 14544b9d3940290e90fe819cf9f1c5023f3bc69d with parent d714877. The local publication tree and GitHub tree matched at 9a24b37203664700bd4655a6e9f76cb4a5a60169. All six workspace checks and nine browser report tests passed before publication.

[Actions run 1](https://github.com/AndreMurtaX/vetorim/actions/runs/52038298240/job/160900856248) succeeded on windows-2025. Chrome 159.0.8154.59 and Edge 159.0.4402.55 each passed Components 4, Orbit 4, Starlock 40, edited Starlock 1, Tidepost 42 and edited Tidepost 1. Both reports matched a third fresh export set. The independent functional and integrity reviews both returned APPROVED for this revision. This evidence covers headless Windows runs only.

The initial comparison in the original workspace rejected Components. All six cases differed only in index.html and style.css. The Windows checkout converted both embedded assets from LF to CRLF. Their bytes matched exactly after accounting for that conversion. An isolated Windows checkout of the same Git tree rebuilt with the locked target and dev profile passed the unchanged comparator for both original reports. No report hashes were relaxed. The reports are retained locally under target/VS67-52038298240. Cross-checkout byte reproducibility remains open.

## VS141 - Reproducible web assets across checkouts

VS140 reproduced different index.html and style.css bytes from two Windows checkouts of the same tree. Require identical web and paired exports from LF and CRLF templates, including player.js. Preserve authored strings, native bytes, final newline presence and strict report hashes. Exercise mixed endings, empty input, changed content and the historical VS67 reports. Require both independent reviews before publication and fresh hosted evidence afterward.

VS141 functional and integrity reviews APPROVED. All six workspace checks and ten report tests passed. Separate Windows builds with LF and CRLF templates generated identical Starlock HTML, CSS, JavaScript and project.vplay bytes. Standalone and paired web outputs matched. Both historical VS67 reports were rejected against new exports as expected. Raw SHA-256 comparisons remain strict, including the test harness. The hosted run for this commit will provide the browser evidence.

[Actions run 2](https://github.com/AndreMurtaX/vetorim/actions/runs/52040664425/job/160908376824) verified 8d2578f on windows-2025. Chrome 159.0.8154.59 and Edge 159.0.4402.55 each passed six cases and 92 assertions. Both reports under target/VS67-52040664425 matched the job log, the pre-publication baseline and fresh original-workspace exports. All 48 digest comparisons passed without checkout conversion or relaxed checks. Hosted functional and integrity reviews APPROVED. No additional browser or operating system coverage is implied.

## VS142 - Reproducible browser test scripts

Before editing, a fresh Windows VS67 check.js contained 104 CRLF sequences. Write the generated VS67 and dashboard scripts and test pages as UTF-8 with LF independently of host text translation. Preserve escaped replay values and exported files. Keep strict hashes and reject old Windows reports that differ only in check.js. Verify both paths, a changed script, the local suite, two reviews and Chrome and Edge on hosted Windows.

VS142 functional and integrity reviews APPROVED. All six workspace checks and 12 report tests passed. All 27 dashboard scripts and 27 test pages were free of carriage returns. An initial comparison used a target-specific CLI built before VS141 and rejected player.js. Rebuilding the explicit Windows target in the dev profile resolved that discrepancy. Against both run 2 reports, all 36 exported asset hashes matched and all 12 check.js hashes differed as expected. The unchanged comparator rejected both historical reports. No non-Windows execution is claimed.

[Actions run 3](https://github.com/AndreMurtaX/vetorim/actions/runs/52041552981/job/160911201681) verified 3078e7e on windows-2025. Headless Chrome 159.0.8154.59 and Edge 159.0.4402.55 each passed six cases with 92 assertions. All 48 hashes in target/VS67-52041552981 matched the pre-publication baseline and fresh local exports. LF and CRLF source copies produced identical test pages and scripts on Windows. Hosted functional and integrity verdicts APPROVED. The job warned that actions/checkout@v4 targets Node 20 and ran under Node 24.

## VS143 - Native Node 24 checkout action

Run 3 identified checkout v4 as the only source of the Node 20 deprecation warning. Require an upstream release declaring node24, a full commit pin and an otherwise identical workflow. Reject runtime overrides, permission changes, skipped browser checks and persistent credentials. Verify the local suite and both independent reviews before publication. Require a successful hosted push run, the expected checkout revision, no Node 20 warning, both reports and all 48 digests matching VS142.

VS143 functional and integrity reviews APPROVED. The v7.0.1 release resolves to 3d3c42e5aac5ba805825da76410c181273ba90b1. Its action.yml declares node24. Byte comparison against 3078e7e confirmed that only the checkout reference changed in the workflow. All six local checks passed, including 12 report tests and 348 assertions from 23 retrieved workflows. The hosted run is required to verify the runner warning and browser results.

[Actions run 4](https://github.com/AndreMurtaX/vetorim/actions/runs/52042370186/job/160913856967) verified 10237e3. All seven steps passed, including checkout and cleanup. The complete log contained no Node 20 warning or other warning annotations. Headless Chrome 159.0.8154.59 and Edge 159.0.4402.55 each passed six cases and 92 assertions on windows-2025. Both records in target/VS67-52042370186 matched the hosted JSON and all 48 VS142 digests. Hosted functional and integrity reviews APPROVED.

## VS144 - Compare Windows browser reports on native Ubuntu

Before editing, require a successful Windows pair and transfer only its two explicit reports within the same workflow run and commit. Build native Linux x86-64 tools on Ubuntu, regenerate all six cases and compare 48 exact digests. Reject stale, missing, duplicate, mislabeled and changed evidence. Keep Windows collection, strict comparison and read-only permissions. Test the transfer offline and require both reviews before publication. Inspect both hosted jobs and distinguish Linux export comparison from browser execution.

VS144 functional and integrity reviews APPROVED. All six workspace checks and 13 report tests passed. The two VS143 records survived the local transfer test and matched the reference exports. Negative tests included wrong commit and run IDs, swapped browsers, duplicate keys and changed hashes for each file type. Hosted Windows collection and native Ubuntu comparison remain to be verified.

[Actions run 5](https://github.com/AndreMurtaX/vetorim/actions/runs/52043325324) verified 3fbac73. The [Windows job](https://github.com/AndreMurtaX/vetorim/actions/runs/52043325324/job/160916954669) passed six headless cases and 92 assertions each in Chrome 159.0.8154.59 and Edge 159.0.4402.55. The [Ubuntu job](https://github.com/AndreMurtaX/vetorim/actions/runs/52043325324/job/160917995527) built native x86_64-unknown-linux-gnu tools on Ubuntu 24.04 and matched 48 digests. Both records under target/VS67-52043325324 matched the Windows log, Ubuntu transfer and fresh local exports. No Linux browser or visible window was tested. Hosted functional and integrity reviews APPROVED.

## VS145 - Native Chromium playback on Linux

Preserve the VS144 independent baseline and both Windows reports. Require a separate native Ubuntu Chromium run with the six VS67 cases, 92 assertions and 24 exact digests. Check the x86-64 binary, Chromium product and version before and after, Linux user agent and fresh report. Reject missing or changed browsers, malformed identity, incomplete results and altered exports. Keep the sandbox enabled, avoid browser substitution and require both reviews before publication and on hosted evidence.

VS145 functional and integrity reviews APPROVED. All six local checks passed, including 15 report tests. Offline fixtures rejected missing and incompatible executables, other products, version changes, wrong browser agents, incomplete suites and mismatched digests. Real Chromium execution requires the hosted job.

[Run 6](https://github.com/AndreMurtaX/vetorim/actions/runs/52044488268) on e3f2cc8 passed Windows and the Ubuntu comparison. The preinstalled Chromium 158.0.8127.0 snapshot failed before the first case with "No usable sandbox". The revised job uses the stable Ubuntu Chromium snap through its standard launcher. Retain browser security and the original checks, verify the packaged ELF and accept the optional snap version label. Require both reviews again.

Both snap reviews APPROVED. [Run 7](https://github.com/AndreMurtaX/vetorim/actions/runs/52045287794) passed all six cases in Chromium 159.0.8154.112 but rejected the agent after playback. The check assumed a specific X11 token layout and did not log the observed string. Query navigator.platform directly in a separate profile, record both fields and require Linux x86_64 plus an identical Linux agent across all cases. Preserve executable identity, product version, counts and digest checks.

Both corrected source reviews APPROVED. The local suite passed all six checks including 16 report tests. [Run 8](https://github.com/AndreMurtaX/vetorim/actions/runs/52045989275) verified fc1f578. The Windows job passed Chrome 159.0.8154.59 and Edge 159.0.4402.55. Ubuntu 24.04 passed confined Chromium 159.0.8154.112 with navigator.platform Linux x86_64 and an additional Ubuntu token in the agent. Each browser passed six cases and 92 assertions. The three records in target/VS67-52045989275 matched the hosted logs and all 72 digest comparisons against fresh local exports. Hosted functional and integrity reviews APPROVED. Coverage is headless only.

## VS146 - Hosted Apple Silicon verification

Run a standard macOS ARM64 job after Windows and alongside Ubuntu. Require a native Rust host, no Rosetta, the native headless suite and 27 replays, both Windows reports from this commit and run, 48 matching digests and six fresh headless Chrome cases with 92 assertions and 24 matching digests. Force Chrome's arm64 slice and verify product, version and macOS agent. Keep Canvas pixel checks. Separate hosted verification from native Metal and AppKit checks. Preserve Windows and Ubuntu requirements and default Player pixel replays. Reject mismatched hosts, stale evidence and incomplete playback. Require independent functional and integrity reviews before publication and on hosted results.

VS146 functional and integrity reviews APPROVED. All six workspace checks and 19 report tests passed. The hosted Mac template mode tested locally on Windows matched all 72 digest entries from VS145. The Mac host and browser still require direct hosted validation.

[Run 9](https://github.com/AndreMurtaX/vetorim/actions/runs/52047165460) passed all three jobs for 18cb85b. Native macOS 15.8.3 on aarch64-apple-darwin passed 403 Rust tests and 268 assertions across 27 replays. Chrome 159.0.8154.59 ran with arch -arm64 on macOS. Windows passed Chrome 159.0.8154.59 and Edge 159.0.4402.55. Ubuntu passed Chromium 159.0.8154.112. Each browser passed six cases and 92 assertions. The four reports in target/VS67-52047165460 matched all 96 digests against the VS142 reference and fresh local exports. Native evidence is in target/mac-native-52047165460.json. Hosted functional and integrity reviews APPROVED. This headless run excludes Metal, AppKit and visible interaction.

## VS147 - Safari on Apple Silicon

Require the system Safari WebDriver on the same native Mac as Chrome. Run all six fresh cases with Canvas checks, 92 assertions and 24 matching digests. Reject other browsers, stale pages, inconsistent versions, missing verdicts and changed exports. Preserve VS146 checks. Require independent functional and integrity reviews before publication and on hosted evidence.

Both initial reviews REJECTED malformed Safari agent tokens. The integrity review also reproduced a mismatch in the minor version. Require numeric components, full agent matching and consistent major and minor releases. Add negative tests for these defects.

Corrected functional and integrity reviews APPROVED. All six local checks passed, including 22 report tests. Live Safari evidence requires the hosted Mac job.

[Run 10](https://github.com/AndreMurtaX/vetorim/actions/runs/52095963102) on 2d1416d passed Windows and Ubuntu. Both macos-15 attempts were cancelled in the queue before any steps ran. Move the job to the standard macos-26 ARM64 image and retain all checks.

Functional and integrity reviews of the runner change APPROVED. All six workspace checks passed again.

[Run 11](https://github.com/AndreMurtaX/vetorim/actions/runs/52099863968) on 4f0f529 passed native Mac checks and Chrome. Safari 27.2 opened Components but reported an invalid state. Test the Canvas readback hypothesis with an independent probe before playback, a readback hint only after InvalidStateError and a stage diagnostic on failure. Require all original verdicts, pixels and digests.

Both diagnostic source reviews APPROVED. All six local checks passed, including 23 report tests. A run requiring the hint covers the instrumented test page only.

[Run 12](https://github.com/AndreMurtaX/vetorim/actions/runs/52101264489) on c78a614 passed Chrome and Edge on Windows and Chromium on Ubuntu. The three records in target/VS67-52101264489 passed 276 assertions and matched all 72 digests against the VS142 baseline and fresh local exports. Jobs 161103318733, 161108817639 and 161114430304 were cancelled in the macos-26 queue with no test steps. Both hosted reviews REJECTED full acceptance. Native Mac, Chrome and Safari results remain required on this revision. Do not reuse the earlier Mac evidence. No local Mac changes were made.

The fourth [Mac attempt](https://github.com/AndreMurtaX/vetorim/actions/runs/52101264489/job/161121525679) passed on c78a614. Run 12 concluded successfully. Native macOS 26.7.3 ARM64 passed 403 tests and 268 assertions across 27 replays. Windows Chrome and Edge, Ubuntu Chromium, macOS Chrome and Safari 27.2 passed 460 assertions in total. All 120 digests from target/VS67-52101264489 matched both the VS142 reference and fresh local exports. Native evidence is in target/mac-native-52101264489.json. Each Safari probe raised InvalidStateError and the test page requested willReadFrequently before playback. All six original verdicts and pixel checks passed. Default-context Safari playback, file URLs, manual input and Metal remain unverified here. Final functional and integrity reviews APPROVED for hosted automation.

## VS148 - Original Safari exports

Open all six original index pages in a separate system Safari session. Serve only the original HTML, CSS and JavaScript, matched to the native Mac export baseline. Require working player controls on each page and verify visible colors in Starlock and Tidepost through independent WebDriver screenshots. Reject altered inputs, test pages, stale navigation, failed controls and blank captures. No Canvas configuration, injected player code or simulated clock on this path. Preserve the VS147 suite and require two independent source and hosted reviews.

Functional and integrity source reviews APPROVED. All six workspace checks passed, including 26 report tests. Restart must resume playback from pause. This sequence does not prove a full scene reset. Hosted controls and viewport colors still require direct Safari evidence.

[Run 13](https://github.com/AndreMurtaX/vetorim/actions/runs/52109401802) on ba3fc7a passed the instrumented suite. The original Components page reported Playing immediately after a pause click. Poll the previous state for up to three seconds without repeating input. Add delayed and stuck control tests and log each step across all cases.

Both polling reviews APPROVED. All six workspace checks and 26 report tests passed. An in-flight WebDriver request has its own timeout.

[Run 14](https://github.com/AndreMurtaX/vetorim/actions/runs/52112091591) on 442d527 confirmed all six original pages stayed in Playing after WebDriver element clicks. Exercise the same buttons through DOM activation to isolate listener behavior. Keep every state, hash and screenshot requirement. Pointer delivery remains unverified.

Both DOM activation reviews APPROVED. All six local checks and 26 report tests passed.

[Run 15](https://github.com/AndreMurtaX/vetorim/actions/runs/52115068006) on 7b37ee1 reached Paused on every page. Starlock and Tidepost returned body background 101622 instead of FF967C and FA9B78. Check presentation after bounded delays, finish all controls and diagnose the default context separately if playback fails. Retain the original color and file requirements.

Both diagnostic reviews APPROVED. The local suite passed all six checks and 27 report tests. Both reviewers confirmed simulated blank frames still fail after recording control evidence.

Shutdown checkpoint for [run 16](https://github.com/AndreMurtaX/vetorim/actions/runs/52121067327) on f4fbbbc20ca887d40e0e582a4ecd524622f47f87. Windows and Ubuntu passed. Three Mac attempts were cancelled before startup. Job 161185004988 was queued at the last check. No local test was running. Both judges approved the diagnostic source. Hosted acceptance remains pending.

[Run 16, attempt 8](https://github.com/AndreMurtaX/vetorim/actions/runs/52121067327/job/161342788325) ran f4fbbbc on macOS 26.7.3 ARM64 after seven queue cancellations. Safari 27.2 loaded the six original pages. All 18 hashes and 30 DOM states matched. Starlock and Tidepost returned body background 101622 at their first sample after all three delays. The standalone 32 by 32 default Canvas in about:blank raised InvalidStateError without the player. This suggests a host or browser issue but does not establish its cause. Both independent visual reviews REJECTED. The five instrumented reports passed 460 assertions and matched 120 digests. Native tests passed 403 checks and 268 replay assertions. Evidence is in target/VS67-52121067327 including diagnostic.json. SSH to the physical Mac was blocked before authentication. The local visual kit in target/VS148-original-f4fbbbc contains the 18 unchanged export files and a separate START.html launcher. A manual file URL check is supplementary to hosted HTTP acceptance.

### VS148 physical Mac follow-up

The maintainer reported that Starlock and Tidepost both worked as expected in Safari on the Mac mini. The supplied Vetorim-VS148-Safari.zip (SHA-256 41af1acc3d4857b5340cba0a0f12fea3cd4cfb8ef68adbc5004520024e429f43) contains a separate START.html and six original three-file exports. All 18 file digests match the original-page records for f4fbbbc in run 16. The exports contain neither the readback hint nor check.js. The archive hash identifies the supplied package, not a measurement on the Mac.

Record manual playback for those two scenes only. There are no physical-machine pixel measurements, exact browser version or independent observations of the other four pages. The physical result does not supersede the failed hosted screenshots. Retain all six required color samples and the existing failure behavior. No product or workflow changes.

Independent functional and integrity reviews both APPROVED the two-scene manual result and REJECTED full VS148 acceptance. All six local workspace checks passed again, including 27 report tests and 348 assertions across 23 retrieved examples. The SSH connection to the physical Mac was denied before authentication. Keep VS147 as the last fully verified baseline. Recheck the original screenshots on a runner with a functioning default Canvas before closing VS148.

The maintainer subsequently accepted the manual Starlock and Tidepost result on Mac mini Safari as sufficient to close VS148. This supersedes the requirement to wait for hosted screenshots to close this increment. Run 16 remains failed. Keep its diagnostics and all automatic checks. No claim of a hosted visual pass or coverage of additional physical scenes.

Both functional and integrity reviewers APPROVED closure under the revised criterion. The GitHub Actions screenshot limitation remains open.

## VS149 - Align a layer to a stage edge

Use Ctrl+Shift+arrow, the Windows Edit menu or an align recipe command to place a selected layer flush with the left, right, top or bottom stage edge. Preserve the other coordinate, size, relative motion, hierarchy and selection. Require undo and redo, no history for unchanged placement, preview isolation, rejection of transformed or out-of-range edits and unchanged arrow, nudge and resize behavior.

An initial Linux shortcut test patch targeted the Page Up and Page Down loop by mistake. Restore that guard and test alignment in the arrow loop. The first integrity review APPROVED, but functional review REJECTED the composite transform check. A regression reproduced the error with 200 percent and 50 percent ancestor scales. Check local transforms throughout the ancestor chain and preserve the selected leaf, source and history on rejection.

Both corrected VS149 source reviews APPROVED. The opposing-scale regression now passes. All six local workspace checks passed, including the refreshed RAG corpus and 348 assertions from 23 retrieved examples. A Windows CLI check aligned resetButton in ball.json to (800, 500), reopened the result and moved it to (0, 0). Native Player and the Node web host each passed four position, motion and reset checks. Overwrite and malformed alignment attempts preserved the inputs. Physical keyboard and menu delivery remain unverified. The VS148 hosted screenshot limitation remains open.

[Run 17](https://github.com/AndreMurtaX/vetorim/actions/runs/52179126717) on 34717bd first timed out in Windows PowerShell and Node. Windows passed on retry with unchanged limits. Ubuntu passed. After two Mac queue cancellations, native macOS 26.7.3 ARM64 passed 407 tests and 268 assertions across 27 replays. Five instrumented reports in target/VS67-52179126717 passed 460 assertions and matched 120 digests against both the VS142 baseline and fresh local exports. Original Safari records and failures matched VS148 exactly. The workflow remains failed on the same two hosted screenshots. Both final reviewers APPROVED VS149 alignment independently. Physical shortcut and menu interaction remain unverified.

## VS150 - Windows Studio alignment delivery

Require a visible Windows Studio workspace, all four Ctrl+Shift+arrow shortcuts and all four enabled Edit commands. Check exact delivery, repeat suppression, nested world and local coordinates, selection, undo, redo and restoration without writing a project. Exercise native Windows messages on the test window only. Keep physical input and hosted Safari limitations explicit.

The first desktop launch did not provide an inspectable session. Use the test workspace and its actual Win32 message loop. An early local filter matched zero tests before the test was added. The workflow now requires both success and the exact named passing result. The visible test passed locally, including a repeat with the workflow's explicit MSVC target. All 33 steps checked the delivered event, full scene, nested coordinates, selection, history, selected rectangle color in the GDI back buffer and successful stage transfer. This does not verify physical input, popup hit testing, desktop composition or GPU output.

Functional source review APPROVED. Integrity source review APPROVED. All six workspace checks passed, including 348 assertions from 23 retrieved workflows. Keep the VS148 hosted Safari limitation visible and check this revision on Actions.

[Run 18](https://github.com/AndreMurtaX/vetorim/actions/runs/52188593850) on 594b9b3 passed Windows and Ubuntu. The Windows Studio test passed once in 0.56 seconds with zero ignored. A local negative control using an absent test name failed the workflow guard as expected. Apple Silicon passed 407 native tests and 268 assertions across 27 replays. Five instrumented reports in target/VS67-52188593850 matched 460 assertions and 120 digests against the VS142 baseline and fresh exports. All original Safari records and failures matched VS149 exactly. The workflow remains failed on the original Starlock and Tidepost screenshots. Both final reviewers APPROVED the VS150 Windows scope. No maintainer action required.

## VS151 - Preview isolation and transformed ancestors

Deliver all four Windows alignment shortcuts and all four native Edit commands during running and paused preview. Compare playback with a control without alignment. In edit mode require explicit rejection for rotated and scaled parents and opposing ancestor scales. Preserve the full source, selection and both populated history stacks. Verify restoration and subsequent undo and redo. Keep the VS150 positive test and the hosted Safari check mandatory.

Cargo rejected the second test filter before the argument separator. Pass both exact names to the test harness. The first preview run delivered Resize(Up) instead of AlignStage(Up). Apply synthetic generic and left-side modifiers after dequeuing each key and restore them immediately after decoding it. Preserve production key mappings. Check the front rectangle's transformed center in GDI even with selection hidden in preview.

Both independent source reviews APPROVED. The two named tests passed five consecutive local MSVC runs. The 33 positive steps remain, plus 48 attempts across playing, paused, rotated parent, scaled parent, rotated grandparent and cancelling scales. Omitting either named test failed the CI guard locally. All six workspace checks passed, including 348 assertions across 23 retrieved examples. Physical input, popup hit testing, desktop composition and GPU presentation remain unverified. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

VS151 hosted follow-up: [Run 52301150430](https://github.com/AndreMurtaX/vetorim/actions/runs/52301150430) passed both named Windows tests and Ubuntu. Five reports matched 460 assertions and 120 digests. All six original Safari records matched VS150, including the two hosted screenshot failures. Both final Windows reviews APPROVED.

## VS152 - Keyboard and menu commands in one Studio update

Queue native keyboard and menu commands in both orders before one frame. Verify exact message order and repeat suppression. Require edits before entry and after exit only, with running and paused preview isolation, nested placement, selection, dirty state and complete undo and redo stacks. Keep earlier named checks mandatory.

Both independent source reviews APPROVED. The Windows test exercises 13 batches in each of four directions. It checks nested scene and frame position, running and paused state, selection, dirty state and both full history stacks. Each queued key and repeat must match its intended window, code and repeat flag. All three named tests passed locally. Omitting each test in turn failed the workflow guard even when the other two passed. All six workspace checks passed, including 348 assertions from 23 retrieved workflows. The tests use synthetic messages with frozen time. Physical input, popup hit testing and live scheduling remain unverified. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

VS152 hosted follow-up: [Run 52306736093](https://github.com/AndreMurtaX/vetorim/actions/runs/52306736093) passed all three Windows checks and Ubuntu. Chrome, Edge and Chromium matched 276 assertions and 72 digests. Three macOS jobs were cancelled without a runner or test steps. Both final reviewers APPROVED the Windows scope.

## VS153 - Mixed commands after scripted preview startup failure

Break a linked Flight scene in memory. Exercise Space, Shift+B and F5 through native keyboard and Playback menu delivery. Require preceding edits to survive, trailing commands to be discarded, an actionable link diagnostic, unchanged controller and consistent edit state including undo and redo. Restore the binding through undo and retry the same command successfully. Preserve all earlier Windows gates.

Both independent source reviews APPROVED. Six paths through 36 native Windows batches exercised 18 expected link failures. Each path verified preceding alignment, discarded trailing commands, saved and working scenes, controller attachment, diagnostics, selection, complete history and successful retry. Simulated clicks stopped and restarted the recovered envelope while the basket continued moving. No production fix was needed. The four named tests passed three consecutive local runs. Omitting any one failed the workflow guard. All six workspace checks passed, including 348 assertions across 23 retrieved examples. Physical input and popup hit testing remain unverified. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

VS153 hosted follow-up: [Run 52316677277](https://github.com/AndreMurtaX/vetorim/actions/runs/52316677277) passed four Windows checks and Ubuntu. Three browser reports matched 276 assertions and 72 digests. Neither macOS attempt obtained a runner. Both final reviewers APPROVED the Windows scope.

## VS154 - Invalid controller reload during active preview

Exercise F5 and Playback reload in a running and paused Windows preview. Reject syntax, binding and size errors without replacing the accepted script, live state or editor history. Respect prior pause commands and discard trailing inputs. Confirm the old handler still works, then load a different valid script from the same temporary path and verify a fresh running preview at zero.

Both independent source reviews APPROVED. Twelve rejected reloads preserved the accepted controller and live Boolean, elapsed time, visible figures, selection, saved and working scenes and both history stacks. Four valid replacements started at zero. Simulated clicks distinguished the old and new handlers. Each test used a private controller copy and verified cleanup. The five named tests passed three consecutive local runs. Omitting the new test failed the workflow guard. All six workspace checks passed, including 348 assertions across 23 retrieved workflows. No production fix was needed. Physical input, popup hit testing and timed scenes remain unverified. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

VS154 hosted follow-up: [Run 52325318852](https://github.com/AndreMurtaX/vetorim/actions/runs/52325318852) passed five named Windows tests and Ubuntu. Apple Silicon passed 407 tests and 268 assertions across 27 replays on retry. Five reports matched 460 assertions and 120 digests. The workflow failed on the same two original Safari screenshots as VS151. Both final Windows reviews APPROVED.

## VS155 - Invalid controller reload in timed previews

Exercise keyboard F5 and Playback reload around one-shot frame cues and periodic timers. Check elapsed time, listener ordering, live state, prior pause and restart commands, discarded trailing input, source and history. Require the accepted program to continue until a valid replacement starts at zero. Separately test a deadline coincident with a cue. Preserve existing gates and confine writes to temporary copies.

Both independent source reviews APPROVED. Fourteen Windows reload failures exercised playing, paused, resumed and restarted previews. The deadline test rejected two reloads and verified that callbacks at expiry did not run. All three valid retries started at zero. The seven named tests passed three consecutive local runs. Omitting either new test failed the workflow guard. All six workspace checks passed, including 348 assertions across 23 retrieved workflows. No production fix was needed. The deadline test uses an in-memory fixture. Physical input and popup hit testing remain unverified. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

VS155 hosted follow-up: [Run 52333242223](https://github.com/AndreMurtaX/vetorim/actions/runs/52333242223) passed seven Windows tests and Ubuntu. Three reports matched 276 assertions and 72 digests. Two macOS jobs were cancelled before testing. Both final Windows reviews APPROVED.

## VS156 - Long intervals and periodic event limits

Verify the first 250 frame boundaries per update from a partial frame, dropped periodic callbacks without backlog, full motion time, timer phase and the different outcome of split updates. Check one-shot cues after the limit, failed keyboard and menu reload, and recovery. Require the shared replay to pass Studio, native Player and the exported web host.

Both independent source reviews APPROVED. The expanded SunClock replay passed 51 assertions in Studio, native Player and the Node web host. Two Windows routes rejected ten reloads without losing motion, history or later one-shot cues. The control reached the same visible frames with more periodic ticks. Both valid replacements restarted successfully. All nine named tests passed, and omitting either newly required name failed the workflow guard. The CLI checked both controllers on Flight. All six local checks passed, including the updated corpus and 348 assertions from 23 retrieved workflows. Simulated intervals do not establish physical suspension behavior. Production behavior was unchanged. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

VS156 hosted follow-up: [Run 52376885967](https://github.com/AndreMurtaX/vetorim/actions/runs/52376885967) passed Windows and Ubuntu. Apple Silicon passed 408 tests and 268 replay assertions. Five reports matched 460 assertions and 120 digests. Original Safari screenshots still failed for Starlock and Tidepost. Both final Windows reviews APPROVED.

## VS157 - Timed completion after the periodic limit

Check deadlines immediately before, at and after two simultaneous one-shot cues beyond the first 250 boundaries. Require earlier effects to survive, eligible callbacks to follow scene order, expiry to suppress coincident and later work, and the terminal state to persist until restart. Compare single and split advances in Studio, native Player and exported JavaScript. Preserve all existing gates.

Both independent source reviews APPROVED. The functional review confirmed that the earlier change makes either callback observable and that the later deadline checks scene order. The integrity review confirmed temporary writes and all ten mandatory Windows tests. All ten passed locally. Omitting the new name failed the guard. An initial fixture passed compiled code to the source checker and was rejected. The corrected test checks each temporary drawing with its controller before building. Native Player and exported JavaScript under Node each passed 180 assertions. All six local checks passed. The new cases use simulated time and do not add physical browser input coverage. No production changes or maintainer action required. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

VS157 hosted follow-up: [Run 52400689705](https://github.com/AndreMurtaX/vetorim/actions/runs/52400689705) passed Windows and Ubuntu. Three reports matched 276 assertions and 72 digests. Both macOS attempts were cancelled before testing. Both final Windows reviews APPROVED.

## VS158 - Collection at the deadline

After more than 250 boundaries, accept collection with exactly one millisecond left. Reject the same click at expiry and after overshoot. Verify simultaneous cue effects, score, victory versus timeout, frozen state after repeated input and restart. Deliver elapsed time and click together in Studio and replay equivalent sequences in native Player and exported JavaScript. Preserve all existing gates.

Both independent source reviews APPROVED. The functional review confirmed opposite outcomes for the same 6000 ms click with deadlines one millisecond apart. Integrity confirmed isolated temporary writes and preservation of all prior gates. The compiler correctly rejected an initial probe combining assignment with collection. The revised fixture keeps collection alone and checks the frozen clock, score and cue counters. All eleven named tests passed. Omitting the new name failed the Windows guard. Native Player and Node each passed 126 new assertions plus all 180 prior deadline assertions. All six local checks passed. Simulated input does not establish physical mouse timing. No production change or maintainer action required. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

VS158 hosted follow-up: [Run 52416333898](https://github.com/AndreMurtaX/vetorim/actions/runs/52416333898) passed Windows and Ubuntu. Apple Silicon passed 410 tests and 268 replay assertions. Five reports matched 460 assertions and 120 digests. Original Safari screenshots failed with the same diagnostics as VS156. Both final reviews APPROVED.

## VS159 - Simultaneous keyboard and pointer collection

Deliver Left and a click in both orders after a long interval, targeting either the same collectible or distinct ones. At 5999 ms require one point for a shared target and victory for two targets. At 6000 ms expiry must block both commands and the coincident cues. Verify a partial score survives expiry, further input cannot change terminal outcomes, and restart restores both targets. Compare Studio batches against native Player and Node sequences with no intervening time. Preserve prior gates.

Both independent source reviews APPROVED. Functional review confirmed both orders, separate input controls, partial-score expiry, frozen victory and restart. Integrity review confirmed isolated writes and preservation of the eleven prior gates. All twelve named Windows tests passed. Omitting the new test failed the workflow guard. Native Player and Node each passed 154 new assertions. All six local checks passed. These tests simulate input and time. Production code is unchanged. No maintainer action required. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

VS159 hosted follow-up: [Run 52419012384](https://github.com/AndreMurtaX/vetorim/actions/runs/52419012384) passed Windows and Ubuntu. The macOS job was cancelled.

## VS160 - Paused collection on the last playable millisecond

Pause at 5999 of 6000 ms, suppress both input orders through a long hold and preserve both targets. Resume alone must score zero. Resume with Left and a click must score once on a shared target or win on distinct targets. One live millisecond later a partial score must expire before another collection. Victory must stay frozen. Preserve the prior gates and Safari limitations.

Functional review APPROVED by inspection of both orders, resume controls and terminal outcomes. Integrity review APPROVED by inspection of fixture isolation, compatibility and mandatory Windows gates. The first Player fixture omitted collect targets and failed parsing. Explicit targets fixed the fixture. All thirteen named Studio tests and the Player pause test passed on Windows. Omitting either new test independently failed its guard. All six local checks passed (450 Rust tests passed, 14 ignored in the quick suite). Player and Node retained 460 deadline assertions each. Node also passed all four pause combinations using simulated DOM events. No physical timing or Safari claim. No production changes or maintainer action required. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

## VS161 - Interleaved pause at the deadline

Test both input orders against shared and distinct targets at 5999 and 6000 ms. Require only the first live hit to survive pause, an eight-second hold and a bare resume nine seconds later. Compare an immediate retry with one at expiry. Check the surviving target, score, clock, terminal state and restart. Preserve prior Windows checks and exercise exported JavaScript in Node.

Functional review APPROVED the 12 cases per path, including target identity, bare resume and retry timing. Integrity review APPROVED fixture isolation and preservation of all previous gates. Windows passed all 14 named Studio and two Player checks. Each guard rejected an independent omission of its new test. Player and Node retained 460 deadline assertions each. Node passed the interleaved DOM cases. All six local checks passed, including 452 Rust tests with 14 ignored. No production changes or maintainer action required. Simulated events do not establish hardware timing or Safari compatibility. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

VS161 hosted follow-up - [Run 52993734509](https://github.com/AndreMurtaX/vetorim/actions/runs/52993734509) passed Windows and Ubuntu. The macOS job reproduced the VS160 Starlock and Tidepost Safari screenshot failures.

## VS162 - Interleaved restart at the deadline

Cross both input orders and shared or distinct targets with old and new deadlines of 5999 or 6000 ms elapsed. Verify the first hit separately, then restart between inputs. Require only the second target to be collected with a full clock, no stale timeout or counters and no duplicate score. Check victory versus timeout on the new clock and retry after the result. Keep all prior gates.

Functional review APPROVED the 16 cases per path, including first-hit controls, target identity, fresh deadlines and frozen outcomes. Integrity review APPROVED fixture isolation and preservation of the previous gates. Windows passed all 15 named Studio and three Player tests. Independently omitting either new test failed its workflow guard. Player and Node retained 460 deadline assertions each. All six local checks passed, including 454 Rust tests with 14 ignored and 348 assertions across 23 retrieved examples. The tests simulate input timing. No production changes or maintainer action required. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

VS162 hosted follow-up - [Run 52999972576](https://github.com/AndreMurtaX/vetorim/actions/runs/52999972576) passed Windows and Ubuntu. macOS Chrome passed. Safari reproduced the Starlock and Tidepost screenshot failures.

## VS163 - Restart with a suppressed collection input

Pause with one millisecond left and zero or one point. Try both input types after eight paused seconds and again nine seconds later just before restart. Require a running clock at zero elapsed, cleared score and counters, and no delayed collection after an idle millisecond. Allow an explicit hit after restart and a subsequent retry on the suppressed target. Preserve all earlier checks.

Functional review APPROVED eight cases per path, including distinct targets, idle time and explicit retry. Integrity review APPROVED fixture isolation and preservation of prior gates. Windows passed 16 named Studio and four Player tests. Independently omitting either new test failed its workflow guard. Player and Node retained 460 deadline assertions each. All six local checks passed, including 456 Rust tests with 14 ignored and 348 assertions across 23 retrieved examples. Input timing was simulated. No production changes or maintainer action required. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

VS163 hosted follow-up - [Run 53007910364](https://github.com/AndreMurtaX/vetorim/actions/runs/53007910364) passed Windows and Ubuntu. The macOS retry passed Chrome and reproduced the Starlock and Tidepost Safari screenshot failures.

## VS164 - Focus loss between pause and restart

Pause at 5999 ms with zero or one point. Deliver focus loss, an eight-second idle interval and focus return. Require the original score, target identity and last millisecond to survive. Suppress Left before restart, verify an empty running round after restart and an idle tick, then win with fresh keyboard and mouse input. Preserve all existing checks.

Functional review APPROVED delivery, frozen timing, restart and fresh input. Integrity review APPROVED hidden window isolation, test-only dependencies and preservation of all prior gates. Windows passed 17 named Studio and five Player tests. Each new test failed its guard when independently omitted. Node passed both focus cases. All six local checks passed, including 458 Rust tests with 14 ignored and 348 assertions across 23 retrieved examples. Synthetic focus notifications do not verify physical window switching or native macOS and Linux focus handling. No maintainer action required. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

VS164 hosted follow-up - [Run 53023280146](https://github.com/AndreMurtaX/vetorim/actions/runs/53023280146) passed Windows and Ubuntu. macOS Chrome passed and Safari reproduced the Starlock and Tidepost screenshot failures.

## VS165 - Resume after focus loss with one millisecond left

Preserve zero or one point through focus loss, return, a blocked key and bare resume. Retry immediately or one live millisecond later. Verify target identity, remaining time, victory or timeout and the score after repeated input. Preserve restart coverage and the existing workflow guards.

Functional review APPROVED the four cases per path, including blocked input, bare resume, victory and timeout. Integrity review APPROVED isolation and preservation of restart tests and workflow gates. Windows passed 18 named Studio and six Player tests. Each new test failed its guard when independently omitted. Node passed four resume and two restart cases. All six local checks passed, including 460 Rust tests with 14 ignored and 348 assertions across 23 retrieved examples. Timing and focus notifications were simulated. No production change or maintainer action required. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

VS165 hosted follow-up - [Run 53028819977](https://github.com/AndreMurtaX/vetorim/actions/runs/53028819977) passed Windows and Ubuntu. macOS Chrome passed and Safari reproduced the Starlock and Tidepost screenshot failures.

## VS166 - Mouse collection after focus loss and resume

Pause with one millisecond left and zero or one point. Lose and regain focus. Ignore a paused click and preserve the score on bare resume. Verify a fresh click immediately and at expiry, including target identity, victory versus timeout and terminal retries. Preserve keyboard and restart coverage.

Clippy exposed a Player helper referencing a test fixture in a normal build. Restricting it to Windows tests fixed the build. Functional review APPROVED the corrected press and release checks and four mouse cases per path. Integrity review APPROVED test isolation and preservation of all prior checks. Windows passed 19 named Studio and seven Player tests. Independently omitting each new test failed its guard. Node passed four mouse, four keyboard and two restart cases after focus return. All six local checks passed, including 462 Rust tests with 14 ignored and 348 assertions across 23 retrieved examples. Focus and pointer input were simulated. No production behavior changes or maintainer action required. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

VS166 hosted follow-up - [Run 53030948775](https://github.com/AndreMurtaX/vetorim/actions/runs/53030948775) passed Windows and Ubuntu. The macOS retry passed Chrome and reproduced the Starlock and Tidepost Safari screenshot failures.

## VS167 - Interrupted mouse gesture with one millisecond left

Press Peak 1 at 5999 ms with zero or one prior point. Lose focus and release before or after focus returns, with zero or one millisecond elapsed. Check native down and up delivery, target identity, frozen victory, timeout and a subsequent click on Peak 3. In Node test both delivery and suppression of the canvas click. Keep all existing gates.

Functional review APPROVED eight cases per Windows application and 16 Node cases. Integrity review APPROVED helper isolation and preservation of existing checks. After removing trailing whitespace flagged by rustfmt, Windows passed 20 named Studio and eight Player tests. Each workflow guard rejected its new test's omission. All six local checks passed, including 464 Rust tests with 14 ignored and 348 assertions across 23 retrieved examples. Native press and web click timing remain distinct. Physical focus switching, capture loss and browser click generation were not verified. No production changes or maintainer action required. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

VS167 hosted follow-up - [Run 53035121244](https://github.com/AndreMurtaX/vetorim/actions/runs/53035121244) passed Windows and Ubuntu. macOS Chrome passed and Safari reproduced the Starlock and Tidepost screenshot failures.

## VS168 - Next click after mouse capture loss

Require native capture before releasing it without a button-up event. Verify an empty input frame, then an intact new press and release on the other target before and at expiry. Preserve target identity, score, terminal outcomes and restart. In Node verify the next click and exercise the slider's pointer-specific capture cleanup. Preserve all previous gates.

Functional review APPROVED native capture ownership, missing release, next click and slider recovery. Integrity review APPROVED isolation and preservation of existing checks. Windows passed 21 named Studio and nine Player tests. Each workflow guard rejected omission of its new test. The template suite passed, including two Node capture cases and the Mixer drag checks. All six local checks passed, including 466 Rust tests with 14 ignored and 348 assertions across 23 retrieved examples. Browser capture was simulated. Transfer to another native window was not tested. No production changes or maintainer action required. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

VS168 hosted follow-up - [Run 53038612517](https://github.com/AndreMurtaX/vetorim/actions/runs/53038612517) passed Windows and Ubuntu. macOS Chrome passed and Safari reproduced the Starlock and Tidepost screenshot failures.

## VS169 - Slider capture transfer and recovery

Transfer capture during a native slider drag. Verify the second window owns capture, peer input stays isolated, stale moves leave the thumb and value unchanged and a late release cannot revoke peer capture. Test recovery with and without that release. Require a fresh drag, normal release and subsequent click in both Studio and Player.

Studio reproduced a stale move taking the slider from 50 to 100 percent. The Player fixture initially used a motion operation on a static lamp. Changing it to toggle visibility fixed parsing. After filtering unowned drags, both applications still released the peer's capture on a delayed button-up. The Windows loop now checks ownership before release and routes peer mouse messages to their own window. Functional review APPROVED recovery in both release cases. Integrity review APPROVED isolation and prior guards. All 22 named Studio and ten Player checks passed on Windows. Each guard rejected its new test's omission. All six local checks passed, including 468 Rust tests with 14 ignored and 348 assertions across 23 retrieved examples. Two hidden windows shared one thread. Physical and cross-process transfers remain unverified. No maintainer action required. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

VS169 hosted follow-up - [Run 53043404928](https://github.com/AndreMurtaX/vetorim/actions/runs/53043404928) passed Windows and Ubuntu. macOS Chrome passed and Safari reproduced the Starlock and Tidepost screenshot failures.

## VS170 - Recover on a different slider

Test speed to light and light to speed after capture transfer, with and without a late release. Require isolation during stale movement, correct ownership while crossing the first track, normal release and independent reuse of the original slider. Preserve the previous same-track checks and all workflow guards.

Functional review APPROVED both directions, missing and delayed release before a new press, and independent reuse. Integrity review APPROVED test isolation and preservation of same-track coverage. All 23 named Studio and eleven Player checks passed on Windows. Independently omitting either new test failed its guard. The full template suite passed, including four Node recovery cases. All six local checks passed, including 470 Rust tests with 14 ignored and 348 assertions across 23 retrieved examples. Physical input, cross-process transfers and delayed releases after the new press remain unverified. No production changes or maintainer action required. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

VS170 hosted follow-up - [Run 53047844531](https://github.com/AndreMurtaX/vetorim/actions/runs/53047844531) passed Windows and Ubuntu. macOS Chrome passed and Safari reproduced the Starlock and Tidepost screenshot failures.

## VS171 - Repeated transfer during slider recovery

Transfer capture twice between two hidden windows on Windows in a single interaction. Verify ownership and both thumb positions after each step. Check the Mixer counters in Studio and Node. Cover both track orders and independently omit or delay each release before the next press. Preserve single-transfer and same-track coverage.

Functional review APPROVED both transfer orders, all four release combinations and independent reuse. Integrity review APPROVED test isolation, exact workflow guards and preservation of single-transfer coverage. All 24 named Studio and twelve Player checks passed on Windows. Independently omitting either new test failed its guard. The full template suite passed, including eight new Node cases. All six local checks passed, including 472 Rust tests with 14 ignored and 348 assertions across 23 retrieved examples. Physical input, cross-process transfers and delayed releases after the new press remain unverified. No production changes or maintainer action required. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

VS171 hosted follow-up - [Run 53049880854](https://github.com/AndreMurtaX/vetorim/actions/runs/53049880854) passed Windows and Ubuntu. macOS Chrome passed and Safari reproduced the Starlock and Tidepost screenshot failures.

## VS172 - Late mouse release during a new slider drag

After a transfer, start dragging the other slider. Deliver the original release over the first track after a cross-track move. With one mouse, require capture to end without changing either value. Reject subsequent held moves and tolerate a duplicate release. Require another drag and independent click in both orders. In Node also require an unrelated pointer release to leave the new drag active.

Functional review APPROVED both slider orders, duplicate release, stale moves, fresh drag and separate pointer IDs. Integrity review APPROVED isolation, exact workflow guards and compatibility. All 25 named Studio and 13 Player checks passed on Windows. Removing either new test from the selection failed its guard. The template suite passed including four new Node cases. Six local checks passed with 474 Rust tests passed, 14 ignored and 348 assertions across 23 retrieved examples. Physical mouse behavior, cross-process capture and browser event ordering remain unverified. No production changes or maintainer action required. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

VS172 hosted follow-up - [Run 53054070721](https://github.com/AndreMurtaX/vetorim/actions/runs/53054070721) passed Windows and Ubuntu. macOS Chrome passed and Safari reproduced the Starlock and Tidepost screenshot failures.

## VS173 - Late release and new press in one batch

Require exactly two ordered inputs in a single native update after capture transfer. In both slider directions, release then press must retain capture and drag only the second slider. Press then release must leave capture free and ignore the next held move. Check release, stale movement and independent reuse. Mirror both orders in one synchronous Node turn.

Functional review APPROVED exact input order, capture ownership, both slider directions and independent reuse. Integrity review APPROVED isolation, compatibility and preservation of previous coverage. All 26 named Studio and 14 Player checks passed on Windows. Omitting either new test failed its workflow guard. The template suite passed including four new Node cases. All six local checks passed with 476 Rust tests passed, 14 ignored and 348 assertions across 23 retrieved examples. Physical input, cross-process capture and browser queue scheduling remain unverified. No production changes or maintainer action required. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

VS173 hosted follow-up - [Run 53199245336](https://github.com/AndreMurtaX/vetorim/actions/runs/53199245336) passed Windows and Ubuntu. macOS Chrome passed and Safari reproduced the Starlock and Tidepost screenshot failures.

## VS174 - Held move between a late release and a new press

Post three messages in one batch in both orders and both slider directions. Require the uncaptured move to be filtered between release and press. Require the captured move between press and release to reach the second slider over the first track. Check exact native input sequences, capture ownership, both values, subsequent movement and independent reuse. Preserve VS173 and mirror both orders in Node.

Functional review APPROVED ordered inputs, capture ownership, both slider directions and independent reuse. Integrity review APPROVED isolation, compatibility, exact workflow guards and preservation of VS173. All 27 named Studio and 15 Player checks passed on Windows. Omitting either new test failed its guard. The template suite passed including four new Node cases. All six local checks passed with 478 Rust tests passed, 14 ignored and 348 assertions across 23 retrieved examples. Physical input, cross-process capture and browser queue scheduling remain unverified. No production changes or maintainer action required. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

VS174 hosted follow-up - [Run 53201435703](https://github.com/AndreMurtaX/vetorim/actions/runs/53201435703) passed Windows and Ubuntu. macOS Chrome passed and Safari reproduced the Starlock and Tidepost screenshot failures.

## VS175 - Focus loss inside the recovery batch

After capture transfer, press the second slider, lose focus and move across the first track in one batch. Require only the press to reach the application. Check capture, both positions, stale movement after focus returns and a fresh drag with and without a delayed release before it. Test both directions on Windows and in Node.

Before the fix, Player delivered Down and Drag in the focus-loss batch. Node reported that the recovery drag survived blur. Windows now releases owned capture on focus loss and checks ownership on right-button movement as well. The web player clears the slider drag on blur and releases any owned pointer capture.

Functional review APPROVED both directions, suppression of stale movement and fresh drags with or without a delayed release. Integrity review APPROVED capture ownership, compatibility and exact workflow guards. All 28 named Studio and 16 Player checks passed on Windows. Omitting either new test failed its guard. Rebuilding the CLI embedded the updated web player and the full template suite passed including four new Node cases. All six local checks passed with 480 Rust tests passed, 14 ignored and 348 assertions across 23 retrieved examples. Synthetic Windows notifications and simulated Node capture do not establish physical input, cross-process behavior or browser scheduling. No maintainer action required. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

### VS175 - Hosted Chrome timeout

[Run 53209526092](https://github.com/AndreMurtaX/vetorim/actions/runs/53209526092) passed both native focus tests and the four Node cases. Two attempts timed out on Chrome's first Components export at 15 seconds. Edge matched all six cases. Windows Chrome now has a bounded 60 seconds per fresh template profile. Other commands keep the 15 second default. Require the same DOM verdicts, browser identity, assertions and export hashes. A timeout must still abort without evidence.

Functional and integrity re-reviews APPROVED the bounded timeout and unchanged evidence requirements. All 28 report tests and the template suite passed. Three Windows renderer checks (hidden window, menu and toolbar) failed once with timing and key discrepancies. All 49 enabled renderer checks passed serially, then the full six checks passed unchanged with 480 Rust tests passed and 14 ignored. The cause of the transient failures remains unconfirmed.

VS175 hosted follow-up - [Run 53210783519](https://github.com/AndreMurtaX/vetorim/actions/runs/53210783519) passed Windows and Ubuntu. macOS Chrome passed and Safari reproduced the Starlock and Tidepost screenshot failures.

## VS176 - Focus loss between two held moves

In one native batch, press the second slider, move it to 85 percent, lose focus and move over the first slider at 60 percent. Require exactly Down and the first Drag. Preserve both positions through focus return and a stale move, with and without a late release. Check independent recovery in both directions. Preserve VS175 and verify intermediate values in Node.

Functional review APPROVED exact ordered input, both slider directions, retained values and independent reuse. Integrity review APPROVED isolation, compatibility, exact workflow guards and preservation of VS175. All 29 named Studio and 17 Player checks passed on Windows. Omitting either new test failed its guard. The template suite passed including four new Node cases. All six local checks passed with 482 Rust tests passed, 14 ignored and 348 assertions across 23 retrieved examples. Physical input, cross-process capture and browser queue scheduling remain unverified. No production changes or maintainer action required. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

VS176 hosted follow-up - [Run 53214843921](https://github.com/AndreMurtaX/vetorim/actions/runs/53214843921) passed Windows and Ubuntu. macOS Chrome passed and Safari reproduced the Starlock and Tidepost screenshot failures.

## VS177 - Focus round trip between two held moves

Observe both focus notifications between two held moves in a single native update. Require exactly Down and the first Drag, free capture, no motion on the next held move, and a new press before a fresh drag. Preserve both slider directions, missing and delayed release, previous focus scenarios and equivalent synchronous Node coverage.

Functional review APPROVED native message order, exact delivery, both directions and recovery only after a fresh press. Integrity review APPROVED trace isolation, compatibility, workflow guards and preservation of VS175 and VS176. All 30 named Studio and 18 Player checks passed on Windows. Omitting either new test failed its guard. The template suite passed including four new Node cases. All six local checks passed with 484 Rust tests passed, 14 ignored and 348 assertions across 23 retrieved examples. Physical input, cross-process capture and browser queue scheduling remain unverified. No production changes or maintainer action required. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

VS177 hosted follow-up - [Run 53223378138](https://github.com/AndreMurtaX/vetorim/actions/runs/53223378138) passed Windows and Ubuntu. macOS Chrome passed and Safari reproduced the Starlock and Tidepost screenshot failures.

## IDE01 and DOC01 - Studio design and documentation

Specify the shared document model, four views, recovery, local assistance and acceptance scenarios without changing V01 through V07. Provide a task index, first game, Studio manual, selected API, cookbook and local authoring guide. Retain previous paths. Require working local links, source inventory coverage, validated Rush and Mixer replays, and an isolated preset variation. Reject stale links and mismatched evidence.

IDE01 functional review APPROVED the shared revision model, four workspaces and Mixer acceptance scenario. Integrity review APPROVED V01 through V07, draft safety and optional local inference boundaries. This specification does not implement a new UI or model service.

DOC01 functional review APPROVED navigation, current capabilities and replay expectations. Integrity review APPROVED source packaging, offline checks and unchanged browser assertions. Corrected the outdated audio restriction in the authoring guide and regenerated the 190-record corpus. The 449-file source kit passed extraction and the guide checks. Temporary mutations to a file link, heading, API expression and index entry were rejected. Rush passed 18 assertions and exported three web files. Mixer and a temporary preset variant passed 19 assertions each. The documented noninteractive PowerShell steps also passed. All six local checks passed with 484 Rust tests passed, 14 ignored and 348 assertions across 23 retrieved examples.

Interactive use and real browser playback of the new walkthrough were not tested. The selected API examples do not establish full coverage. No maintainer action required. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

IDE01 and DOC01 hosted follow-up - [Run 53225799095](https://github.com/AndreMurtaX/vetorim/actions/runs/53225799095) passed Windows and Ubuntu. macOS Chrome passed and Safari reproduced the Starlock and Tidepost screenshot failures.

## DOC02 - Verified Vetorim Script API catalog

Require offline lookup by ID, example and ambiguous member, generated reference parity, source kit inclusion and compiler and replay evidence. Reject malformed or missing records, stale snippets, invalid spellings and incorrect replay totals.

Functional review initially APPROVED lookup and example coverage. Integrity review REJECTED a false positive when Video.play evidence replaced Audio.play. Added a declaration check for 15 entries with shared member names and an explicit regression. Both independent reviews APPROVED the revised implementation. All 18 cross-owner substitutions failed. The declaration check assumes explicit types in the selected controllers and does not resolve arbitrary scopes.

Windows denied replacement of the default Studio executable. An isolated Cargo target (target/doc02-build) passed all six checks with 484 Rust tests passed, 14 ignored, 190 retrieval records and 348 assertions in 23 workflows. The 453-file extracted source kit also passed the catalog checks for 90 symbols, 90 rejected spellings and 483 assertions across 24 native replays. Missing IDs, stale snippets, wrong assertion counts and stale generated documentation failed in temporary copies. Documentation navigation and the Rush, Mixer and preset checks passed.

The catalog does not prove every signature or description. Studio integration and local inference remain future work. No maintainer action required. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

DOC02 hosted follow-up - [Run 53230242408](https://github.com/AndreMurtaX/vetorim/actions/runs/53230242408) passed Windows and Ubuntu. macOS Chrome passed and Safari reproduced the Starlock and Tidepost screenshot failures.

## AI01 - Optional local API retrieval

Preserve offline exact lookup. Test paired English and Portuguese questions about animation pause, collision detection and slider binding. Require the intended canonical ID among at most three candidates. Reject invalid IDs, redirects, oversized replies and remote models. Return only reviewed catalog fields. Keep project files, inference and downloads out of hosted tests.

The initial functional review APPROVED offline lookup. Integrity review REJECTED raw exception text because a duplicate response key could forge terminal output. Replaced it with fixed diagnostics and added a regression. Both independent reviews APPROVED the revised handling and final bounded description selection.

On Windows a temporary loopback Ollama instance used existing model files with cloud access disabled. The Laya embedding probe failed on incompatible pooling. Qwen 2.5 7B selected the expected API for five of six questions using IDs alone. The English overlap question returned no candidates. Added up to four relevant public descriptions and repeated the same paired questions. MovieClip.pause, Display.hitTestObject and Slider.bindThumb ranked first in both languages. The Portuguese slider response also included Control.enabled. This small sample does not establish general accuracy. The temporary service was stopped and the model copies removed.

All six checks passed with 484 Rust tests passed, 14 ignored, 190 retrieval records, 483 catalog assertions and 348 workflow assertions. Checked search and replay verification in the extracted 454-file source kit. Hosted tests simulate the Ollama protocol. There is no Studio chat or training in this increment. No maintainer action required. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

AI01 hosted follow-up - [Run 53239092172](https://github.com/AndreMurtaX/vetorim/actions/runs/53239092172) passed Windows and Ubuntu. macOS Chrome passed and Safari reproduced the Starlock and Tidepost screenshot failures.

## AI02 - Ambiguous and unsupported API requests

Compare complete receiver sets for play and pause, a specific video request, invalid Slider and Sprite calls and unsupported database and HTTP operations in English and Portuguese. Require offline resolution of explicit references and no invented replacements. Preserve the local model boundary, exact lookup and verified examples.

On Windows, the AI01 baseline matched 10 of 14 expected ID sets. Both languages missed the complete play and pause sets. AI02 resolves explicit references offline and matched all 14 on the same questions. Eight used local symbol lookup. Six used Qwen 2.5 7B through a temporary loopback Ollama instance with cloud access disabled. The separate 27-case English run passed 24 offline cases and three live cases. The temporary server and model copies were removed. This sample cannot guarantee model relevance. An empty list is inconclusive outside the catalog.

Both reviewers initially REJECTED spacing failures. The functional review found dropped unknown prefixes. The integrity review also found an unknown spaced call reaching inference and a namespace mismatch. Fixed path and call recognition, included namespaces and covered five regressions. An earlier test exposed a common word being read as Event. Type hints now require exact case. Both reviewers APPROVED the revised implementation. Punctuation and complex expressions can still confuse the heuristic.

All six checks passed with 484 Rust tests passed, 14 ignored, 190 retrieval records, 483 catalog assertions and 348 workflow assertions. The extracted 454-file kit passed the offline checks and three documented lookups. Hosted checks use no live model. No maintainer action required. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

AI02 hosted follow-up - [Run 53242631987](https://github.com/AndreMurtaX/vetorim/actions/runs/53242631987) passed Windows and Ubuntu. macOS Chrome passed and Safari reproduced the Starlock and Tidepost screenshot failures.

## 3D01 - Ember Run

Build an original playable downhill example with a perspective chase camera, elevation-dependent speed, steering, braking, jumping, collisions and a vector overlay. Verify the existing geometry limits, pause, restart and repeatable finishes. Keep it isolated from existing scene files and export.

Initial GPU capture exceeded the 512-figure limit and then the per-figure size limit. Reduced the visible strip count, grouped faces and bounded near-camera magnification. Checked assembly at 121 course positions. Two Windows GPU captures of the starting view matched. The native window opened and responded. Interactive play, other desktop hosts and browser rendering of this example remain unverified.

Integrity review APPROVED isolation, source packaging and render limits. Functional review REJECTED a brake check that a later collision could satisfy. Compare speed and travel before impact at 100 ms. Both reviewers APPROVED the revision. Disabling braking in an extracted 455-file source kit failed that assertion. Restoring the code passed all five example tests. The six local checks passed with 484 Rust tests passed, 14 ignored, 190 retrieval records, 483 catalog assertions and 348 workflow assertions. Windows CI runs the separate example tests. No maintainer action required. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

3D01 hosted follow-up - [Run 53244190403](https://github.com/AndreMurtaX/vetorim/actions/runs/53244190403) passed Windows and Ubuntu. macOS Chrome passed and Safari reproduced the Starlock and Tidepost screenshot failures.

## 3D02 - Chase camera and clipping

Verify both turn directions, a stationary panel, pause and restart, clipped and hidden polygons, and the order of terrain, sled and rocks before and after passing. Preserve existing controls and the figure budget. Check a repeatable GPU view during a jump.

Integrity review APPROVED the projection bounds and source compatibility. Functional review initially REJECTED a test that could pass through lateral translation alone. Both reviews APPROVED the new fixed-position rotation test. Disabling camera yaw in a temporary 455-file source kit failed only that test. Restoring it passed all nine example tests, including crossing edges, terrain and rock order and assembly at 121 positions. Two Windows GPU captures of the same jump matched. Reusing the capture path failed without changing the file.

All six local checks passed with 484 Rust tests passed, 14 ignored, 190 retrieval records, 483 catalog assertions and 348 workflow assertions. This native experiment retains approximate strip ordering. Interactive steering and other GPU hosts were not tested here. No maintainer action required. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

## 3D03 - Ember Run time trial

Turn the native example into a playable game with selectable challenges, gems, boosts, shields, time limits, scoring, replay and progression. Prove all levels are winnable through game inputs and that doing nothing cannot win. Exercise loss reasons, bonus limits, final-tick behavior, restart and session records.

Simulated keyboard commands at 150 ms intervals won all three challenges. An idle sled lost on every level. Tests cover collection, streaks, shields, timeout, missed quotas, final-tick completion, pause, retry, level selection, score and rendering. Both reviewers initially REJECTED the circular score assertion. Both APPROVED independent totals for four wins across two levels. In a temporary 455-file kit, suppressing finish bonuses and overwriting a higher best score each failed the new test. Restoring the source passed all 15 tests.

All six checks passed with 484 Rust tests passed, 14 ignored, 190 retrieval records, 483 catalog assertions and 348 workflow assertions. Inspected Windows GPU captures and verified native window startup. Full races used simulated game inputs. Human difficulty balance, other platforms and web playback are unverified. Levels share terrain and records last for the session. No maintainer action required. See the [Actions history](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for hosted results.

## 3D04 - Ember Run alpine series

The [release graph](ember-release.md) defines the challenge, visual, sound and packaging gates. Four Expert routes initially failed. Adjusted landing corridors and pilot jump timing. All 18 runs now finish through keyboard input, including a one-impact Expert recovery at 150 ms. The integrity judge rejected the decisive reset batch and a landing bonus on impact. Added regression checks and fixed both before approval.

Inspected 21 GPU views. Moved trees out of the drivable area, corrected result controls and fixed an exposed background wedge on Cinder Pass after rejection. Repeated the edge capture and checked the fallback palette. Both judges approved the updated challenge and art. Both auditioned and approved the ten procedural effects. The 6.5-second stereo sample peaked at 22310 of 32767 with RMS 2570. Windows accepted silent buffer submission, reuse and shutdown. Physical speakers, end-to-end latency and human difficulty calibration remain unverified. The 720 m game targets Windows x64. No change to browser support, project formats or other games.

Both judges approved the release rehearsal for publication and hosted checks. Local validation passed with 484 Rust tests, 14 ignored, 483 API assertions and 348 workflow assertions. The 23 example tests and targeted Clippy passed separately. The extracted Windows x64 binary matched the optimized build and reproduced all 21 GPU captures and the stereo render byte for byte. The inventory contains 458 paths. Local package at target/ember/Ember-Run-1.0-Windows-x64.zip with SHA-256 619419f8fc79e49150569b256a8a95bc4707b805de38cf8f83e404c872da7f68. Only sources and documentation are published. Check the [hosted Windows job](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for the release verdict. No maintainer action required.

## MAC01 - Physical Mac verification

Use the [Mac mini workflow](platforms.md#primary-mac-mini-check) as the primary macOS check. Require a matching source fingerprint, valid Metal and kit evidence, Ember Run checks and independent Chrome and Safari verdicts. Reject partial, duplicate, failed or stale remote evidence. Do not attach a self-hosted runner to the public project. Windows and Ubuntu remain automatic. The hosted Mac remains available by manual dispatch.

[3D04 hosted results](https://github.com/AndreMurtaX/vetorim/actions/runs/53297240973) passed Windows including 23 Ember Run tests and Ubuntu. Hosted Safari failed the two original Starlock and Tidepost screenshot checks. The Windows execution sandbox denied local SSH before authentication. No physical Mac result is claimed.

MAC01 functional and integrity reviews APPROVED for tooling publication. The integrity review initially rejected saving a client verdict before checking SSH status. The client now logs the status and publishes a report only after all checks pass. Five offline tests exercise the report contract. Local workspace validation passed and a fresh source snapshot excluded the local host alias. Live Apple Silicon, Safari and Metal checks remain pending.

## 3D05 - Reusable projection and scripted preview

Acceptance required reusable vector math, poses, perspective, clipping, indexed meshes and bounded scene projection, an unchanged Ember Run image set and [a working Studio preview](README.md#preview-a-scripted-3d-scene) driven by a typed script. No new 3D syntax or serialized fields. The first preview exceeded the lettering limit, showed back faces and overlapped the controls. Split the labels, culled cube back faces and reframed the camera. The integrity review rejected a projected width of 10200 pixels. Clip oversized paths to the viewport and test both direct and scene output through GeometryCache. Both final reviews APPROVED.

All six checks passed on Windows with 491 Rust tests passed and 14 ignored. All 23 Ember Run tests passed separately. All 21 release GPU images matched the prior 3D04 gallery byte for byte. Verified the Spires controller, camera and reload with simulated input. The default Studio build reproduced the reviewed Windows offscreen preview. Physical keyboard operation, other platforms and 3D web exports were not tested. No maintainer action is needed for this Windows increment.

## 3D06 - Select and adjust individual columns

[Studio preview](README.md#preview-a-scripted-3d-scene) clicks use the last painted contour. Test overlapping faces, empty corners, ties, clipping, layer visibility, HUD exclusion, independent depth limits and reset. Pausing keeps editing available. Failed reloads keep the current state and successful reloads clear overrides. The source and VM frame stay unchanged.

Both reviewers APPROVED publication. Workspace build, formatting, targeted Clippy and 429 Rust tests passed on Apple Silicon with six ignored. All 22 local Ember Run tests passed separately. Checked the gold probe at depth 78 in an isolated software render with simulated input. The dependency and retrieval checks passed for 15 packages and 190 records. The wider verification script stopped at a sandboxed sysctl call. No Metal adapter was visible in that session. Physical pointer input and GPU presentation remain unverified for this increment. MAC01-R1 evidence applies only to its own revision.

## 3D06 - Windows inspector and persistence

Integrated the Apple Silicon picking revision before adding [seven editable properties](README.md#preview-a-scripted-3d-scene). Require independent Z translation and depth, clicks isolated from the script, reversible edits, ID-based restoration after reordering, and no partial application on malformed or mismatched snapshots. The functional reviewer flagged outdated reset and persistence instructions. Updated the guide. Both reviewers APPROVED. An invalid latest snapshot blocks explicit loading until moved aside. Previous files remain intact.

All six local checks passed on Windows, including 497 Rust tests with 14 ignored. The 23 Ember Run tests passed separately. Simulated mouse and key events exercised edits, undo, redo, reset, pause and reload. Both Windows builds produced identical offscreen images of the selected Spires probe. Verified the source and controller with the existing 2D runtime. No physical mouse or Mac run is claimed for the new inspector. No maintainer action required.

## 3D07 - Direct manipulation in Studio

Require [mouse controls](README.md#preview-a-scripted-3d-scene) for six independent translation and size fields plus yaw, relative snapping, one undo step per gesture and cancellation without losing redo. Keep the inspector, script and file boundaries intact. A missing release could leave the simulation suspended. The Windows callback now reports capture ownership and the preview finishes the gesture on loss.

Verified all three tools with offscreen GPU captures of Spires. Both Windows builds produced identical Move captures. Automated events cover rotated axes, repeated samples, angle wrap, limits, cancellation and a hidden Windows capture loss. Long drags can diverge from the projected tip. Orbit or use the inspector for hidden handles. No physical mouse or Mac session is claimed for this change.

The integrity review caught a two-pixel drag across the angle seam that could replace +180 with -180 and clear redo. Full-turn deltas now preserve the original signed angle. The functional review also identified a jump at the center of the ring. The dead zone now retains the last value. Regression tests cover both signed endpoints and motion through the center. A concurrent test build hit a Windows executable lock. The separate rerun passed all ten preview tests.

Both independent reviewers APPROVED after the fixes. All six local checks passed on Windows with 502 Rust tests passed and 14 ignored. All 23 Ember Run tests passed separately. No maintainer action required.

## 3D07 - AppKit preview history

[Windows and Ubuntu](https://github.com/AndreMurtaX/vetorim/actions/runs/53317521562) passed for the initial mouse controls. The Mac functional review rejected keyboard history because the menu-free preview filtered modified keys. The integrity review confirmed this gap. A separate preview input mode now allows history commands and retains the existing Player and Studio bindings. Test cancellation during a drag, late motion and release, retained redo, and isolation of unrelated shortcuts.

On Apple Silicon the workspace build, formatting and targeted Clippy passed. 438 Rust tests passed, six were ignored and 22 Ember Run tests passed separately. The package graph and 190 retrieval records passed before the sandbox denied the architecture query in tests/verify.py. Input tests used simulated events. A physical AppKit session is not claimed.

Both independent reviewers APPROVED the AppKit history correction for publication after verifying the input mapping and drag cancellation regressions.
