# Vetorim

Vetorim is a Rust development environment for creating interactive vector animations and 2D games. Draw a scene in **Studio**, give objects motion and click actions, then export it for the standalone **Player**. The **CLI** validates projects and compiles them from the command line.

**[Documentation](docs/README.md)** | [Build your first game](docs/getting-started.md) | [Studio manual](docs/studio.md) | [Game cookbook](docs/cookbook.md) | [Script API](docs/api.md) | [Local authoring help](docs/assistant.md)

Preview in Studio or open a compiled `.vplay` in the native desktop Player without a browser. For a web edition, export the project as HTML, JavaScript and Canvas 2D. See [where your game runs](docs/README.md#where-your-game-runs).

**Windows x64 preview** · [Quick start](#quick-start) · [Studio controls](#studio-controls) · [Scene format](docs/rag/guide.md) · [Architecture](docs/architecture.md) · [Development log](docs/development.md)

**[Try the five workflows](docs/workflows.md)** in the current workspace. Start with typed motion, then explore transforms, vector editing, timelines, controls and media. The guide includes a reproducible Studio project and export commands.

**Group layers** in VS104 Design. Select a layer, press **Shift+M** and click another layer with the same parent. Alternatively, use Tab to focus a sibling and Space to mark it. Press Enter to group or Esc to cancel. The selected group can now move as one object. Use **Shift+U** to dissolve a neutral group. The Windows Edit menu offers both commands.

**Try display groups** in the VS103 workspace. Run `target/debug/vetorim-studio examples/lamps.json --script examples/lamps.vts` and press Space. Click a lamp to slide both or click between them to toggle the pair. The [drawing](examples/lamps.json) contains nested groups with separate opacity levels. The [controller](examples/lamps.vts) listens on their shared parent.

**Import SVG layers** in the VS101 workspace. Open `examples/empty.json` in Studio, choose **File > Import SVG...** on Windows and select [Capsule](examples/capsule.svg). The drawing becomes eight editable layers. Ctrl+Z undoes the entire import. Attach [the controller](examples/capsule.vts), press Space and click the blue window to move the moon.

For a new file, run `target/debug/vetorim-studio --import-svg examples/empty.json examples/capsule.svg capsule.json`. Use a fresh output name. This importer accepts flat rectangles, circles, ellipses and polygons on a 900 by 540 canvas. VS102 also accepts [closed cubic paths](examples/drop.svg) with explicit absolute M, L and C segments followed by Z. Import Drop, press Y and then 2 to adjust the closing handle. Press Enter to apply. See the [SVG subset](docs/architecture.md#vs101-svg-shape-import) before exporting artwork from another tool.

**Edit a gradient** in VS100 Design. Select a layer and press **Shift+I** to choose the end color. A new gradient runs left to right. Use **I** for the start color, **Shift+H** to switch between horizontal and vertical, and **Shift+O** to keep only the start color. Windows also offers these commands under Shape. Recipes use `gradient vertical A028F0`, `gradient horizontal 00AAFF` or `gradient off` after selecting a layer.

**Try a linear gradient** in the VS99 workspace. Run `target/debug/vetorim-studio examples/prism.json --script examples/prism.vts`. Press Space and click the blue tile to rotate it. The purple edge moves from right to bottom. Press R to restart. See [Prism](examples/prism.json) and [the controller](examples/prism.vts).

**Set layer opacity** in the VS98 workspace. Open [Glass](examples/glass.json), select a layer in Design and use **[** or **]** to change opacity by ten percentage points. The Windows Shape menu offers the same controls. Use a recipe with `select-id pane` and then `opacity 37` on separate lines for exact percentages.

**Draw a custom path** in a VS96 or newer workspace build. Start Studio with `target/debug/vetorim-studio examples/empty.json` and press **Z**. Click to place corners or drag as you place a point to create Bezier handles. Place at least three points and press **Enter** to close. **Backspace** removes the last point and **Esc** discards the draft. Press **S** after closing to save. Try [Harbor](examples/harbor.json) with [its script](examples/harbor.vts) for an interactive example.

**Edit a path** in a VS97 or newer workspace build. Select it and press **Y** in Design. **Tab** cycles anchors. Press **1** for the anchor, **2** for its incoming handle or **3** for its outgoing handle. Drag the highlighted point or use the arrow keys. Press **C** for a corner, **R** to revert the draft, **Enter** to apply or **Esc** to cancel. The layer box stays fixed.

**[Vetorim Script](docs/vetorim-script.md)** lets you draw the Flight scene in Studio and program its click behavior in a separate typed controller. Run `target/debug/vetorim-studio examples/flight.json --script examples/flight.vts`. Press Space to test the controller, S to save the visual scene or E to export the compiled project for Player. Save script changes in your editor and press F5 in Studio to reload and play. A failed reload keeps the last accepted controller.

On Windows, use **File → Open source...** for `examples/flight.json`, then **File → Attach or replace controller...** for `examples/flight.vts`. The attachment lasts for this document session. **File → Detach controller** returns to the drawing alone.

Use `examples/mooring.vts` with the same Flight drawing for a typed if/else example. Clicking the balloon pauses or resumes both tracks together. See the [controller](examples/mooring.vts).

Try `target/debug/vetorim-studio examples/flight.json --script examples/clearance.vts` for [state shared by event handlers](examples/clearance.vts). Press Space and click the balloon to pause it. Click the sun to grant a single departure, then click the balloon to resume. R restarts the scene and clears the signal.

[Safety](examples/safety.vts) combines Boolean state and motion checks. Open it with the Flight drawing, try the [operator precedence exercise](docs/vetorim-script.md#vs6--combine-boolean-tests) and press F5 to compare your edit.

### Create an editable game or animation

In the VS48 Windows workspace build, launch `target/debug/vetorim-studio.exe`. In design mode choose File → New Starlock game or File → New Tidepost animation. Studio creates and opens the first free project-N.vproj in its launch directory. Note the folder name in the status line. Press Space to preview. Use Up in the game or click the sun in the animation. Return to design mode with Space. F4 edits a controller copy, F7 saves a new editable project and F11 exports both Player and web versions. Save unsaved or recovered drawings with S before switching. S saves the drawing alone. Use F7 first to keep the controller with your edits. In the P44 Windows kit open vetorim-studio.exe beside START.md for the same File menu. P39 predates these commands.

With the VS47 workspace build, run `target/debug/vetorim-studio --template starlock MyGame.vproj` or `target/debug/vetorim-studio --template tidepost MyHarbor.vproj`. Use a new folder name each time. Studio writes scene.json and controller.vts and exits. Open the game with `target/debug/vetorim-studio MyGame.vproj` and press Space. To change the animation, edit MyHarbor.vproj/controller.vts and set `light.visible = false;` inside dusk. Open `target/debug/vetorim-studio MyHarbor.vproj` and press Space. Click the sun to see the dark tower at night. Export with `target/debug/vetorim-cli export MyHarbor.vproj HarborRelease` to a fresh directory. In P44 run `./vetorim-studio --template starlock MyGame.vproj` or `./vetorim-studio --template tidepost MyHarbor.vproj` from the kit directory. P39 predates this command.

On Windows open StarlockStudio.cmd or TidepostStudio.cmd from the current source workspace. Both use offline Cargo with a populated cache. Press Space for preview. In Starlock press Up to move the ship. In Tidepost click the sun to reveal the moon. Press Space again and F7 to save a new project-N.vproj copy in the workspace. Reopen that copy before editing its script. The P41 source ZIP includes both launchers. In the P44 portable kit use `./vetorim-studio Starlock.vproj` or `./vetorim-studio Tidepost.vproj` from the kit directory.

Play [Starlock](docs/vetorim-script.md#play-and-edit-starlock) with `target/debug/vetorim-studio examples/starlock.json --script examples/starlock.vts`. Press Space. Use the arrow keys or the on-screen buttons to reach the gold station, then click the padlock and collect the star.

Steer a moving balloon with `target/debug/vetorim-studio examples/flight.json --script examples/pilot.vts`. Press Space and use the arrow keys. Click the sun to stop the timeline and keep steering. See [Pilot](examples/pilot.vts) for moveBy calls.

Try keyboard controls with `target/debug/vetorim-studio examples/flight.json --script examples/helm.vts`. Press Space, then use the [four arrows](docs/vetorim-script.md#helm--use-the-keyboard-and-mouse-together) or click the artwork.

On Windows, double-click [FlightStudio.cmd](FlightStudio.cmd) in the workspace root to run the current Studio from source. This launcher uses Cargo offline with the lockfile. Install Rust and populate the Cargo cache before first use. Press F9 to create shared controls, F4 to edit the script and Space to preview. Keep the launcher in the workspace root.

On Windows, open `Status.cmd` in the workspace root to locate the approved preview. If the starter files are present, the Windows demo and Studio lines show their absolute paths. Open FlightStudio.cmd, then press F9 and Space. Keep the launcher next to the Studio executable and the examples folder. The dashboard checks file presence without starting a program or verifying its contents.

Windows builds from VS31 include a [controller editor](docs/vetorim-script.md#edit-a-controller-in-windows-studio). Press F4 in design mode to edit an attached script and save a validated project copy.

In VS38 [add a playback panel](docs/vetorim-script.md#generate-a-playback-panel) from the Windows File menu or run `target/debug/vetorim-studio --starter-controls examples/flight.json target/Controls.vproj` with a new destination.

In VS45 Studio, press **F11** to export the current drawing to both Player and web. Find project.vplay and Web/index.html in the numbered release folder shown in the status bar. Save editable work separately.

With a VS44 workspace build, export a saved project to both targets in one command. Run `target/debug/vetorim-cli export target/Panel.vproj target/Panel-Release` after creating the project below. Play `target/Panel-Release/project.vplay` with Vetorim Player or open `target/Panel-Release/Web/index.html` in a browser. See [combined export](docs/vetorim-script.md#export-a-project-to-both-targets).

With a VS41 workspace build, run `target/debug/vetorim-studio --project examples/controls.json examples/controls.vts target/Panel.vproj` to [create an editable project](docs/vetorim-script.md#reopen-a-scripted-project) without opening a window. Use a new name each time.

The P44 Windows kit includes Check script in the F4 editor, error column navigation, the commented grid example, F11, combined CLI export and both named constant examples. Open ControlsStudio.cmd to inspect the playback panel, FlightStudio.cmd to start with the original drawing or ScoreboardStudio.cmd to edit the scoring script.

In VS39 select a layer, start preview and press Shift+Y to [inspect blocked input](docs/vetorim-script.md#inspect-blocked-input).

Use the [typed button controls](docs/vetorim-script.md#control-input-with-a-button) in a VS37 build with `target/debug/vetorim-studio examples/controls.json --script examples/controls.vts`. Press Space, then Left to pause the balloon and Right to resume. The P34 kit predates this example.

Try the [five-lamp score display](docs/vetorim-script.md#show-a-score-on-the-stage) in the current workspace using `target/debug/vetorim-studio examples/scoreboard.json --script examples/scoreboard.vts`. Press Space and click the sun. This example requires VS36 or newer.

[Generate your first controller](docs/vetorim-script.md#generate-a-controller-from-a-layer) with `target/debug/vetorim-studio examples/flight.json`. Select the sun, press F8, then Space and Y. Click the sun to watch the counter change. Alternatively, open the unlinked Flight drawing with FlightStudio.cmd in the P44 Windows kit and press F9 then Space to control both animated layers.

[Open a scripted project](docs/vetorim-script.md#reopen-a-scripted-project) with `target/debug/vetorim-studio Harbor.vproj`. Keep scene.json and controller.vts together in that folder. Press F7 in Studio to copy the drawing and loaded controller to a new numbered project. On Windows choose File → Open scripted project (scene.json)... and select its scene.json to reopen both files.

Animate [Tidepost](docs/vetorim-script.md#create-and-edit-tidepost) with `target/debug/vetorim-studio examples/tidepost.json --script examples/tidepost.vts`. Press Space, click the sun to reveal the moon, switch the lighthouse off and click a ferry window to pause the crossing.

Play [Sunvault](docs/vetorim-script.md#play-and-edit-sunvault), a switch puzzle with a moving vault door. Run `target/debug/vetorim-studio examples/sunvault.json --script examples/sunvault.vts` and press Space. Read the symbols above the door and submit with the green arrow.

Try [Tickets](examples/tickets.vts) with the Flight drawing. Press Space in Studio, click the balloon to pause, press Y to watch the ticket balance, click the sun twice and click the balloon to fly. See [integer counters](docs/vetorim-script.md#vs8--count-tickets).

Try [Eclipse](examples/eclipse.vts) with the Flight drawing. Click the small basket badge to hide it. Click the sun twice to hide and reveal the balloon, then click the balloon to restore its badge. The tracks keep running while hidden.

[Lantern](examples/lantern.vts) uses the same artwork. Click the sun twice to hide and reveal the balloon. Click the balloon to turn off the badge, then try again. The badge controls whether flight resumes.

### Browser export

In Studio, press **F6** or choose **File → Export for web** on Windows. Open the new `web-N/index.html` in the launch directory. The drawing includes unsaved edits. Export uses the last accepted controller, so press F5 first if you edited the script externally. Keep the three generated files together.

After building the workspace, run `target/debug/vetorim-cli web examples/flight.json --script examples/flight.vts target/Flight-Web` with a new destination. Open index.html in that directory. Click the balloon or basket to pause each track. Click the sun to restart both. Use `target/debug/vetorim-cli web examples/fireflies.json target/Fireflies-Web` for a collection game. Keep the HTML, CSS and JavaScript together. Browser compatibility is experimental.

## Quick start

[Reuse a component](docs/vetorim-script.md#reusable-components) in another scene with File → Insert component. Try the [animated probe](examples/probe.vcomp) in the VS66 Windows workspace.

[Check a script with syntax highlighting](docs/vetorim-script.md#syntax-highlighting-and-diagnostics) in the Windows workspace editor with F4.

In the VS64 Windows workspace, open `target/debug/vetorim-studio examples/orbit.json`. Select probe in Layers. In Design, click a diamond below the stage to select a motion destination. Drag the first marker right until the timing label reads 1800 / 4800 ms. Release to apply, or press Esc during the drag to cancel. The other destinations remain at 2400 and 3600 ms. The probe returns to its start at 4800 ms. The drawing and path stay fixed. The editor snaps to available integer weights and shows the resulting time while dragging. The two adjacent legs must each retain positive duration. Dense markers can overlap. Use J and L to select adjacent stops and 8 or 9 to adjust their weights separately. Ctrl+Z undoes one drag. Press S to save a new drawing or F11 to export. Preview clicks still seek without editing. P44 predates visual retiming.

Open `target/debug/vetorim-studio examples/starlock.json` in the VS63 Windows workspace. In Design, use Layers below Properties to select a covered object. The six rows on each page show parents before their children and frontmost siblings first. A small indent marks a child. Page arrows select the first row on the adjacent page. Clicking a row highlights it and refreshes Properties. Selecting on the stage or pressing Tab also brings the selection into view. The list follows the hierarchy while the source retains paint order. Use Shift+P for the parent and Shift+C for the frontmost child. Press U to detach and Ctrl+Z to undo. Layer selection alone does not change the drawing. The panel is hidden during Preview. P44 predates the layer tree.

In the VS62 Windows workspace run `target/debug/vetorim-studio examples/starlock.json`. Select the ship’s cockpit. Properties shows the ellipse named cockpit, its parent ship, the fill swatch and local coordinates X 18 and Y -20. The initial stage position is X 81 and Y 384. Use the minus and plus buttons beside X or Y for a one-pixel change. Width and Height use ten-pixel steps, limited to 1 through 10000. Fill opens the color picker. Rename changes the layer ID. Undo and Redo work for these edits. Click another object or press Tab to refresh the selection. During Preview, return to Edit to change properties. Press S to save a separate drawing. The P44 kit predates this panel.

In the VS61 Windows workspace build, run `target/debug/vetorim-studio examples/empty.json`. The Design bar sits above the stage. Click Rectangle and Ellipse, then Undo and Redo. Select an object and use Fill to choose its color. Script opens the controller editor for an attached script. Preview switches to playback. Click Pause, then +100 ms to step forward. Rewind pauses at the start and Restart runs from the start. Watch cycles through script fields. Input shows input state for the selected layer. Edit returns to the drawing. Export writes a new Player and web release. Release on the same button to activate it. Move away before releasing to cancel. P44 predates the command bar.

In the P44 Windows kit open GridStudio.cmd for the editable formula grid. The kit also supports 1 ms and 10 ms preview steps.

[Edit Starlock grid formulas](docs/vetorim-script.md#edit-starlock-grid-formulas) to change the ship’s step size and save a playable copy. The [controller](examples/grid-formulas.vts) uses the existing board. Restore the default scale before playing a full round.

In a VS57 Windows workspace build, open `target/debug/vetorim-studio examples/orbit.json`. Select the probe, press Space and click a purple destination. Press comma to inspect 1 ms earlier or period to inspect 1 ms later. Hold Shift while tapping either key for 10 ms. Each tap restarts the simulation at the new time and pauses, clearing runtime interactions and destination focus. Timing stays within the current timeline, from zero through the deadline or the last millisecond before a loop repeats. F resumes. N advances the live simulation by 100 ms. P43 predates these fine steps.

In the VS56 Windows workspace run `target/debug/vetorim-studio examples/orbit.json`. Select the animated probe and press Space. Purple diamonds on the preview strip show first-cycle destinations of the selected autoplay track. Click a diamond to pause at its exact arrival time. J and L browse adjacent destinations. Space returns to the inspected destination for editing. Clicking away from a diamond seeks freely. Seeking restarts the scene and clears runtime interactions. A deadline hides arrivals at or beyond the end of the round. Overlapping markers favor the nearest center, then the earlier destination. In the P44 Windows kit run `./vetorim-studio examples/orbit.json`.

In the VS55 Windows workspace build, open Tidepost and press Space. Drag the gold marker or click the strip under the preview status. Each seek restarts the simulation and pauses at the chosen time. This resets clicks, counters and other runtime changes. Press F to continue or Space to return to editing. A game deadline sets the range first, then the selected animated layer's period, then the longest period. The right edge reaches the deadline or the last millisecond before a loop repeats. Static scenes without a deadline have no strip. The strip is included in the P44 Windows kit.

Install Rust with Cargo and the MSVC build tools on Windows x64. Open PowerShell in the project root and run the following commands.

```powershell
cargo build --locked --workspace
.\Studio.cmd
```

Studio opens **Lake** in edit mode. Press **Space** to preview the animation, then click the sail to pause or resume the sun. Press **Space** again to return to editing.

To start with an empty stage, run `.\Studio.cmd --new` or press **Ctrl+N** in edit mode. On Windows choose **File → New project**. Press V for a star, A for motion and Space to preview. Click the star to pause it. Return to editing with Space and press S to save a fresh JSON file. Recover an interrupted blank session with `.\Studio.cmd --recover --new` from the launch directory. After reopening saved JSON, use that file path for recovery.

To play a game immediately after building, run `.\Fireflies.cmd`. To play Lake without opening Studio, run `.\Player.cmd`. The launchers reuse existing debug executables. Rebuild after changing the Rust source. Python is optional for running the applications.

## Native source checks

See [START.md](START.md) for testing an extracted copy on Windows, Debian, Ubuntu or macOS. Run `python -B tests/source_kit.py target/Vetorim-Desktop-P41.zip` from a built workspace with an offline Cargo cache and a fresh output name. The builder validates a temporary extraction before writing the archive and prints its SHA-256 digest. Add `--templates` on Windows with Node and GPU access to run the template and desktop replays from that extraction. No transfer or publication is performed.

## Local desktop authoring kits

Run `python -B tests/preview.py target/AuthorKit` with a populated Cargo cache to create a new local debug preview. Use a fresh destination each time. Open START.md in that folder for [the walkthrough](docs/author-kit.md). The kit includes Studio, CLI, Player, 20 standalone launchers, 20 SVG images and an offline gallery at index.html with 13 playable projects, offline retrieval examples and a language guide. Rush, Pace, Skiff, Fleet, Trio, Crosswind and Tandem use editable scenes. The 13 scripted projects include editable .vproj folders, separate controllers and offline web pages. These are Airmail, Boarding, Bonus, Capacity, Controls, Dispatch, Flight, Hold, Scoreboard, Starlock, Sunvault, Tickets and Tidepost. The Python script exercises all 20 projects without opening windows. Add `--graphics` to check stage colors using the copied launchers. See [desktop verification](docs/platforms.md). This is a local development build.

On macOS, the experimental [command-line kit](docs/author-kit-macos.md) supports testing recipes, logical replays and SVG output without a window. The VS135 source passed 402 native Rust tests, 268 replay assertions, Metal pixel checks and hidden AppKit windows for Player and Studio on Apple Silicon. Use --graphics with the Mac kit builder to test all 20 launchers and both bitmap captures. On an Apple M1, the VS138 Metal kit passed all 20 launchers and both captures. The maintainer confirmed mouse and keyboard input and window closure in the Controls Player. Visible Studio interaction remains unverified. See the [build instructions](docs/platforms.md).

On x86-64 Debian or Ubuntu with the native GNU toolchain and cached dependencies, try `python3 -B tests/preview.py target/LinuxKit`. See [the experimental Linux guide](docs/author-kit-linux.md). VS132 passed 402 native Rust tests and 268 replay assertions on Ubuntu 26.04 x86-64. Linux kit and graphics checks remain pending.

## Inspect a scene without running it

Run `cargo run --locked -q -p vetorim-cli -- inspect examples/balloon.json` or use the matching .vplay file. The CLI prints one JSON report with the layer order, local and stage coordinates at rest, motion, actions and key bindings. Use this read-only report to choose IDs for a recipe or compare a freshly compiled export with its source. See the [report fields](docs/rag/guide.md#inspect--inspect-layers-world-coordinates-and-actions-as-json).

## Capture the final frame

For a static vector image, run `vetorim-player --svg Pace.vplay examples/pace.replay Pace.svg` from a newly built authoring kit. On Windows prefix the executable with `.\` and add `.exe`. On Linux use `./vetorim-player`. Choose a new .svg file. The image contains only the final stage, without scripts, controls or editable layers. A logical replay needs no GPU. Pixel assertions still require wgpu. The replay must pass at least one assertion and complete successfully before the file is created.

From a Windows authoring kit, open PowerShell and run `.\vetorim-player.exe --capture Rush.vplay examples\rush-frame.replay Rush.bmp`. This saves a 900 × 540 stage image after the gold target disappears. Choose a new filename on each run. A working wgpu adapter is required. See [the Rush script](examples/rush-frame.replay) and [the Rewind script](examples/rewind-frame.replay).

## Explore the examples

| Project | Try it in Studio | What to look for |
| --- | --- | --- |
| [Fireflies](examples/fireflies.json) | `.\Studio.cmd examples\fireflies.json` | Collect moving targets and race the clock. |
| [Orbit](examples/orbit.json) | `.\Studio.cmd examples\orbit.json` | Follow a multi-point path and pause the probe while its lens keeps moving. |
| [Balloon](examples/balloon.json) | `.\Studio.cmd examples\balloon.json` | Control the balloon and basket independently. |
| [Ball](examples/ball.json) | `.\Studio.cmd examples\ball.json` | Pause the ball or reset it with a separate button. |

## Check keyboard access

Press **Shift+T** in Studio edit mode or run `vetorim-cli inspect` on a source or export. For games, the report includes `collection_controls`. Trio can be won with the arrow keys alone. Rush requires at least five clicks because only one of six targets has a key. This count assumes perfect play. Check that the targets are visible and reachable within the time limit.

In [Tandem](examples/tandem.recipe), two balloons follow opposite routes. Start with [Balloon](examples/balloon.json). Left toggles the red balloon and Right toggles the blue one. Click a panel to toggle its balloon. Red passes in front at the crossing. The [replay](examples/tandem.replay) tests separate controls and the overlapping hit.

In edit mode press **Shift+W** to assign free arrows. Studio chooses targets by their starting positions, including parent offsets. It uses as many arrows as possible and keeps existing bindings. Press Ctrl+Z once to undo the assignment. To bind a specific layer manually use W. The [Crosswind recipe](examples/crosswind.recipe) uses `auto-keys` after placing four moving gems. Start with `examples/empty.json` and verify the export with [crosswind.replay](examples/crosswind.replay).

## Choose two stars in Trio

In [Trio](examples/trio.recipe), collect any two stars in three seconds. Click them or use Left, Up and Right. The third star stays visible after victory. Press R to restart and try a different pair.

```powershell
.\target\debug\vetorim-studio.exe --edit examples\empty.json examples\trio.recipe trio.json
.\target\debug\vetorim-cli.exe build trio.json trio.vplay
.\target\debug\vetorim-player.exe trio.vplay
```

Use `goal 2` after adding at least two collectibles. The optional JSON field `collection_goal` stays fixed when new targets are added. Use `goal all` to restore the default before reducing the target count below a fixed goal. The [replay](examples/trio.replay) uses `score 2 2` for a win. The CLI reports three available collectibles and a goal of two. Older readers reject the new field.

## Race the clock in Rush

In a current workspace build, minimizing the Windows Player or Studio freezes its playback clock. Restoring the window preserves manual pause. Switching focus while the stage stays visible leaves time running. Experimental Linux follows X11 unmap and map notifications. The P20 kit predates this change.

In [Rush](examples/rush.recipe) you have six seconds to click six moving targets. The right arrow can collect the pink square. R restarts and Space pauses the Player. From the project root after building on Windows, choose new output paths.

```powershell
.\target\debug\vetorim-studio.exe --edit examples\empty.json examples\rush.recipe rush.json
.\target\debug\vetorim-cli.exe build rush.json rush.vplay
.\target\debug\vetorim-player.exe rush.vplay
```

The [replay](examples/rush.replay) checks timeout and a win with one millisecond left. In a recipe set `limit 6000` after adding a collectible. Use `limit off` before removing the last target. The optional JSON field is `time_limit_ms` at the scene root. Timed games require the updated Player.

## Play Compass with the arrow keys

Start with the [Compass recipe](examples/compass.recipe). After building the workspace on Windows, use fresh output names.

```powershell
.\target\debug\vetorim-studio.exe --edit examples\empty.json examples\compass.recipe compass.json
.\target\debug\vetorim-cli.exe build compass.json compass.vplay
.\target\debug\vetorim-player.exe compass.vplay
```

Collect west, north, east and south with Left, Up, Right and Down. You can also click the moving targets. Space pauses the Player and R starts another round. Run the [replay](examples/compass.replay) to verify both control methods. Use the current Player for scenes with keyboard bindings.

## Play Fireflies

Run **Fireflies.cmd** or `.\Player.cmd examples\fireflies.vplay`. Click the six moving golden lights above the lake. Each one disappears and awards a point. Collect them all as quickly as possible. Victory freezes the clock. Press **R** to restart or **Space** to pause playback and clicks in Player.

Open `.\Studio.cmd examples\fireflies.json` to edit the game. Create a shape, press **G** to make it collectible, then **A** to add motion. Right-drag to set its destination. In preview, R restarts the round and Space returns to editing. Save with S and export with E. The score is never written into the project.

## Draw and animate a sailboat

Apply [Rewind](examples/rewind.recipe) to `examples/empty.json`. Click the gold diamond or press Left to reverse the shuttle at its current position. Click the shuttle to pause or resume. Press Up to reset and play forward. Verify with the [Rewind replay](examples/rewind.replay).

Apply [Pace](examples/pace.recipe) to `examples/empty.json`. The orange circle accelerates and slows down. The turquoise diamond moves at a constant speed on each leg. Both take two seconds to reach the right end. Click either object to pause it independently. Down toggles the diamond. See the [position replay](examples/pace.replay) and [pixel checks](examples/pace-pixels.replay).

Apply [Beacon](examples/beacon.recipe) to `examples/empty.json`. Click the gold star to pause and the turquoise tip below it to resume. The [interaction replay](examples/beacon.replay) clicks through the star’s bottom notch. The [pixel replay](examples/beacon-pixels.replay) checks both shapes before and after movement.

Apply [Skiff](examples/skiff.recipe) to `examples/empty.json`. The hull is a 196 × 42 ellipse, the mast is a 6 × 180 rectangle and the sail is a 152 × 142 triangle. Click the sail or press Right during playback to pause or resume the crossing. Use the [position replay](examples/skiff.replay) and optional [pixel replay](examples/skiff-pixels.replay) on the export.

In a recipe, use `size 196 42` on the selected layer before specifying a destination. Width and height are whole pixels from 1 through 10000. The top left stays fixed, so the center changes. Existing motion offsets and child positions remain unchanged.

## Animate a group

Open `.\Studio.cmd examples\orbit.json` and select the yellow rim of the probe. The dotted guide shows the path including its automatic return. Press **J** to select the second of three destinations and right-drag its gold handle to change the route. Use **Motion → Next destination** or **L** to cycle forward. Press K and right-drag to add a stop. Press Space to preview. Click the lens to pause the probe while the lens keeps moving. By default the full period is split evenly across all legs. Up to 16 destinations are supported. Use the updated Player for multi-point projects.

Open `.\Studio.cmd examples\balloon.json`. Press Space and click the center stripe. The envelope stops while the attached basket keeps bobbing. Click its badge to toggle the basket’s own clock. Restart with R.

To make a second boat, apply [fleet.recipe](examples/fleet.recipe) to the JSON created by [skiff.recipe](examples/skiff.recipe). Export and run [fleet.replay](examples/fleet.replay). Click the mint sail to pause its boat independently. Right controls the original.

In edit mode select a child, press **P**, then click its new parent. Press **Esc** to cancel the choice or **U** to detach a selected child. The editor preserves the original stage position when linking. Dragging a parent moves its descendants. Move the child to change its local position. Global layer order still determines which shape receives a click. Duplicate copies one selected shape and its parent link, not its descendants. Detach children before deleting their parent.

## Make your first animation

1. Open Studio and press **Space**. Click the sail to pause the sun. Click again to resume.
2. Return to editing with Space. Press **2** and drag the new ellipse to the left of the sun.
3. Press **C** to change color and **A** to add vertical motion. Preview and click the ellipse.
4. Press **S** to save editable JSON and **E** to export a Player scene. Each creates a new numbered file in the working directory. The two extensions use independent counters. Check the status bar for the path.

## Connect a button to an animation

Open Ball in Studio and select the orange rectangle. Press **0** to clear its reset action, then **6** and click the ball. In preview, clicking the rectangle now pauses the ball. Click the ball itself to resume. Press **Esc** before selecting a target to cancel a pending assignment.

### Control two animations with one click

Open `.\Studio.cmd examples\duet.json` and press Space. The blue button pauses both circles. The yellow button restarts them together. Its source uses `"on_click":"reset coral; reset mint; play coral; play mint"`. Compose actions in Studio or edit the [source JSON](examples/duet.json). Use up to 16 motion commands. The Player executes them in order before advancing time. Collection remains a standalone action. Use the updated Player for multi-action exports.

To make a restart button, open Ball in edit mode, select the orange rectangle and press **Shift+5**. Click the ball. The button now runs reset followed by play. Press Space and click the rectangle to see the ball restart immediately. Use Ctrl+Z in edit mode to undo just the last addition.

## Studio controls

On Windows, use **File**, **Edit**, **Shape**, **Motion**, **Action** and **Playback** above the stage. Commands with an ellipsis wait for a target click or a right-drag. Press Esc to cancel before choosing the target. Opening a native menu suspends the preview clock until the menu closes. Editing commands are ignored during preview. Choose **Playback → Preview or edit** to return to the editor. The standalone Player has no authoring menus.

Use the number row for keyboard shortcuts. Select a shape before changing its properties.

| Studio control | Effect |
| --- | --- |
| F2 | Rename the selected layer and update scene references in Windows Studio. |
| Shift+left click | Cycle through overlapping shapes at the pointer in edit mode. Hold the mouse button and drag to move the reached layer. |
| Click and drag | Select and move the topmost object. |
| Shift+P, Shift+C, Shift+N | Select the parent, frontmost direct child or next sibling in Tab order. Top-level layers are siblings. |
| Tab, Shift+Tab | Cycle through all layers, including covered and offstage shapes. Tab starts at the front and moves toward the back. Shift+Tab reverses the order. |
| Home | Center the selected shape on stage, including covered or offstage layers. |
| Ctrl+Shift+arrow | Align the selected layer's box to the corresponding stage edge. The other coordinate stays fixed. Windows also offers these commands under Edit. |
| Shift+arrow | Move the selected layer by one pixel. Unmodified Left and Right still adjust timing. |
| X, V | Add a diamond or a five-point star. |
| 1, 2, 3 | Add a rectangle, ellipse or triangle. |
| Ctrl+Left, Ctrl+Right | Decrease or increase width by ten pixels. |
| Ctrl+Up, Ctrl+Down | Decrease or increase height by ten pixels. |
| + and - on the number row | Adjust both dimensions. |
| Shift+D | Duplicate the selection and all descendants in front. Drag the selected copy to reposition the group. Undo once to remove the duplication before further edits. |
| Shift+Page Up, Shift+Page Down | Bring the selected layer and its descendants to the front or send them to the back. Undo once to restore the previous order. |
| D, Page Up, Page Down | Duplicate, move forward one layer or move backward one layer. |
| I, O | In edit mode choose the selected fill or stage background. Windows opens a color dialog. Experimental Linux accepts six hex digits, Enter to apply or Esc to cancel. |
| H | Cycle the stage background, even with no selection. Undo restores custom colors. |
| C, Delete | Cycle colors or delete the selection. Deletion cannot break another action. |
| Q, Shift+Q | Bind or append reverse. Click an animated target to choose it. |
| 4, 5, 6, 7 | Choose toggle, play, pause or reset, respectively. Then click an animated target. |
| Shift+4, Shift+5, Shift+6, Shift+7 | Append toggle, play, pause or reset to an existing motion program. Click the animated target. Esc cancels. |
| 0 | Clear the entire click program. Undo restores all its actions. |
| P, U | Choose a parent with the next click or detach the selected child. |
| Ctrl+N | Start an empty project. Save changes and exit preview first. |
| Shift+V | Export a paused or finished stage as a new static SVG. Windows opens a file dialog. Experimental Linux picks the first free frame-N.svg in the working directory. |
| Ctrl+B | Save the paused or finished preview as a new BMP. Windows opens a file dialog. Experimental Linux picks the first free frame-N.bmp in the working directory. Requires a wgpu adapter. |
| Ctrl+O | Open a JSON source. Windows uses a dialog. Experimental Linux lists files in the launch directory. Use arrows, Enter or Esc. Leave preview and save changes first. |
| Shift+S, Shift+E | Choose a new name and folder for editable JSON or compiled Player output on Windows. |
| S, E | Save editable JSON or export a compiled `.vplay` file. |
| T | Cycle the collection time limit through 5, 10, 30 and 60 seconds, then off. A custom limit switches off first. |
| Shift+W | Assign free arrows to collectibles in one edit. Existing bindings stay in place. |
| W | Cycle the selected action through available arrow keys and then clear its binding. In preview an arrow runs that action. |
| Shift+T | Inspect the goal, deadline, collection keys and minimum number of clicks in edit mode. |
| Ctrl+G | Restore the requirement to collect all targets, including future additions. |
| Shift+G | Cycle the victory goal from all targets through each fixed count and back to all. |
| G | Add or remove collection. Other actions are protected. Use G before A on a new target. |
| M | Switch the selected motion between smooth and linear interpolation. |
| A | Add a round trip and, if no action exists, a self-toggle. On animated objects, toggle autoplay. |
| 8, 9 | Decrease or increase the relative duration of the leg leading to the selected destination. |
| Shift+8, Shift+9 | Decrease or increase the return leg weight. |
| J, L | Select the previous or next destination. During Shift+B inspection, browse paused destinations. Space returns to editing the inspected point. The gold handle marks the current destination. Centering or nudging the layer keeps that destination selected. Esc returns to the last one. |
| Right-drag, ← and → | Move the chosen destination of the animated object's center. The last destination is active by default. Adjust the full period by 100 ms. |
| K, then right-drag | Append a destination to the selected animation. Esc cancels before the drag. |
| Shift+K | Right-drag to insert a destination before the selected one. Esc cancels before placement. K still appends. |
| Shift+J, Shift+L | Move the selected destination one place earlier or later with its incoming weight. |
| Shift+Backspace | Remove the selected destination and its incoming weight. Keep at least one destination. |
| Backspace | Remove the last extra destination. The first destination stays. |
| Space | Switch between edit and preview. Each switch resets playback. |
| Shift+B | In edit mode select an autoplay layer and use J or L to choose a destination. Open a paused preview at its arrival time, rounded to the nearest millisecond. The last destination is the default. |
| B | In preview, choose Playback → Inspect from start to reset the scene and pause at zero. R resets and plays. |
| Ctrl+0 through Ctrl+9 | Restart Studio preview at 0–90% of the round duration or the selected motion cycle and pause. With no selected motion, use the longest cycle. Previous actions and scores reset. |
| F / N | In Studio preview, pause or resume with F. N advances 100 ms and stays paused unless the round ends first. Scene clicks are ignored while paused. |
| Ctrl+Z, Ctrl+Y | Undo and redo up to 50 edits. One drag counts as a single edit. |

To vary speed in Orbit, select the probe, press **J** to choose the second destination, then **9** once and **Shift+9** once. The four legs now have weights 1, 2, 1 and 2. Their durations are 800, 1600, 800 and 1600 ms. The full loop remains 4800 ms. Press Space, then B and tap N eight times. The probe should reach its first destination at exactly 800 ms. Left and Right change that total while retaining the proportions. Each weight ranges from 1 to 100. Use a matching Player for exports with custom timing.

For overlapping objects, choose **Edit → Select next layer** or **Select previous layer**. The status bar shows the layer number (1 is the back), total layer count, stage position and object ID. Offstage means the bounding box is entirely outside the stage. Cycling wraps without changing drawing order or undo history. A new pointer click still selects the topmost hit. To recover a lost object, cycle to its ID, then choose **Edit → Center on stage**. Shift+arrow moves it without changing the layer order. Children follow their parent. Moves that would exceed the local coordinate range are rejected.

Use **File → Save source as...** or **Export as...** to choose a new path. Omit the extension to append .json or .vplay automatically. Existing files are protected. Use a new name for each revision. Named copies leave S and E writing numbered drafts in the working directory. Reopen the saved JSON to start a new session under its recovery key.

An asterisk indicates changes since the last source save. Closing an edited project asks whether to discard. Choose No to return and save with S. Exporting does not mark the source as saved. To reopen files, drag the JSON onto Studio.cmd or a .vplay onto Player.cmd.

## Recover after interruption

Studio snapshots the first unsaved change and checks for changed content at intervals of at least two seconds. It keeps up to two snapshots per active session. Saving, undoing to the saved state or closing normally ends the current recovery session.

Run `.\Studio.cmd --recover examples\ball.json` with the original path spelling and working directory. For the built-in demo, use `.\Studio.cmd --recover`. Recovery is explicit. Studio checks interrupted sessions for the newest valid snapshot of this project. Save the recovered document with S to create a new JSON file. Earlier interrupted sessions remain available for retry. A crash can lose the most recent changes. Recovery requires writable local storage. Keep `.vetorim-recovery` private.

## Command line

```powershell
.\Studio.cmd examples\empty.json
.\target\debug\vetorim-cli.exe check examples\ball.json
.\target\debug\vetorim-cli.exe build examples\ball.json ball.vplay
.\Player.cmd ball.vplay
```

Build refuses to overwrite existing files. A .vplay is JSON with compiled instructions and needs Player to run. The embedded Player demo uses examples/lake.vplay. When updating a bundled scene, compile to a fresh path and compare behavior before replacing the example export. Existing saved projects keep their own IDs. Use the example filenames from the same revision as the applications.

## Create a project without opening a window

Run these commands after the workspace build. They create a game from an empty scene, reopen it to change one color, compile it and play through a round in simulated time. Choose fresh output names on subsequent runs.

```powershell
.\target\debug\vetorim-studio.exe --edit examples\empty.json examples\catch.recipe draft-catch.json
.\target\debug\vetorim-studio.exe --edit draft-catch.json examples\recolor.recipe draft-edited.json
.\target\debug\vetorim-cli.exe build draft-edited.json catch.vplay
.\target\debug\vetorim-player.exe --replay catch.vplay examples\catch.replay
```

Expect five assertions. Open the edited project with `.\Studio.cmd draft-edited.json` or play it with `.\Player.cmd catch.vplay`. To build an interactive animation, substitute [signal.recipe](examples/signal.recipe) and [signal.replay](examples/signal.replay) and choose new output names. See the [recipe reference](docs/rag/guide.md). Edits use the same controls as Studio. An invalid command stops the recipe before saving. The output must be a new file ending in `.json`.

## Connect layers by ID

The [Relay recipe](examples/relay.recipe) starts from an empty scene. It uses `parent-id carrier` to attach a circle to a rectangle without changing the circle's stage position. A separate triangle uses `bind-id reset carrier` and `then-id play carrier` to restart motion. Click the moving circle to pause its parent. Click the triangle again to restart. Check the result with [Relay replay](examples/relay.replay).

These commands resolve an exact, case-sensitive ID even if a layer is covered or offstage. Runtime clicks still use the visible scene.

## Rename a layer

In a current Windows build, select a layer in edit mode and press F2 or choose Edit → Rename layer. Confirm the new ID with Rename. Esc cancels. Ctrl+Z undoes the change and all reference updates together. The P20 kit predates this dialog.

Use `select-id probe` and then `rename satellite` on separate recipe lines. Studio updates parent links and click instructions across the scene. Choose a unique, case-sensitive ID with 1–64 ASCII letters, digits or underscores. Update external replay commands separately. See [Rename](examples/rename.recipe) applied to [Orbit](examples/orbit.json) and its [matching replay](examples/rename.replay).

## Start an animation on click

The [Launch recipe](examples/launch.recipe) starts from an empty stage. It sets `period 2500` for a full loop and `autoplay off` so the beacon waits for a click. The weights 1, 2, 1 and 1 give the four legs 500, 1000, 500 and 500 ms. Use a new output path for each run.

```powershell
.\target\debug\vetorim-studio.exe --edit examples\empty.json examples\launch.recipe launch.json
.\target\debug\vetorim-cli.exe build launch.json launch.vplay
.\target\debug\vetorim-player.exe --replay launch.vplay examples\launch.replay
.\target\debug\vetorim-player.exe launch.vplay
```

Click the mint circle to start. Click it again to pause or resume. Press R to reset and wait for another click. The [replay](examples/launch.replay) checks eight positions. On an animated selection, `period` accepts whole milliseconds from 100 through 3600000. Use `autoplay on` to start immediately. Changing autoplay preserves the click program.

## macOS, Debian and Ubuntu

Native testing on macOS (Apple Silicon and Intel), Debian and Ubuntu is a project priority. Experimental Linux Studio and Player windows for X11 or XWayland and Vulkan passed cross-compilation. Linux Studio uses keyboard and mouse controls. Press S and E for numbered drafts and exports. If prompted on close, Esc returns to editing and Shift+F12 discards unsaved work. Native menus and file and color dialogs are Windows-only. Native graphics checks are pending. See [Linux checks](docs/platforms.md). Studio recipes, the CLI and headless Player can be tested independently of a window system. With Rust, a native linker and Python 3 installed, run the following command from the repository root.

```sh
python3 -B tests/desktop.py
```

See the [desktop test matrix](docs/platforms.md) for evidence, limitations, replay syntax and the remaining native checks.

## Development and verification

For an unattended Chrome and Edge test on Windows, see [browser verification](docs/vetorim-script.md#verify-edited-exports-in-a-browser). Double-click VerifyBrowsers.cmd for a local run. Status.cmd shows progress.

See [Studio architecture](docs/studio-architecture.md) for the proposed workspaces. After building, run `python -B tests/documentation.py --bin-dir target/debug` to check documentation links and the Rush and Mixer walkthroughs.

This Rust 2024 workspace was tested with Rust 1.99.1 on Windows x64 MSVC. Studio and Player prefer wgpu for the 900 × 540 Windows stage. Lyon tessellates the shapes. Changed stages are copied back to a GDI buffer for editor overlays and window presentation. Paused or unchanged stages reuse the last image while editor controls continue to update. This transfer can affect performance. The console reports the selected adapter or fallback. For a GDI-only session, set `$env:VETORIM_RENDERER = "gdi"` in PowerShell before launching. Set `$env:VETORIM_RENDERER = "auto"` to restore automatic selection. Run `python -B tests/graphics.py` for optional native graphics checks on Windows. On Linux use `python3 -B tests/graphics.py` with X11 or XWayland. See [graphics checks](docs/platforms.md) for details. The timeline supports relative durations. WebAssembly playback is planned. See the [architecture](docs/architecture.md) and [development log](docs/development.md).

After the initial build, run `python -B tests/validate.py` with Python 3.9 or later, rustfmt, Clippy and cached dependencies. This runs the following checks offline.

```powershell
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo build --locked --workspace
cargo test --locked --workspace --lib --bins --tests
python -B tests/verify.py
python -B tests/retrieval.py
```

Use `cargo test -p vetorim-studio` for focused iteration. **Status.cmd** displays the log, recent writes and separate results for workspace checks, the source ZIP, native checks and the authoring kit every five seconds. The first line after the title lists confirmed local workers using live locks. The journal separately records the next task and whether a maintainer response is needed. An idle worker list can coincide with editing or review. Check the current project chat for agent activity. The panel does not start agents or read chat activity.

For an offline [native verification report](docs/platforms.md#native-verification-report), run `python -B tests/native.py --graphics target/windows-run.json` on Windows. Use a new output name. The report separates replay results from graphics checks and leaves visible interaction unverified.

## Make a portable Windows folder

After building the workspace, run the following command in PowerShell from the project root. Use a new folder name each time.

```powershell
.\target\debug\vetorim-player.exe --bundle examples\fireflies.vplay target\Fireflies
```

Open `target\Fireflies` and double-click **Play.exe**. Keep its name and the adjacent **project.vplay** together when copying the folder. The executable is a copy of the Player used to create it. It needs a compatible Windows environment. This local preview creates no installer and does not publish anything. If a write fails, treat the folder as incomplete and retry with a new name.

To test playback from the project root without a window, run `.\target\Fireflies\Play.exe --replay examples\fireflies.replay`. Expect 14 passing assertions. An explicit scene argument overrides the neighboring project. The standard `vetorim-player.exe` still opens Lake when started without arguments.

## Make an experimental Linux folder

After building on Linux, run these commands from the project root with a new output folder.

```sh
./target/debug/vetorim-player --bundle examples/orbit.vplay target/Orbit
./target/Orbit/Play --replay examples/orbit.replay
./target/Orbit/Play
```

Keep `Play` and `project.vplay` together. Preserve the executable bit and the exact names. The launcher needs a compatible Linux system. Visible playback additionally requires X11 or XWayland and Vulkan. This path is cross-checked only. Run `python3 -B tests/bundle.py` on Linux after a native debug build to verify both relocation and explicit scene overrides.

## Verify a standalone project

Use the Player executable from the same build as the compiler. In a new folder, place `vetorim-player.exe` from `target\debug` beside the exported scene and run `.\vetorim-player.exe catch.vplay`. A replay file is optional for interactive use. The Studio source JSON and CLI are unnecessary for playback. Keep the editable project separately.

For an offline rebuild with fresh artifacts, run `python -B tests/clean.py` after the first successful workspace build. See [desktop verification](docs/platforms.md) for prerequisites and limitations.

## Check rendered frames

On Windows run `.\target\debug\vetorim-player.exe --replay examples\orbit.vplay examples\orbit-pixels.replay` after building. The Player checks ten pixels as the probe moves, pauses and restarts. See [desktop verification](docs/platforms.md) for the Fireflies game and the adapter requirements.

## Exact colors

Select a shape and press **I** to choose its fill. Press **O** to choose the background with or without a selection. The Windows color picker starts at the current RGB value. Confirm to apply one change or cancel to keep the current color. Custom swatches in the dialog are temporary.

Use **Shape → Cycle background** or **H** for the stage and **C** for the selected shape. For an exact palette, [Dusk](examples/dusk.recipe) uses `background 21193F` and `fill FFB463`. Give each command six hexadecimal digits. In a recipe, `#` starts a comment. Studio adds the prefix when saving JSON.

```powershell
.\target\debug\vetorim-studio.exe --edit examples\empty.json examples\dusk.recipe dusk.json
.\target\debug\vetorim-cli.exe build dusk.json dusk.vplay
.\target\debug\vetorim-player.exe --replay dusk.vplay examples\dusk-pixels.replay
```

The pixel check requires a working wgpu backend. Windows is verified. The [Linux Vulkan path](docs/platforms.md) has been cross-checked but still needs native validation. Use fresh output paths.

## AI-assisted authoring

The [scene reference](docs/rag/guide.md) supplies the retrieval passages. The [JSONL corpus](docs/rag/vetorim-v1.jsonl) contains one record per topic or small example with id, version, source, title and text. Filter by version and retain the source when indexing. The included lexical search uses the Python standard library. Search for a command such as `front-tree` or a shortcut such as `Shift+V` to prioritize exact matches. Ties use weighted word matches and then corpus order. Search returns up to three records. It does not require an embedding service or training.

```powershell
python docs/rag/search.py "how to animate and pause on click"
python docs/rag/search.py --json "overlapping balloons"
python docs/rag/search.py --jsonl docs/rag/vetorim-v1.jsonl
```

To search for a command option, use `python -B docs/rag/search.py --json -- --project`. The extra `--` marks the end of search options.

The second command prints a JSON array of up to three ranked records. An unmatched query returns `[]`. Decode piped search and status output as UTF-8. The third command regenerates the entire corpus. Search for Tandem, Rewind, Pace, Beacon, Skiff, Fleet, Rush, Trio, Compass, Crosswind, Catch, Signal, Launch, Relay, Tempo, Flyby, Reroute, Detour or Rename to retrieve a tested workflow. Each workflow names its base JSON and includes both an editable recipe and a Player replay. Save the blocks as separate UTF-8 files. The four scripted workflows include a VS41 command sequence for editable.vproj. The verifier reopens each project in a different directory and compares the bytecode and web files with direct exports. Search for Starlock, Tidepost, Controls or Scoreboard to retrieve a complete scripted workflow including the VTS controller and web export instructions. For Starlock, apply the setup block as a separate Studio recipe first to stay within the 512-command limit. Run `python -B tests/retrieval.py` to verify all 23 workflows directly from the JSONL corpus offline. The runner uses a temporary directory and the local Cargo cache.

Try this prompt with a coding agent.

> Read the Vetorim v1 sections on shapes, motion and clicks. Make a circle travel across the stage and add a button that pauses it. Save a new JSON file, validate it with vetorim-cli check and compile a fresh .vplay. Report the output paths, expected behavior and checks performed.

Read [AGENTS.md](AGENTS.md) before contributing. All repository content, including comments and project records, uses English.

## Outpost scene switching

Run `vetorim-studio examples/outpost.json --script examples/outpost.vts` and press Space. Switch landscapes with Left and Right. Watch the moon resume its motion when you return. The [controller](examples/outpost.vts) keeps the navigation buttons outside both [scene groups](docs/vetorim-script.md#switching-scenes-with-scenegroup).

## Switchboard labels

Run `vetorim-studio examples/switchboard.json --script examples/switchboard.vts` and press Space. Right switches the power display on and Left switches it off. Click the amber power glyph or the green status lettering to do the same. See [Label](docs/vetorim-script.md#label) for supported characters.

## Overlay settings

Run `vetorim-studio examples/overlays.json --script examples/overlays.vts` and press Space. Toggle Grid and Guides with Left and Right or click their boxes. Down locks or unlocks Grid. See [CheckBox](docs/vetorim-script.md#checkbox) for the reusable script pattern.

## Radio presets

Run `vetorim-studio examples/presets.json --script examples/presets.vts` and press Space. Left and Right choose the pace. Up and Down choose the sky. Click Lock Fast to disable the Fast option. See [RadioButton](docs/vetorim-script.md#radiobutton) for grouping and selection.

## Weather Desk

Run `vetorim-studio examples/weatherdesk.json --script examples/weatherdesk.vts` and press Space. Open Theme or Wind and click an option. Try Left followed by Up for Ice and Right followed by Down for High. See [ComboBox](docs/vetorim-script.md#combobox) for the drawing hierarchy and handlers.

## Mixer sliders

Run `vetorim-studio examples/mixer.json --script examples/mixer.vts` and press Space. Click or drag either track. Left locks or unlocks Speed and Right sets Speed to 25 percent. See [Slider](docs/vetorim-script.md#slider) for typed values and drag behavior.

## Manifest text entry

Run `vetorim-studio examples/manifest.json --script examples/manifest.vts` and press Space. Click Pilot, type R S with a space and press Enter. Enter a crew code and watch the confirmation count. See [TextInput](docs/vetorim-script.md#textinput) for editing and submission.

## Lagoon pixel art

Run `vetorim-studio examples/lagoon.json --script examples/lagoon.vts` and press Space. Click the sunset or press Right to move the tile out of its frame and back.

To recreate the drawing on Windows, open `examples/shore.json`, choose **Import BMP...** in Design and select `examples/lagoon.bmp`. Undo removes the entire import. The portable command is `vetorim-studio --import-bmp examples/shore.json examples/lagoon.bmp new.json`. Choose an unused output path. Save or export the result without distributing the original BMP.

## Airlock sound effect

Run `vetorim-studio examples/airlock.json --script examples/airlock.vts` and press Space. Click Vent or press Right for a short air hiss. Click Stop or press Left to cut it off. The display shows the last command. Audio output is available in the Windows desktop hosts and Web Audio export. Device playback depends on local audio and browser permissions.

Use `vetorim-studio --attach-wav examples/airlock.json vent effect.wav custom.json` with your own canonical PCM WAVE file. Choose a new drawing name. Use mono unsigned 8-bit samples at 8000 Hz, up to one second. See [Audio](docs/vetorim-script.md#audio).

## Scanline video

Run `vetorim-studio examples/scanline.json --script examples/scanline.vts` and press Space. Click the center tile or press Right to play. Click Pause or press Left to hold the current frame. Click Reset or press Down to return to the first frame and stop.

Rebuild the silent clip from three bitmaps with an unused output name.

```text
vetorim-studio --import-video examples/signal-base.json clip.json 200 examples/signal-1.bmp examples/signal-2.bmp examples/signal-3.bmp
vetorim-cli check clip.json --script examples/scanline.vts
```

The duration is in milliseconds per frame. Use 2 to 64 equal-sized 24-bit BMPs. Keep the result within 512 objects. Each horizontal color run is a rectangle. See [Video](docs/vetorim-script.md#video) for timing and format limits.
