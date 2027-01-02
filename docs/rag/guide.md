# Vetorim v1 authoring guide for agents

## start | Create a new interactive scene

Write one UTF-8 JSON source file using only the documented fields. Do not generate the compiled code field. Start from examples/empty.json. See examples/ball.json for motion, examples/lake.json for layering and examples/fireflies.json for a playable game. A minimal scene is `{"version":1,"background":"#182439","objects":[]}`. Check the result with vetorim-cli before delivery. Do not invent support for embedded JavaScript, physics, system fonts or cameras. For the supported Audio cue subset see Airlock. For single-line text see Marquee. For authored rotation and scale, see Vane.

## shape | Draw shapes, choose colors and arrange layers

On experimental Linux, press I to edit the selected fill or O to edit the stage background. Type six hexadecimal digits without #, for example 002ABF. Press Enter to apply or Esc to cancel. Backspace removes one digit or clears an overlong entry. Use the number row and the letters A through F.

A Vetorim v1 stage is 900 × 540. The top left is the origin. X increases to the right and Y increases downwards. The root contains version 1, a #RRGGBB background and an objects array ordered back to front. Each object needs a unique id of 1–64 ASCII letters, digits or underscores, a shape (rect, ellipse, triangle, diamond, star, group, a path object or a text object), pos (top left), size (width x and height y) and color in #RRGGBB. Both pos and size are integer pairs such as `{"x":10,"y":20}`. Triangles point up. The top vertex sits at the left edge plus half the width rounded down. For a triangle five units wide at x = 110 the vertex is at x = 112. Clicks on its mathematical edges count as hits. Colors are opaque. Studio and Player share the Windows stage renderer. GPU and GDI edges can differ by a pixel, so use interior coordinates for click tests. The renderer clips geometry at stage boundaries. Keep interactive areas within the stage. Use equal ellipse dimensions for a circle. Apply `size 196 42` to the selected object in a recipe. Width and height must be integers from 1 through 10000. Ctrl+Left and Ctrl+Right decrease and increase width. Ctrl+Up and Ctrl+Down decrease and increase height. Resizing fixes the top left and preserves child offsets and motion vectors. Set size before a center-based destination. See examples/skiff.recipe and examples/skiff.replay. In Studio edit mode, Shift+left click cycles from the frontmost hit to the back and wraps. If the current selection misses the pointer, start at the front. Drag with the button held to move the reached object. Clicking empty space clears the selection. During target assignment or preview the click behaves normally. In a recipe for examples/balloon.json, run `select 185 173`, `select-next 185 173` and `fill 55BBDD` on separate lines to recolor the stripe beneath the central panel. A missed recipe selection stops the edit. In Studio use Tab or Shift+Tab to select a covered layer without reordering. Home centers the selected layer. Ctrl+Shift+arrow aligns its box to a stage edge without changing the other coordinate. Reset rotation and scale first. Shift+arrow moves it by one pixel. Both commands preserve the selected motion destination. The topmost visible object under the pointer receives the click even if it has no action.

## parent | Group objects on a stage and animate nested sprites

To build Tandem, apply examples/tandem.recipe to examples/balloon.json. The blue copy starts on the right, travels toward the left and keeps its own basket animation. Left toggles red and Right toggles blue. A panel click targets the front balloon when they overlap. Check examples/tandem.replay for 13 assertions. Gallery/Tandem.svg in the kit shows the scene at 1025 ms.

Agents can request up to three ranked records as a JSON array using `python -B docs/rag/search.py --json "overlapping balloons"`. Read redirected output as UTF-8. Preserve each record’s version and source. No matches produce an empty array.

Search the local guide with `python -B docs/rag/search.py "front-tree"` to find this command. To bring a whole group to the front in Studio edit mode, select its root and press Shift+Page Up. Shift+Page Down sends the group behind every other layer. Internal stacking order stays intact. Use Page Up or Page Down alone for a single layer. In Fleet.json run `select-id hull` then `front-tree` on separate recipe lines to put the original boat in front of the mint boat. Use `back-tree` to send the selection behind the scenery. Undo once in Studio to restore the previous stacking order.

To navigate a hierarchy in Studio edit mode, press Shift+P to select the parent, Shift+C to select its frontmost direct child and Shift+N to cycle siblings from front to back. Top-level layers are siblings. In Fleet, run `select-id twin_sail`, `select-parent`, `select-child` and `select-sibling` on separate recipe lines. This visits the sail, mast, pennant and sail again. Apply examples/lilac.recipe to Fleet.json to recolor only the mint sail. Check the export with examples/fleet.replay. Missing relatives stop the recipe without writing a file. In Studio edit mode use Shift+D to duplicate the selected layer and all descendants in front. D alone copies one layer. The group copy uses a free prefix such as copy1_. In recipes use `select-id hull` then `duplicate-tree twin_` on separate lines. The new root twin_hull stays selected for `place 72 234`. Each new ID must be unique and at most 64 ASCII letters, digits or underscores. Internal actions follow the copies. External targets stay linked. Copies have no arrow bindings. Apply examples/fleet.recipe to the output of examples/skiff.recipe and verify the export with examples/fleet.replay. Use `"parent":"basket"` to position an object relative to the top left of basket. Omit parent for stage coordinates. The optional motion of a child adds to inherited movement. An object with motion acts as a simple MovieClip with its own clock. The objects array still sets the global drawing order, even if a parent appears after its child. A click uses the first action on the path from the frontmost hit to the root. A collectible must be a leaf. Reject missing parents and cycles. In examples/balloon.json click the central stripe to pause the envelope, or the badge to pause the basket’s own motion.

## motion | Animate an object and adjust speed, path and playback

Add `"motion":{"delta":{"x":440,"y":0},"period_ms":2400,"playing":true}` to an object. It travels 440 pixels to the right in 1200 ms and returns in another 1200 ms with cosine easing. Add `"easing":"linear"` inside motion for uniform speed within each leg. Omit easing or use `"smooth"` for the default. In recipes use `easing linear` or `easing smooth` after `animate`. In Studio press M on an animated selection to switch modes. Weights control durations independently of easing. See examples/pace.recipe and examples/pace.replay. The offset is relative to pos. Use a negative y to move up. Set playing to false to wait for play or toggle. Keep the full bounding box inside the stage at both ends. For more destinations add `"waypoints":[{"x":440,"y":120},{"x":0,"y":120}]` inside motion. Use at most 15 extra points. Both coordinates must be integers from -10000 through 10000. Each offset is relative to the initial position. The path goes to delta, then through the array in order and back to the start. Each leg uses cosine easing and an equal duration by default. See timing for custom weights. Repeat a point for a hold. In Studio select a destination with J or L and right-drag its gold handle. See examples/orbit.json and examples/orbit.replay. Use a Player with waypoint support.

## click | Attach a button action, pause, resume or reset

In Vetorim v1, set `"on_click":"toggle ball"` on the clickable object. The target ball must exist and have motion. The object can target itself. Use play to resume, pause to freeze, toggle to switch states and reset to return to the start and pause facing forward. Use `reverse shuttle` to change the direction of a moving track at its current position. Reversing a paused track leaves it paused. The game clock keeps counting forward. See examples/rewind.recipe and examples/rewind.replay. Use one command and one target ID per instruction. For multiple instructions, separate them with semicolons. See the program section for ordering and limits. See examples/ball.json. Click the ball to pause or resume. Click the rectangle to reset and then the ball to resume. The collect command has separate rules. In the Windows Studio Action menu, use Bind for a first action and Append for another. With the keyboard, select a button, press 4 for toggle, 5 for play, 6 for pause or 7 for reset, then click the animated target. Press Esc to cancel before choosing a target. Use 0 to clear an existing click action first.

## deadline | Create a timed collection game with a countdown

Use `"time_limit_ms":6000` at the scene root for a six-second countdown. Provide at least one collectible and an integer limit from 100 through 3600000 milliseconds. Omit the field for an untimed scene. In recipes use `limit 6000` after adding a target and `limit off` before removing the last one. In Studio use T to cycle presets. The final point must arrive before the clock reaches zero. Timeout freezes the round. R restarts. Use `remaining 1`, `timeout false` and `won true` in a replay to check a last-millisecond win. Try examples/rush.recipe from examples/empty.json and examples/rush.replay with the current Player.

## keyboard | Activate a button or game target with arrow keys

Use Shift+W in Studio edit mode or `auto-keys` on a separate recipe line after placing collectibles. Each unused arrow can control one unbound target. Existing bindings stay reserved, even for animation buttons. Studio uses as many arrows as possible, then minimizes the sum of squared distances from starting centers to the corresponding stage edge midpoints. The keys follow the objects during motion. Shift+T reports minimum clicks after assignment. Apply examples/crosswind.recipe to examples/empty.json and verify the export with examples/crosswind.replay. The desktop kit includes Crosswind.json and a standalone launcher. Use examples/crosswind-pixels.replay with a GPU or examples/crosswind-svg.replay for a static gallery image.

Give an object its own click action before assigning an arrow. In JSON use `"key":"left"` alongside `"on_click":"toggle ball"`. Use each of left, up, right and down at most once per scene. In a Studio recipe use `key left` or `key none`. In edit mode W cycles available arrows and then unbinds. Duplication and clearing the action remove the binding from the copy or cleared object. Unmodified arrows run the bound object's own program even when covered or offstage. A paused preview, a collected target or a won game ignores activation. In a replay use `press left` for one press. Use the current Player. See examples/compass.recipe with examples/empty.json and examples/compass.replay.

## collect | Create a game with targets, scoring, a timer and victory

An object with id light and `"on_click":"collect light"` awards one point. The target must be the object itself. Motion is optional. Collecting a target hides it during playback and lets the next click reach objects underneath. The clock stops when the required number is reached. By default collect every target. For a fixed collection goal use `goal 2` after creating at least two collectibles, or set `"collection_goal":2` at the JSON root. In Studio edit mode press Shift+T to show the current goal, deadline, arrow bindings and minimum clicks. Trio needs no clicks if the player uses arrows. Rush requires at least five. Ctrl+G restores the all-target rule in one edit. Shift+G cycles from all through each positive count and back to all. Omit collection_goal for all targets. An explicit null is invalid. A fixed goal stays fixed if targets are added. Use `goal all` before removing targets below the goal. In Trio collect any two of three stars in three seconds. The third remains visible and frozen. Apply examples/trio.recipe to examples/empty.json and run examples/trio.replay. In a desktop kit open Trio.json to edit the game. With a GPU use examples/trio-pixels.replay to verify the remaining star after victory. For a static snapshot use examples/trio-svg.replay with Player --svg. Use matching current tools because older readers reject this field. R restarts. Keep targets reachable and in front of the scenery. See examples/fireflies.json. In Studio, create a shape, press G to make it collectible, then A to add motion. Use a Player that supports collect. Editing or exporting never saves the running score.

## save | Choose a file name and export a scene

To create a blank project run `vetorim-studio --new` or press Ctrl+N in edit mode after saving any changes. Windows also offers File → New project. Each blank session starts with the embedded examples/empty.json. Use `vetorim-studio --recover --new` from the original working directory for interrupted blank sessions, including after saving a copy. Reopening a saved file switches recovery to its path. On experimental Linux, press Ctrl+O from a clean Studio edit session. Use the arrows to browse JSON files in the launch folder, Enter to open and Esc to cancel. The status strip shows escaped names, including Unicode code points. It lists up to 9999 regular files with non-hidden UTF-8 names fitting 72 escaped characters. It skips symbolic links and subfolders. Restart Studio if the launch folder moves. Start Studio with a source path for other locations or long names. In Windows Studio choose File → Open source or press Ctrl+O to open an editable .json project. Exit preview first. Save pending or recovered edits with S. Opening a valid scene starts fresh undo history and switches recovery to the chosen path. Cancellation and invalid scenes leave the current document in place. Use Player for .vplay files. In Windows Studio press Shift+S to save editable JSON and Shift+E to export a compiled .vplay file. Choose a fresh name for each copy. Missing extensions are added. Export does not mark source edits as saved. S and E still create numbered drafts in the working directory. Recovery stays associated with the document originally opened until you reopen the new source. For unattended output use Studio --edit and CLI build.

## recover | Restore a local draft after an interruption

On Windows, run `.\\Studio.cmd --recover examples\\ball.json` from the same working directory with the exact original project path. Omit the path for the embedded Lake demo. Studio searches .vetorim-recovery for the latest valid copy from an interrupted session. The recovered copy has unsaved changes. Press S to create a new JSON file, validate that file and then export it. Never distribute recovery files.

## replay | Test a game without a window on macOS, Linux or Windows

To record a native desktop test report from a source snapshot, run `python3 -B tests/native.py target/native-run.json` with a native compiler and cached Cargo dependencies. Use Python 3.10 or later on Linux. On Windows use `python -B tests/native.py --graphics target/windows-run.json`. Choose a fresh filename. Linux graphics require X11 or XWayland and Vulkan. On macOS, --graphics checks Metal pixels and hidden AppKit windows in an active desktop session. The default run stays headless. The N8 workspace expects 27 replays and 268 assertions including Starlock, Controls and ControlsInput. The earlier P36b ZIP contains 24 replays. Compare input fingerprints before comparing platforms. A null graphics field indicates no graphics evidence. Visible interaction requires separate verification.

Run `cargo run --locked -p vetorim-player -- --replay examples/fireflies.vplay examples/fireflies.replay` from the repository root. This example checks a six-target game through pause, victory and restart without opening a window. A replay contains one command per line. Use advance with milliseconds, click with stage x and y, space for pause, restart, score with collected and required counts, and won with true or false. For animation tests, use `position badge 174 298` to check the top left in stage coordinates after parent and local motion. Negative coordinates are valid. Missing or collected IDs fail. See examples/balloon.replay. At least one assertion is required. On Windows or an experimental Linux Vulkan build use `pixel 67 118 FFCF43` to check an interior stage pixel with wgpu. Omit the hash before the six hex digits. See examples/fireflies-pixels.replay and examples/orbit-pixels.replay. Use examples/rush-pixels.replay on a fresh Rush export to check six moving targets through collection, pause, timeout, restart and victory. Use examples/pace-pixels.replay on Pace to compare the two motion curves. These sample offscreen colors, excluding the host status bar. Use up to 64 rendered frames. Omit pixel checks for portable replays. For native build and playback checks in a source snapshot, read START.md and run tests/desktop.py. In a prebuilt authoring kit START.md covers the bundled tools instead. For explicit graphics checks run tests/graphics.py on Windows or Linux with a display. Record the adapter type. Software rendering can pass these tests. The experimental Linux Studio and Player windows require X11 or XWayland and Vulkan. Run ./target/debug/vetorim-player examples/orbit.vplay after building. Native Linux window verification is pending. The optional hidden_player_window test needs a Linux display and Vulkan. It checks the stage and a motion handle in a private pixmap without showing a window. Prefer Studio recipes for unattended Linux authoring. In experimental Linux Studio use S and E for numbered drafts and exports. At the unsaved changes prompt use Esc to continue editing. Shift+F12 discards changes. Windows dialogs and menus are unavailable on Linux. See docs/platforms.md for verified targets. A headless run does not establish graphics support.

## capture | Capture a stage frame as a BMP or SVG image

The desktop kit includes Gallery/Rush.svg, Gallery/Pace.svg and Gallery/Skiff.svg. Reproduce any sample using the corresponding .vplay file and examples/rush-svg.replay, examples/pace-svg.replay or examples/skiff-svg.replay. For a static vector image, run `vetorim-player --svg Pace.vplay examples/pace.replay Pace.svg` from a newly built authoring kit. On Windows prefix the executable with `.\` and add `.exe`. On Linux use `./vetorim-player`. Choose a new .svg file. The image contains only the final stage, without scripts, controls or editable layers. A logical replay needs no GPU. Pixel assertions still require wgpu. The replay must pass at least one assertion and complete successfully before the file is created.

For vector output in Studio, pause preview with F or inspect a motion stop with Shift+B from edit mode. Press Shift+V or choose File → Export frame as SVG on Windows and choose a new .svg file. Experimental Linux selects the first unused frame-N.svg (1 through 9999) in the launch directory. Finished games also allow export. The static image includes visible stage shapes and background only. This export needs no GPU readback. Plain V adds a star in edit mode. On experimental Linux, pause Studio preview with F or finish a game. Press Ctrl+B to save the stage through Vulkan to the first free frame-N.bmp in the launch directory (1 through 9999). Existing files are preserved. Native Linux testing is pending. In Windows Studio enter preview with Space. Pause with F or inspect from zero with B. Each N advances 100 ms. Press Ctrl+B or choose File → Save paused or final frame. A finished game also permits capture. Choose a new .bmp path. This renders the scene through wgpu without guides. Capture leaves the scene, score, time and editing history intact. Save editable JSON separately. A working adapter is required even when the window uses GDI.

On Windows or experimental Linux with a working wgpu adapter, run `vetorim-player --capture Rush.vplay examples/rush-frame.replay Rush.bmp` from the authoring kit. The replay must pass at least one assertion and finish successfully. Capture uses the final stage state after all commands. Only the command line supplies the output path. Use a new .bmp filename each time. The 900 × 540 image excludes editor guides and window text. The final frame shares the 64-frame replay budget. For another example apply examples/rewind.recipe to examples/empty.json, compile the resulting JSON and use examples/rewind-frame.replay. The ordinary --replay command writes no images.

## inspect | Inspect layers, world coordinates and actions as JSON

For games, collection_controls reports required, arrows in layer order and minimum_pointer_collections. Only direct arrow bindings to collectible objects count. Subtract their count from the required score, with a minimum of zero. This does not check visibility or time to reach targets. The optional collection_goal in an inspection report is the fixed number required for victory. counts.collectibles always counts all available targets. Run `vetorim-cli inspect examples/balloon.json` or `vetorim-cli inspect examples/balloon.vplay`. The command checks the file without playing or modifying it. Read stdout as one JSON document only on exit code 0. Errors go to stderr. Report version 1 contains report_version, scene_version, background, time_limit_ms, counts and layers. The counts object gives layers, animated layers (animated), collectibles and instructions. Each layer has a zero-based index in back-to-front order, id, parent, local_pos, world_pos, size, shape, color, motion, key and actions. Both positions describe the top left at rest. Motion includes delta, waypoints, period_ms, weights, playing and easing with defaults filled in. Each ordered action has op and target. Missing motion, key, parent and deadline appear as null. Use lowercase strings for shape names, arrow bindings, easing and compiled operation names. Object wrappers such as `{"rect":null}` are invalid. A matching source and export should produce equal reports. Use the original JSON as the base for edits, never the report.

## validate | Check a project, diagnose errors and export for Player

From the project root run `cargo run -q -p vetorim-cli -- check examples/ball.json`, then `cargo run -q -p vetorim-cli -- build examples/ball.json ball.vplay`. Choose a new output name for each export. Run `cargo run -q -p vetorim-player -- ball.vplay`. Do not hand-edit compiled instructions. Vetorim v1 allows 2,000,000 bytes and up to 512 objects. Positions and offsets must be integers from -10000 through 10000, dimensions from 1 through 10000 and periods from 100 through 3600000 ms. Reject duplicate IDs, invalid colors and invalid action targets. Validation does not detect occluded or offstage objects.

## recipe | Automate Studio edits with a recipe

Use `vetorim-studio --edit source.json edits.recipe new.json`. A recipe contains at most 512 commands and 64 KiB of UTF-8. Use one command per line. Blank lines and text after # are ignored. Stage coordinates are integers from 0 through 899 horizontally and 0 through 539 vertically. Commands are case sensitive. Start with `add ellipse` or `select 180 270`. Use `select-id obj1` to select by exact case-sensitive ID even if an object is covered or outside the stage. In Windows Studio select a layer in edit mode and press F2 or choose Edit → Rename layer. Confirm a unique ID of 1–64 ASCII letters, digits or underscores. Esc cancels. Undo once to restore the ID and all scene references. In Tandem.json, click the outer blue edge at (584, 233), press F2 and rename blue_envelope to azure. The Right arrow still controls the blue balloon. In recipes use `rename satellite` on the selection to update the layer ID and all matching script and parent references in this scene. Choose a unique valid ID. Use the new ID in later commands and update external replays separately. Apply examples/rename.recipe to examples/orbit.json and verify the export with examples/rename.replay. Picking by coordinates still selects the frontmost hit. Use `place 310 260` to set the selected object's top left in stage coordinates even for a nested child. Use `center` to center the selection on stage. Use `align left`, `align right`, `align top` or `align bottom` to move the selected box to one stage edge. For example, apply `select-id resetButton`, then `align right` and `align bottom` on separate lines in ball.json to place the button at (800, 500). Aligning a parent moves its children with it. The selected layer and its ancestors must have no rotation or scaling. Each move must keep both local coordinates within -10000 through 10000. Other commands include `add rect`, `add triangle`, `add diamond` (X) and `add star` (V). A five-point star has transparent notches. A click through a notch can reach the layer underneath. See examples/beacon.recipe and examples/beacon.replay. New shapes start selected at center (450, 270). Use `drag 450 270 180 270` to select and move the topmost hit by the pointer displacement. Use `color` to cycle the selection's color. Set exact colors with `background 21193F` on any stage and `fill FFB463` on a selected shape. Supply six hexadecimal digits without # because # begins a comment. Studio writes #RRGGBB in JSON. See examples/dusk.recipe. In edit mode H cycles the stage background. On Windows use I for the selected fill or O for the stage background to open the RGB picker. Cancel preserves the current color. Use recipes for unattended edits. Use `collect` before `animate` for a moving game target. Use `destination 180 110` to set the last center and `append 450 270` to add a stop. Use `stop 2 680 150` to move only the second destination to the specified center in stage coordinates. Numbering starts at 1 for delta and continues through waypoints. The return to the start is implicit. Each requested center must be reachable with offsets between -10000 and 10000 on both axes. See examples/detour.recipe applied to examples/orbit.json. Use `parent-id carrier` to parent the selected layer to an existing object by exact ID, preserving the current rest position. Use `bind-id reset carrier` then `then-id play carrier` on a selected button for a restart sequence. These commands resolve covered or offstage layers. The action target must be animated. Apply examples/relay.recipe to examples/empty.json and check the export with examples/relay.replay. Use `parent 180 270` to attach the selection to the object under that point. Use `bind pause 180 270` to control a moving target. Other actions are play, reset, reverse and toggle. Use `bind-id reverse shuttle` for a reverse button, or `then-id reverse shuttle` to append the instruction. Use `clear` to remove an existing program before replacing it. Use `then play 180 270` to append a command after a binding. See examples/restart.recipe for an edit to the output of examples/signal.recipe. See examples/catch.recipe and examples/signal.recipe. Output is editable JSON. Compile it with vetorim-cli before using Player.

## program | Run multiple actions in order on one click

Edit the source JSON. Use `"on_click":"reset coral; reset mint; play coral; play mint"` to restart two animations together. Each target must have motion. A click runs all instructions in order before the next time step. Use 1 to 16 instructions from play, pause, reset, reverse and toggle. Empty instructions and a trailing separator are invalid. Use collect only on its own. Never write compiled code into a source file. In Studio use 4 through 7 for the first action. Use Shift with the same keys to append toggle, play, pause or reset, respectively, then click the target. For reverse, use Q to bind or Shift+Q to append and then click an animated target. An append preserves earlier commands. Use 0 to clear the whole program or Ctrl+Z to undo the last edit. See examples/duet.json and examples/duet.replay. Multi-action exports require an updated Player.

## standalone | Check an exported project outside the development folder

On macOS use a matching Apple Silicon or Intel Rust toolchain and Python process. With dependencies cached, run `python3 -B tests/preview.py target/MacKit` from the repository with a fresh destination. In the new kit run `./Skiff/Play --replay examples/skiff.replay` for six assertions and `./vetorim-player --svg Skiff.vplay examples/skiff-svg.replay Boat.svg` for a static frame. Keep Play beside project.vplay. Add --graphics to the kit builder for 20 bundled pixel replays and two bitmap captures with hardware Metal. Use native Python without Rosetta. The VS135 source passed Metal and hidden AppKit checks on Apple Silicon. The packaged Mac kit and visible interaction require separate verification.

On Windows use `.\target\debug\vetorim-player.exe --bundle examples\orbit.vplay target\Orbit` with a new folder name. Keep Play.exe and project.vplay together under those names. Test the copied pair from the project root with `.\target\Orbit\Play.exe --replay examples\orbit.replay`. On an experimental Linux build run `./target/debug/vetorim-player --bundle examples/orbit.vplay target/Orbit`. On x86-64 Debian or Ubuntu, build an experimental local kit from a checkout with cached dependencies using `python3 -B tests/preview.py target/LinuxKit`. Read START.md in the new folder. Check `./Rush/Play --replay examples/rush.replay` from inside that folder. In the source workspace, Status.cmd on Windows or `python3 -B tests/status.py --watch` on Linux tracks workspace checks, source ZIP verification and authoring kit builds separately. It cannot confirm agent activity. Native Linux verification is pending. Preserve the case-sensitive Play filename, execution permission and adjacent project.vplay. Use `./target/Orbit/Play --replay examples/orbit.replay`. A Windows launcher cannot replace the native Linux build. Keep editable JSON separate. Use the matching Player executable and a fresh .vplay compiled from the latest JSON. In an empty folder with the Player and exported project run `.\vetorim-player.exe scene.vplay`. For a repeatable test add a matching replay and use `.\vetorim-player.exe --replay scene.vplay checks.replay`. The Player does not need Studio or the compiler. See tests/clean.py for the local Windows verification procedure. Do not include recovery folders, credentials or unrelated projects.

## preview | Inspect playback in Studio

In edit mode choose an animated layer with autoplay on. Select a destination with J or L, then press Shift+B to open a paused preview at its arrival time. The default is the last destination. In Flyby, select the probe and press L twice from the default, then Shift+B. Expect 1600 ms. All tracks start together according to their autoplay settings, so the parent may also move. While inspecting with Shift+B, use J or L to browse adjacent destinations with wraparound. In Flyby press L at 1600 ms to see stop 3 at 3200 ms. Use Ctrl+B to capture or Space to edit the inspected destination. Right-drag to reposition that point. Stepping, resuming, restarting, returning to zero or seeking by tenths ends browsing. J and L do not seek during ordinary preview. The nearest millisecond can fall slightly before or after a destination. Lengthen the period if the time rounds to the loop boundary. Timed games require a time before the deadline.

Minimizing the Windows Player or Studio suspends animation and countdown time until restore. A manually paused scene stays paused. A visible window keeps running when focus changes. Experimental Linux uses X11 unmap and map events. Headless replays use explicit time commands.

Press Space to preview. To inspect an exact point in Studio, press Ctrl+0 through Ctrl+9 on the number row. This restarts the entire scene, clears the score and pauses at 0 through 90 percent of the time limit. Without a deadline it uses the selected object's motion period or the longest motion period if the selection has no motion. For example, Ctrl+5 in Rush shows 3000 ms with no lights collected. Times round down to whole milliseconds. The preview follows autoplay and ignores earlier clicks. Without a deadline or motion the command leaves the scene alone. Use Playback or press F to freeze or resume the whole preview. N advances 100 ms and leaves it paused unless a deadline ends the round first. Clicks cannot run scripts while paused. This differs from pausing one track with a script. Read elapsed time and score in the status bar. B resets all tracks and the score and holds at zero, even after victory. Release N between steps. Holding the key does not repeat the command. Press N eight times from there to inspect 800 ms. R restarts and clears pause. Victory or timeout stops playback until restart or a mode change. Space returns to editing. In Player, Space pauses and resumes playback like F in Studio. Untimed playback skips the preceding frame interval when pausing, resuming or restarting. Timed gameplay checks the deadline before accepting a click or key. These inspection controls do not change the exported project.

## timing | Adjust relative motion durations and speed

In a Studio recipe select an animated layer or add a shape and use `animate` first. Set the whole loop with `period 2500` in unsigned decimal milliseconds from 100 through 3600000. Use `autoplay off` to wait for a play or toggle action. Use `autoplay on` to run at startup and restart. These commands preserve actions and timing weights. See examples/launch.recipe applied to examples/empty.json. Run examples/launch.replay on the compiled result to check eight positions.

Select a destination with J or L. Press Shift+K and right-drag to insert before it. Press Esc before placement to cancel. K alone appends. In a recipe use `insert-stop 2 700 120` to insert a new second destination centered at (700, 120) in stage coordinates. The number must identify an existing stop. The new incoming weight is 1. Preserve at most 16 destinations. See examples/flyby.recipe applied to examples/orbit.json and run examples/flyby.replay on the export. Shift+J moves it earlier and Shift+L moves it later. Neither wraps. Shift+Backspace removes the selected destination. On experimental Linux, release Alt, AltGr and Super before using Studio shortcuts. The X11 host ignores Mod1, Mod3, Mod4 and Mod5 combinations. With no explicit selection these commands act on the last destination. Backspace alone always removes the last extra destination. Keep at least one destination. In recipes use `move-stop 2 earlier`, `move-stop 1 later` or `remove-stop 3` with current 1-based destination numbers. Each destination carries its incoming weight. The period and return weight stay fixed. Apply examples/reroute.recipe to examples/orbit.json. The resulting weights are 2, 1 and 1, so the probe reaches its first stop after 2400 ms, the second after 3600 ms and home after 4800 ms. Verify with examples/reroute.replay.

Use `"weights":[1,2,1,2]` inside motion for three destinations plus the return leg. Include exactly one integer per leg in path order. The first applies to delta and the last to the return. Use values from 1 to 100. Omit weights for equal timing. Each leg lasts period_ms times its weight divided by the sum. At 4800 ms this gives 800, 1600, 800 and 1600 ms. Very short legs may fall between frames. Append inserts weight 1 before the return. In Studio select a stop with J or L, then use 8 and 9 to decrease or increase the incoming weight. Use Shift+8 or Shift+9 for the return. In a recipe select the animated object and use `weights 1 2 1 2`. See examples/tempo.recipe applied to examples/orbit.json and verify with examples/tempo.replay. Use a Player with weight support.

## scripting | Vetorim Script external controller with typed MouseEvent listeners

To separate design from behavior, copy examples/flight.json and examples/flight.vts. Draw the visual objects in Studio. Keep their IDs and omit on_click and code. For example, in a public class Flight declare public var sun:Sprite and public var envelope:MovieClip with semicolons. The envelope needs motion. In public function Flight() register `sun.addEventListener(MouseEvent.CLICK, startFlight);`. Define `private function startFlight(event:MouseEvent):void { envelope.play(); }` in the class. Each registered method accepts one MouseEvent. Use up to 16 play, pause, toggle, reset or reverse calls on MovieClip fields. A lone collect call must act on its own listener source. See docs/vetorim-script.md for the current grammar. VS3 also accepts one if/else testing MovieClip.playing as the entire handler body. VS4 supports private Boolean fields scoped to one playback. Use VS8 private int counters for numeric state. Number and media controls are unavailable. Run `vetorim-cli check examples/flight.json --script examples/flight.vts` then `vetorim-cli build examples/flight.json --script examples/flight.vts target/flight.vplay` with a fresh output. Test the original example using `vetorim-player --replay target/flight.vplay examples/flight.replay` for 13 assertions. Preview with `vetorim-studio examples/flight.json --script examples/flight.vts`. Check the VTS prefix. Space toggles preview and Shift+B inspects a destination. E exports compiled behavior. S saves only the drawing. A adds motion without inline actions. Save the attached script in a text editor and press F5 in Studio to reload and play. Use --recover before the scene path and supply --script again for recovered drawings. Visual JSON must also be valid without the script for Studio. Use CLI builds for external actions required by keys, deadlines or collection goals.

## web | Export interactive HTML CSS JavaScript for a browser

Press F6 in Studio to export to a fresh web-N folder in the launch directory. On Windows use File → Export for web. The current drawing includes unsaved changes. Press F5 first to accept external script edits. A failed reload keeps the previous controller. The new page starts at initial values. Save visual edits separately. Run `vetorim-cli web examples/flight.json --script examples/flight.vts target/Flight-Web` for a typed controller, `vetorim-cli web examples/fireflies.json target/Fireflies-Web` for inline actions or `vetorim-cli web examples/orbit.vplay target/Orbit-Web` for compiled instructions. Choose a new destination each time. Keep index.html, style.css and player.js together. Open index.html in a modern browser. The page uses Canvas 2D and runs locally. Space toggles pause and R restarts. Test clicks, keyboard bindings and motion in the destination browser. SVG export is a static frame. WebAssembly and browser editing remain future work.

## branching | Use if else and MovieClip.playing to synchronize two tracks

Use examples/flight.json with examples/mooring.vts. In a typed click handler write `if (envelope.playing) { envelope.pause(); basket.pause(); } else { envelope.play(); basket.play(); }`. Both names must be MovieClip fields. Only one branch runs, decided once at entry. The conditional must occupy the whole method body. The else block is optional. Each written block must be nonempty with at most 16 calls total. No collect, nesting or truth conversions. Run `vetorim-cli build examples/flight.json --script examples/mooring.vts target/mooring.vplay` with a fresh output. Run `vetorim-player --replay target/mooring.vplay examples/mooring.replay` for eight assertions. Use a current Player and regenerate browser files to include branch support.

## state | Remember a choice with private Boolean variables across click events

Use `vetorim-studio examples/flight.json --script examples/clearance.vts`. Before the constructor declare `private var cleared:Boolean = false;`. In a sun listener write `cleared = !cleared;`. In another listener use `if (cleared) { cleared = false; envelope.play(); } else { envelope.pause(); }`. Declare envelope as a MovieClip. Assign true, false, a Boolean constant (VS43) or the negation of the same field. Use at most 32 private flags per controller and 16 statements per handler including both branches. An if/else selects exactly one block. A false guard without else skips the block. Restart restores initial values. Each Player instance has independent state. Use `vetorim-cli build examples/flight.json --script examples/clearance.vts target/clearance.vplay` with a new path. Check the unmodified example using `vetorim-player --replay target/clearance.vplay examples/clearance.replay` for 21 assertions.

## reload | F5 reload controller and preview unsaved visual edits

Start `vetorim-studio examples/flight.json --script examples/flight.vts` or use your own copies of these files. Edit the attached .vts in a separate editor, save it at the same path and press F5 in Studio. On Windows choose Playback → Reload controller and play. This starts a new preview at zero with the current visual edits and initial script variables. F5 discards the remaining inputs in that batch. If linking fails, correct the reported script error and retry F5. Space and E keep the last accepted script snapshot. E exports when that snapshot still links against the drawing. S saves visuals only. Opening a new document detaches the controller.

## progress | Read the local activity dashboard and development handoff

Open Status.cmd from the Windows workspace or run `python -B tests/status.py` once. The dashboard confirms running validation or packaging workers from their locks. Review the journal summary for the next task, last approval and any required maintainer action. Check the active project chat for agent execution or a paused goal. Recent edits and review records alone cannot establish that an agent is working. Use AGENTS.md and docs/development.md when resuming work and check for another execution first.

## logic | Combine Boolean tests with short circuit and operator precedence

Use `vetorim-studio examples/flight.json --script examples/safety.vts`. In an if predicate, `overrideOnce || !envelope.playing && !basket.playing` permits the override regardless of motion. In `(overrideOnce || !envelope.playing) && !basket.playing` the basket must always be stopped. Negation binds before AND, then OR. Each operand must be a declared private Boolean, MovieClip.playing, Sprite or MovieClip visibility, or an int comparison. Both sides must type-check even if a short circuit skips the right side. Count up to 31 operands and operators together and 12 nested groups or negations. Use `vetorim-cli build examples/flight.json --script examples/safety.vts target/safety.vplay` with a new path and check the original example using `vetorim-player --replay target/safety.vplay examples/safety.replay` for eight assertions.

## sunvault | Build a scripted switch puzzle with a moving vault door

Use `target/debug/vetorim-studio --edit examples/empty.json examples/sunvault.recipe target/vault.json` once with a fresh output path. Launch `target/debug/vetorim-studio target/vault.json --script examples/sunvault.vts` and press Space. Toggle the circle and triangle only, submit with the green arrow and click the exposed star. The controller stores three private Boolean fields. An incorrect code resets the lamps. Changing a switch resets the gate. Keep object IDs when editing artwork. Export with `target/debug/vetorim-cli web target/vault.json --script examples/sunvault.vts target/vault-site`. Use examples/sunvault.replay to check the compiled game.

## controller-menu | Attach or replace a script in Windows Studio

Open examples/flight.json using File → Open source... in Studio. In edit mode finish pending tools, then select File → Attach or replace controller... and choose examples/flight.vts. Look for VTS. Press Space to preview and Space to edit again. Replace the file with examples/clearance.vts to change the behavior. A failed link keeps the previous controller. F5 reloads and plays. File → Detach controller removes the session binding without writing either file. Reattach after reopening the drawing.

## scripted-kit | Locate editable games and animations in the desktop preview

In a P22 or newer kit, examples/sunvault.json and examples/sunvault.vts form the switch game. Use examples/flight.json and examples/flight.vts for the balloon animation. On Windows open Sunvault/Play.exe or Flight/Play.exe. The matching offline pages are Sunvault-Web/index.html and Flight-Web/index.html. Keep player.js and style.css beside each page. Editing the sources requires fresh exports. See START.md in the kit for platform controls.

## counters | Earn and spend integer tickets in a typed click handler

Use `vetorim-studio examples/flight.json --script examples/tickets.vts`. After Space, ground the balloon with a click. Click the sun twice and click the balloon to fly. The basket spends a ticket. Declare `private var tickets:int = 0;` before the constructor. Use `tickets++;`, `tickets--;` and `tickets = 0;` as statements. Conditions allow `tickets == 0` or `tickets >= 2 && !envelope.playing`. Negate a parenthesized comparison. Signed 32-bit updates wrap at the limits. Restart restores initial values. Use up to 32 counters. Build to a fresh path with `vetorim-cli build examples/flight.json --script examples/tickets.vts target/tickets.vplay`. Run `vetorim-player --replay target/tickets.vplay examples/tickets.replay` for 16 assertions.

## watch | Inspect a live controller variable in Studio

Start `vetorim-studio examples/flight.json --script examples/tickets.vts` and press Space then Y. Click the sun and check tickets:int = 1 in the status line. F pauses. R restores tickets:int = 0. Y advances through Boolean fields then int fields by name and finally hides the watch. Leaving preview or a successful F5 resets the selection. On Windows use Playback → Watch next variable. Watches are local to Studio.

## replay-state | Check a counter or flag after script input

In a replay use `counter tickets 0`, then `click 740 110` and `counter tickets 1` on separate lines with the compiled Tickets example. For Clearance use `flag cleared false`. Names and types must match. Use lowercase true or false and plain signed decimal int text with no leading zeros or plus sign. A failure reports the replay line including comments and blank lines. These checks read the same live fields as the Studio watch. Use the current Player and the web test harness.

## tickets-kit | Use the P23 desktop preview without a Rust installation

From the Windows kit open Tickets/Play.exe or Tickets-Web/index.html. To edit, open examples/flight.json in vetorim-studio.exe and attach examples/tickets.vts through File. Press Space then Y. Click the balloon to pause, click the sun twice, and click the balloon to fly. Use F6 to create a new web-N folder. In PowerShell run `./Tickets/Play.exe --replay examples/tickets.replay` for 16 assertions. Keep project.vplay beside Play.exe.

## visibility | Hide or show a Sprite or MovieClip hierarchy

Run `vetorim-studio examples/flight.json --script examples/eclipse.vts`. Press Space. The sun toggles the balloon with `envelope.visible = !envelope.visible;`. Clicking the basket runs `badge.visible = false;`. Click the balloon to restore the badge. Use true, false, self-negation or a VS35 integer threshold for visibility. Hidden descendants retain their local setting, skip painting, clicks and arrow input, and keep their motion clocks. In a replay check `visible badge false` for inherited or local hiding. Build with `vetorim-cli build examples/flight.json --script examples/eclipse.vts target/eclipse.vplay` to a new path. Run `vetorim-player --replay target/eclipse.vplay examples/eclipse.replay` for 22 assertions.

## visibility-condition | Read a hidden child's local visible property

Use `vetorim-studio examples/flight.json --script examples/lantern.vts`. Press Space and click the sun twice. The condition `!envelope.visible && (badge.visible)` allows flight to resume when the badge is enabled. Click the balloon to disable the badge and repeat. The balloon stays paused. The visible property of a Sprite or MovieClip reflects only that object's local setting. The replay assertion `visible badge false` accounts for hidden ancestors too. Build the controller against examples/flight.json and replay examples/lantern.replay for 14 assertions.

## tidepost | Animate a ferry and switch scenery with a separate controller

Rebuild with `vetorim-studio --edit examples/empty.json examples/tidepost.recipe target/port.json` to a fresh path. Run `vetorim-studio target/port.json --script examples/tidepost.vts` and press Space. Click a ferry window to pause or resume both ferry and cabin tracks. Click the lamp to switch the light and reflections. Click the sun to reveal the moon and relight the tower. Click the moon to restore daylight. Run `vetorim-cli web target/port.json --script examples/tidepost.vts target/port-web` for a new offline site. For native playback build a vplay with the same script and replay examples/tidepost.replay for 30 checks.

## scripted-project | Move and reopen a drawing and controller together

With a script attached, press F7 in Studio to copy the current drawing and loaded script into a new numbered project in the working directory. Open the first copy with `vetorim-studio project-1.vproj`. On Windows exit preview, save edits, then use File → Open scripted project (scene.json)... to choose scene.json inside that project. Ctrl+O opens the drawing alone. For manual setup, create a fresh Harbor.vproj directory. Copy examples/tidepost.json as scene.json and examples/tidepost.vts as controller.vts inside it. From the parent directory run `vetorim-studio Harbor.vproj`. Press Space for preview or F5 after editing controller.vts. Use `vetorim-cli check Harbor.vproj`, `vetorim-cli build Harbor.vproj harbor.vplay` and `vetorim-cli web Harbor.vproj harbor-web` with new output names. Omit --script. Opening scene.json alone loads the drawing only. Move both files together with the directory.

## kit-projects | Edit the bundled animation or game

In the P25 or newer Windows kit, open File → Open scripted project (scene.json)... in Studio and choose Tidepost.vproj/scene.json or Sunvault.vproj/scene.json. Press Space to preview, F7 to copy and F6 to export a site. Flight.vproj and Tickets.vproj use the same drawing with different controllers. The bundled launchers are snapshots. After editing, rebuild from the changed project with `./vetorim-cli build Tidepost.vproj MyHarbor.vplay` and run `./vetorim-player MyHarbor.vplay` from the kit directory. Use a fresh output file.

## starter-controller | Create your first typed click listener

Run `vetorim-studio examples/flight.json`, select the sun in edit mode and press F8. Press Space, then Y, then click the sun. Studio shows clicks:int = 1. The new project-N.vproj contains scene.json and controller.vts. Edit that script and press F5 to reload. Use a drawing without inline actions or an attached script. For a moving layer run `vetorim-studio --starter examples/flight.json envelope Balloon.vproj` to a fresh folder. Run `vetorim-cli web Balloon.vproj balloon-web` for a new site. Click the balloon to toggle motion.

## integer-comparisons | Check a range without coercion

In a copy of examples/tickets.vts replace `tickets >= 2 && !envelope.playing` with `tickets > 0 && tickets <= 3 && !envelope.playing`. Build against examples/flight.json. Ground the balloon, click the sun once and launch. Four tickets will block launch. The left operand must be an int field and the right operand a signed decimal literal or, with VS29, another int field. Use === or == for exact equality and !== or != for inequality. Use <, <=, > or >= for ordered comparisons. Use parentheses when negating an entire comparison. The 31-term budget includes compiler-generated negations.

## guarded-handler | Limit a ticket counter with if and no else

Open `vetorim-studio examples/flight.json --script examples/boarding.vts`. Press Space and Y. Click the basket to dock and the sun three times. The rule `if (tickets < 2) { tickets++; }` caps the balance at two. Click the balloon to spend one ticket and toggle both tracks. With no tickets, the balloon ignores clicks and the basket resets the tracks. An omitted else means no action on a false condition. An explicit empty block is invalid. Use a VS18 or newer Player and examples/boarding.replay for 14 checks.

## kit-boarding | Check the packaged guard and generate an editable controller

From the P26 Windows kit run `./Boarding/Play.exe --replay examples/boarding.replay` for 14 checks. Use `./vetorim-studio Boarding.vproj` to open the drawing with the guarded script. To create a separate starter from the unlinked drawing run `./vetorim-studio --starter examples/flight.json envelope Balloon.vproj` to a fresh folder, then `./vetorim-studio Balloon.vproj`. Press Space and Y and click the balloon.

## keyboard-shortcuts | Trigger a click listener with an arrow

Use `vetorim-studio examples/flight.json --script examples/helm.vts`. Press Space and Y. Up toggles the balloon's visibility. Right toggles crossing, Left toggles the basket and Down docks both tracks. In a controller constructor pair `sun.bindKey(Keyboard.UP);` with `sun.addEventListener(MouseEvent.CLICK, reveal);`. A field must have its own listener. Use one unique arrow per field and leave the drawing's key unset. A hidden target ignores arrow input. Use examples/helm.replay for 24 checks.

## move-character | Steer a Sprite or MovieClip from a typed controller

Use `vetorim-studio examples/flight.json --script examples/pilot.vts` and press Space. The arrows move the balloon. In a handler use `envelope.moveBy(40, 0);` to move right or `envelope.moveBy(0, -30);` to rise. Both values must be signed integer literals within -10000 to 10000. Local offsets accumulate with that limit on each axis. Child positions and clicks follow the object. Click the sun to stop both tracks while keeping the offset. R clears offsets. Use examples/pilot.replay for 22 checks and a VS20 or newer Player.

## object-contact | Check world-space overlap when a handler runs

Open `vetorim-studio examples/flight.json --script examples/docking.vts`. Press Space and Y. Press Right once and then Up as the center panel approaches the sun. The guard `if (sun.hitTestObject(panel)) { landings++; }` checks the current rectangles of two visible Sprite or MovieClip fields. Contact along an edge is insufficient. Hidden ancestors suppress contact. Movement and timeline offsets count. This test runs on input. It does not register a continuous collision event. Use examples/docking.replay for 21 checks.

## starlock | Build a grid game with keyboard and pointer controls

Run `vetorim-studio examples/starlock.json --script examples/starlock.vts`. Press Space to play. Move Up, Right, Up, Up, Right, Right, Right. Click the lock, then the star. R restarts. The controller keeps row and column counters synchronized with 100-unit ship steps. The lock tests ship.hitTestObject(goal). The star uses collect. To reconstruct the board apply examples/starlock-board.recipe to examples/empty.json and then examples/starlock.recipe to that output. Use fresh paths. Build with `vetorim-cli build examples/starlock.json --script examples/starlock.vts target/game.vplay`. Verify with `vetorim-player --replay target/game.vplay examples/starlock.replay` for 29 checks. Use a VS21 or newer Player.

## starlock-kit | Start a puzzle in the P27 Windows authoring kit

Open Starlock/Play.exe or Starlock-Web/index.html. The turquoise buttons and arrow keys steer the ship. At the gold station click the padlock and collect the star. Use `./vetorim-studio Starlock.vproj` in the kit folder to edit. Press Space for preview and F7 for an editable copy. Check the original with `./Starlock/Play.exe --replay examples/starlock.replay`. Expect 29 checks. Open Tidepost-Web/index.html for the ferry animation.

## browser-colors | Compare Starlock and Tidepost colors across players

After building the debug workspace, run `python -B tests/web.py --pages target/web-check` with a fresh destination. Open its index.html in a browser. The W7 dashboard checks 27 projects with 670 total assertions. The thirteen editable kit projects restart before their graphics checks. Controls also restarts before checking inherited input. Expect pass-46 for Controls, pass-139 for Scoreboard and pass-21 for Bonus. Expect pass-19 for Hold and pass-16 for Capacity. Wait for the final result and use Save JSON report for a local copy. Review failed projects by opening their links. A timeout means the page did not report within 15 seconds. Expect pass-40 for Starlock and pass-42 for Tidepost. The graphics replays in examples/starlock-pixels.replay and examples/tidepost-pixels.replay use `pixel x y RRGGBB` with integer stage coordinates from (0, 0) to (899, 539) and opaque colors. Compare the reported line and RGBA values on failure. The Node host simulates fills only. Use a real browser to verify Canvas rendering.

## explicit-members | Qualify controller references with this in Vetorim Script

With the VS22 compiler, use `this.sun.addEventListener(MouseEvent.CLICK, this.returnHome);` in the Flight constructor and `this.envelope.reset();` in its returnHome handler. These are replacements for the equivalent unqualified statements. Keep declarations, MouseEvent.CLICK and Keyboard.UP unqualified. In Starlock use `if (this.ship.hitTestObject(this.goal)) { this.lock.visible = false; }`. Each field must be declared. The P27 editor and CLI require the earlier implicit spelling.

## airmail | Score points and spend lives with signed integers

Use VS24 or newer. Start `vetorim-studio examples/flight.json --script examples/airmail.vts`. Press Space to see lives and points in the playback status. Click the sun for 25 points, the balloon to lose 10 points and one life, or the basket to restore three lives and clear points. At zero lives the sun pauses both tracks. Declare `public var lives:int = 3;` and `public var points:int = 0;` before the constructor. Private counters stay off the normal status line but remain available to the Studio watch and replay assertions. Use `points += 25;`, `lives -= 1;` and `lives = 3;` inside handlers. Each right operand must be a signed 32-bit integer literal. Updates wrap on overflow. Build with `vetorim-cli build examples/flight.json --script examples/airmail.vts target/airmail.vplay` and check with `vetorim-player --replay target/airmail.vplay examples/airmail.replay` for 16 assertions.

## score-kit | Edit points and lives in the P28 Windows kit

Open Airmail/Play.exe or Airmail-Web/index.html. To change the reward, open Airmail.vproj/controller.vts and change `this.points += 25;` to `this.points += 50;`. Run `./vetorim-studio Airmail.vproj` and press Space to preview. Press F5 to reload subsequent script edits. Use `./vetorim-cli web Airmail.vproj MyAirmail` for a fresh web copy. The original launcher and its 16 replay checks still use 25 points.

## dispatch | Share click handlers with MouseEvent.currentTarget

Use a VS25 compiler with `vetorim-studio examples/flight.json --script examples/dispatch.vts`. Register both envelope and basket with the same handler. Inside `private function toggleTrack(event:MouseEvent):void` write `event.currentTarget.toggle();`. Both fields must be MovieClip. Press Space to preview. Right or the balloon panel toggles the envelope. Left or the small badge toggles the basket because the listener belongs to the basket. Use the declared parameter name and currentTarget. The original hit object is unavailable. Build to a fresh path with `vetorim-cli build examples/flight.json --script examples/dispatch.vts target/dispatch.vplay`. Run `vetorim-player --replay target/dispatch.vplay examples/dispatch.replay` for 15 assertions.

## starter-group | Generate a controller for multiple layers

Use a VS26 workspace build. Run `vetorim-studio --starter-group examples/flight.json envelope basket sun Shared.vproj` with a fresh directory. Pass two or more distinct script-compatible IDs. Open with `vetorim-studio Shared.vproj` and press Space. The envelope and basket share a toggle handler. The sun only increments the public click counter. All three contribute to the same total. Edit Shared.vproj/controller.vts and press F5. Export with `vetorim-cli web Shared.vproj shared-web` to a fresh directory. For one layer use --starter or F8.

## all-tracks | F9 creates shared controls for all animated layers

In VS27 Studio open examples/flight.json without a controller. In design mode press F9 or choose File → Create controller for all tracks on Windows. Press Space to preview. Clicking the balloon panel pauses the envelope. Clicking the badge pauses the basket. Click each again to resume. Both share a visible counter. Static layers receive no listeners. F9 saves a new numbered project in the draft directory and attaches its script. It requires at least two animated layers with valid identifiers and a drawing without inline behavior. Use F8 for one layer or --starter-group for a named subset.

## dispatch-kit | Open the P29 Windows timeline demonstration

Open FlightStudio.cmd in the Windows kit to load examples/flight.json without a controller. Press F9 then Space to preview a newly generated controller. Click the panel and badge to pause each track. To play a separate version with arrow keys and a sun reset, open Dispatch/Play.exe or Dispatch-Web/index.html. Edit Dispatch.vproj/controller.vts and run `./vetorim-studio Dispatch.vproj` from the kit directory to preview your changes.

## browser-report | Check a saved web verification report

After Save JSON report, use `python -B tests/web.py --report path/to/vetorim-web-report.json` from the repository. Exit 0 indicates a consistent report with 670 passing assertions for Vetorim web W7, 464 for Vetorim web W6 or 383 for the original Vetorim web suite. Mixed versions are rejected. Exit 1 lists failed projects, including timeouts. Exit 2 indicates unreadable, oversized or inconsistent data. Keep the original project order and UTF-8 encoding. The validator runs without Cargo, Node or a browser. It checks the contents only, so record actual browser and build details separately.

## preview-location | Locate FlightStudio.cmd and the Windows editor

In the P41 source ZIP, extract the entire vetorim folder and open FlightStudio.cmd at its root. It uses Cargo offline and requires a populated Rust cache. In the P44 portable Windows kit, open FlightStudio.cmd next to vetorim-studio.exe. The portable kit also includes ControlsStudio.cmd and ScoreboardStudio.cmd for scripted projects. Keep each launcher with its own distribution. The files under tests in a source checkout are packaging templates. Press F9 on the original Flight drawing to generate a controller, then Space to preview.

Open Status.cmd from the workspace root or run `python -B tests/status.py` on Windows. The Windows demo line gives the full FlightStudio.cmd path. The Studio line gives the editor executable. The dashboard reads the approved version from docs/development.md and checks the launcher, editor and Flight drawing. A newer folder may be incomplete. If the preview is unavailable, a debug workspace build can open the drawing with `target/debug/vetorim-studio examples/flight.json`. Press F9 and Space for the timeline demo.

## hold | Ignore duplicate actions with early return guards

With VS34 or later run `vetorim-studio examples/flight.json --script examples/hold.vts`. For VS28 through VS33 use the negated playing test in place of explicit equality. Press Space and use Right and Left to pause the two tracks. Click the sun to resume. Only two successful pauses are allowed until restart. In a handler shared by MovieClips, put `if (!event.currentTarget.playing) { return; }` and `if (stops >= 2) { return; }` before `event.currentTarget.pause();` and `stops++;`. Declare `public var stops:int = 0;` in the class. The guards run in order and exit on the first true condition. They require a nonempty action list afterward. Do not use a return value, else or nested if.

## capacity | Compare passenger and seat counters at runtime

In VS29 use `vetorim-studio examples/flight.json --script examples/capacity.vts`. Press Space and click the balloon to pause. Click the basket to board a passenger or the sun to add a seat. `if (passengers >= seats) { return; }` prevents overbooking. The balloon resumes on click when `passengers === seats`. Both fields must be int. Between fields, <= and >= each cost one term while < and > each cost two. Use a VS29 Player and rebuild the web export. The example replay checks changing capacity and restart in nine assertions.

## inspect-handler | F3 finds the click listener and source line

Use VS30 Studio with `vetorim-studio examples/flight.json --script examples/dispatch.vts`. In design mode select badge and press F3. The basket owns the nearest listener, toggleTrack on line 15, with Left assigned to the basket. The envelope uses the same method with Right. The location refers to the accepted script snapshot. Use F5 to reload edits and Space to return to design mode. F3 follows the selected layer's ancestry and does not run the handler or predict which layer wins a pointer hit test.

## edit-controller | Change a script inside Windows Studio

In VS31 or later, attach Dispatch to Flight, select the badge in design mode and press F4. Change `clicks++;` to `clicks += 3;` and choose Save project copy. From VS32, parser line and character column numbers start at one. CRLF, CR and LF each count as one break. Fix validation errors in the returned buffer or cancel with Esc. Successful saves attach the new numbered project's controller and preserve visual history. Press Space and click the basket to see clicks reach 3. F5 reloads the copy. S saves only the drawing. The P29 preview requires external script editing.

## windows-script-kit | Edit shared controls in P44

Open FlightStudio.cmd in P44, press F9 once and select the balloon. F3 identifies the listener. F4 opens the controller. Replace `clicks++;` with `clicks += 3;`, save a project copy and press Space. Click the balloon to see 3. To study early returns open Hold.vproj. To compare integer fields open Capacity.vproj. Both projects have matching Play.exe and web versions.

## score-bonus | Award points using a changing integer field

From VS33 run `vetorim-studio examples/flight.json --script examples/bonus.vts` and press Space. Two clicks on the sun award 5 and 10 points. Click the basket to save 15. Use `points += bonus;` to award the current bonus, `saved = this.points;` for a snapshot and `points -= bonus;` to spend it. Declare all three as int. Statements read live values in order. Self-subtraction clears the field. Arithmetic wraps at signed 32-bit boundaries. Build with `vetorim-cli build examples/flight.json --script examples/bonus.vts target/bonus.vplay` and verify with `vetorim-player --replay target/bonus.vplay examples/bonus.replay`. Expect 14 assertions. Rebuild older Players.

## boolean-comparison | Test playback state explicitly

Use VS34 to compile examples/hold.vts with examples/flight.json. The guard `if (event.currentTarget.playing === false) { return; }` skips an already paused track. To test a flag, write `if (this.cleared !== false)`. Use true or false on the right. VS43 also accepts a named Boolean constant. The compiler performs no numeric conversion. Build with `vetorim-cli build examples/flight.json --script examples/hold.vts target/hold.vplay` and run `vetorim-player --replay target/hold.vplay examples/hold.replay` for 12 assertions.

## flight-launcher | Open Flight directly on Windows

Use FlightStudio.cmd at the workspace root for the current source build. It runs Cargo offline and requires Rust plus cached dependencies. Press F9 once to create a shared controller for both animated tracks. Select a layer and press F3 to inspect its handler, F4 to edit a copy or Space to preview. For the prebuilt version use Status.cmd to locate the approved kit and launch its own FlightStudio.cmd beside vetorim-studio.exe. The tests folder contains a template for packaging.

## score-lamps | Draw live points on the stage

Run `vetorim-studio examples/scoreboard.json --script examples/scoreboard.vts` with VS36 or later and press Space. The drawing adds five colored lamps with dark covers to Flight. After each score update assign `cover1.visible = points < 5;` and repeat for thresholds 10, 15, 20 and 25. This samples one int field against a signed literal at assignment time. Click the sun three times, the basket once and the balloon six times. The empty meter refills on the next balloon click. Press R to restart. Build using `vetorim-cli build examples/scoreboard.json --script examples/scoreboard.vts target/scoreboard.vplay` and run `vetorim-player --replay target/scoreboard.vplay examples/scoreboard.replay` for 94 checks. Use examples/scoreboard-pixels.replay for 45 GPU color checks.

## private-helper | Reuse a group of controller actions

In VS36 see examples/scoreboard.vts. Declare a private function refreshMeter():void after the constructor and before its callers. Put ordinary field updates or scene operations inside. Call refreshMeter() or this.refreshMeter() as a statement after each change to points. The function takes no arguments, cannot reference the listener event, and cannot contain if, return or another helper call. The compiler counts expanded actions in both branches toward 16 per handler. The five-lamp method runs twice in the source for spend, once per branch, and only one branch executes per click.

## scoreboard-kit | Open a ready-to-edit scoring project

In the P44 Windows kit open ScoreboardStudio.cmd for Scoreboard.vproj. Press F4 immediately in design mode. Change the public bonus initializer from 5 to 10 and save a project copy. Press Space to preview and click the sun for two lit lamps. Space returns to design mode. The packaged Scoreboard/Play.exe and Scoreboard-Web/index.html retain the original reward. Export the new project separately to distribute the changed version.

## button-input | Make a clickable control ignore repeated input

Use VS37 with `vetorim-studio examples/controls.json --script examples/controls.vts`. In preview press Left or click the amber pause pad, then press Right or click the green resume pad. Declare a static layer as `public var pausePad:Button;` and register its click handler. Set `pausePad.enabled = false;` to block clicks and shortcuts on the pad and its descendants. Disabled artwork remains visible. Change its appearance separately. A different handler can set `pausePad.enabled = true;`. Restart restores enabled state. Build with `vetorim-cli build examples/controls.json --script examples/controls.vts target/controls.vplay` and verify with `vetorim-player --replay target/controls.vplay examples/controls.replay` for 18 assertions.

## playback-panel | Add pause and resume without hand-writing a controller

In VS38 Windows Studio open examples/flight.json and choose File → Insert playback panel, then File → Create playback controller. Press Space and test Left and Right. The first action is one undoable edit. The second writes a fresh project and attaches the script. For headless creation run `vetorim-studio --starter-controls examples/flight.json target/Controls.vproj` with a new destination. Use an unlinked drawing with one to fourteen animated layers, no arrow assignments and no actions. Keep the eight names in examples/controls.recipe available. Fourteen tracks omit the optional counters.

## named-switches | Use Boolean constants for button input and visibility

In a VS43 workspace, declare `private const OFF:Boolean = false;` and `private const ON:Boolean = true;`. Assign `pausePad.enabled = OFF;` or `amber.visible = this.ON;`. Compare `pausePad.enabled === ON` inside an if statement. From the P44 kit root, choose a fresh output name and run `./vetorim-cli build examples/controls.json --script examples/named-controls.vts switches.vplay`. Run `./vetorim-player --replay switches.vplay examples/controls.replay` and repeat with examples/controls-state.replay. Expect 18 assertions in each replay.

## named-steps | Use a private integer constant in a score meter

In VS42, declare `private const STEP:int = 5;` before `public var bonus:int = STEP;`. Update the counter with `bonus += this.STEP;`. Use `cover1.visible = points < STEP;` to sample a threshold. Constants have no mutable storage and do not appear in the watch. From the P44 kit root, choose a fresh output name and run `./vetorim-cli build examples/scoreboard.json --script examples/named-score.vts named.vplay` then `./vetorim-player --replay named.vplay examples/scoreboard.replay` for 94 checks.

## studio-release | Export a live drawing to both targets with F11

Press F11 in VS45 Studio. On Windows use File → Export for Player and web. Open release-N/project.vplay with Player or release-N/Web/index.html in a browser. The launch directory receives the first free numbered folder. Studio uses unsaved drawing changes and the last accepted script. F5 reloads an external script. A failed reload keeps the old version. Runtime scores and movement start fresh in the export. F7 saves a separate editable copy of a scripted project. F6 still creates only a web page. Use the P44 Windows kit for F11.

## dual-export | Export one project to desktop and web together

With VS44 workspace binaries on PATH, run `vetorim-studio --project examples/controls.json examples/named-controls.vts target/Switches.vproj` and `vetorim-cli export target/Switches.vproj target/Switches-Release`. Choose new destinations. Run `vetorim-player --replay target/Switches-Release/project.vplay examples/controls-state.replay` for 18 assertions. Open target/Switches-Release/Web/index.html in a browser. Keep style.css and player.js beside it. The destination must be outside the source project. In P44 run `./vetorim-cli export Controls.vproj MyRelease` from the kit directory.

## pair-sources | Create an editable .vproj using --project

From a VS41 workspace build, run `target/debug/vetorim-studio --project examples/controls.json examples/controls.vts target/Panel.vproj`. Choose a new folder, even if an existing one is empty. Verify with `target/debug/vetorim-cli check target/Panel.vproj`. Reopen with `target/debug/vetorim-studio target/Panel.vproj`. The drawing and controller remain separate. If a layer is missing, choose the matching recipe and controller before retrying. In the P44 portable kit, use `./vetorim-studio --project examples/controls.json examples/controls.vts MyPanel.vproj` from the kit root. P35b and P36b predate this command.

## reproduce-flight | Rebuild two interactive projects from Flight

Run `python -B docs/rag/search.py --json Controls` or replace Controls with Scoreboard. Use the first workflow record. Start from examples/flight.json. With VS41, create editable.vproj from scene.json and controller.vts before exporting. The project can move to another folder as a unit. Save the recipe, VTS controller and replay in separate files and follow the build commands in the record. Expect 36 assertions for Controls and 94 for Scoreboard. The Controls replay restarts between animation and input checks. In a VS40 workspace, run `cargo test --locked --offline -p vetorim-studio preview_replay` to exercise the same checks in Studio preview. The two controllers reference different layer IDs. Keep each controller with the drawing produced by its recipe.

## inspect-input | Explain why a visible layer is disabled

In the P44 Windows kit open ControlsStudio.cmd to edit Controls.vproj, Controls/Play.exe for standalone playback or Controls-Web/index.html for the web version. In Studio, start in design mode. Select bar1 in design mode at (387, 477). Press Space, Shift+Y and Left. A local value of true with enabled=false by pausePad means the parent blocks the bar. Right restores it. Shift+Y hides the watch. From the Windows kit root run `.\vetorim-player.exe --replay Controls.vplay examples/controls-state.replay` for 18 assertions. Local state uses `local-enabled bar1 true`, inherited input uses `enabled bar1 false` and drawing uses `visible bar1 true`. Visibility and enabled state are independent.

## offline-gallery | Browse the playable examples

Open index.html beside START.md in P44. Follow Play Starlock for the grid game or Play Tidepost for the interactive animation. Use Back to return. Match the card to its .vproj folder to edit scene.json and controller.vts. Keep Gallery and the thirteen -Web folders beside the index. FlightStudio.cmd opens the original unlinked drawing on Windows.

## workspace-launch | Open StarlockStudio.cmd and TidepostStudio.cmd

On Windows open StarlockStudio.cmd or TidepostStudio.cmd from the current source workspace. Both use offline Cargo with a populated cache. Press Space for preview. In Starlock press Up to move the ship. In Tidepost click the sun to reveal the moon. Press Space again and F7 to save a new project-N.vproj copy in the workspace. Reopen that copy before editing its script. The P41 source ZIP includes both launchers. In the P44 portable kit use `./vetorim-studio Starlock.vproj` or `./vetorim-studio Tidepost.vproj` from the kit directory.

## built-in-project | Create an editable game or animation with --template

With the VS47 workspace build, run `target/debug/vetorim-studio --template starlock MyGame.vproj` or `target/debug/vetorim-studio --template tidepost MyHarbor.vproj`. Use a new folder name each time. Studio writes scene.json and controller.vts and exits. Open the game with `target/debug/vetorim-studio MyGame.vproj` and press Space. To change the animation, edit MyHarbor.vproj/controller.vts and set `light.visible = false;` inside dusk. Open `target/debug/vetorim-studio MyHarbor.vproj` and press Space. Click the sun to see the dark tower at night. Export with `target/debug/vetorim-cli export MyHarbor.vproj HarborRelease` to a fresh directory. In P44 run `./vetorim-studio --template starlock MyGame.vproj` or `./vetorim-studio --template tidepost MyHarbor.vproj` from the kit directory. P39 predates this command.

## template-menu | File menu for New Starlock game and New Tidepost animation

In the VS48 Windows workspace build, launch `target/debug/vetorim-studio.exe`. In design mode choose File → New Starlock game or File → New Tidepost animation. Studio creates and opens the first free project-N.vproj in its launch directory. Note the folder name in the status line. Press Space to preview. Use Up in the game or click the sun in the animation. Return to design mode with Space. F4 edits a controller copy, F7 saves a new editable project and F11 exports both Player and web versions. Save unsaved or recovered drawings with S before switching. S saves the drawing alone. Use F7 first to keep the controller with your edits. In the P44 Windows kit open vetorim-studio.exe beside START.md for the same File menu. P39 predates these commands.

## template-reload | Test a controller edit after creating a template

In the P44 Windows kit use File → New Tidepost animation. Note the new project-N.vproj name. Edit its controller.vts in a text editor. In dusk change `light.visible = true;` to `light.visible = false;`. Save the script and press F5 in Studio. Click the sun and check that the tower goes dark. If reload fails, Studio retains the last accepted script. Fix the error and press F5 again before exporting. Return to design mode with Space. F7 saves a new project and F11 exports to release-N. In a VS49 Windows workspace run `cargo test --locked --offline -p vetorim-studio native_template_workflow` to exercise this workflow with hidden menu dispatch.

## grid-step | Move in opposite directions with one signed grid step

Declare `private const STEP:int = 100;` and use `ship.moveBy(-STEP, 0);` for left and `ship.moveBy(0, -this.STEP);` for up. Keep the step aligned with the board spacing. A single minus can negate a named int constant in a mutable int initializer, comparison, assignment, compound update, visibility threshold or movement argument. From VS58, private int declarations with const also accept earlier integer constants and checked arithmetic. Negating a mutable field, a Boolean or the minimum signed integer is a compile error. The literal -2147483648 remains valid. In the grammar, fixed uses a constant member. An intOperand also accepts a mutable int field without a minus sign. The current example requires VS51 for its block comment. P41 includes the uncommented VS50 version. In the VS51 workspace run `target/debug/vetorim-cli build examples/starlock.json --script examples/grid-step.vts target/Grid.vplay` with a fresh output name. Run `target/debug/vetorim-player --replay target/Grid.vplay examples/starlock.replay` for 29 checks. P40 predates this syntax.

## desktop-snapshot | Test Vetorim-Desktop-P41.zip after extraction

Extract Vetorim-Desktop-P41.zip into a fresh folder. After the offline workspace build, run `target/debug/vetorim-studio --template starlock MyGame.vproj` or `target/debug/vetorim-studio --template tidepost MyHarbor.vproj` from the extracted vetorim folder. Choose unused output names. Check the signed movement controller with `target/debug/vetorim-cli check examples/starlock.json --script examples/grid-step.vts`. On Windows with Node and GPU access run `python -B tests/templates.py` to compare both templates with the sources and replay edits. P40 is a separate portable kit and predates signed constant operands.

## block-comments | Multiline comments in Vetorim Script

In VS51, write `/* movement in cells */` between tokens or across lines. The first `*/` closes the comment. Blocks do not nest. A comment separates tokens, so `pub/**/lic` is invalid. The compiler reports an unterminated block at its opening slash. Comments count toward the 65,536-byte source limit. They add no instructions. Use `//` for a single line. P41 and P40 predate block comments. In the current workspace, check the commented example with `target/debug/vetorim-cli check examples/starlock.json --script examples/grid-step.vts`.

## diagnostic-caret | Locate the script error column after a rejected save

In the VS52 Windows workspace build, press F4 in design mode. If Save project copy reports a compiler location, the editor reopens your draft with the caret at that line and column. For example, type `/* note */ broken` on the first line in place of the class declaration. The caret returns to the b in broken. Press Esc to discard this test. A diagnostic without a source location returns to the start. P40 and the P41 source ZIP use line-only navigation.

## check-draft | Check script before saving a controller draft

In the P44 Windows kit or a VS53 Windows workspace build open a scripted project and press F4 in design mode. Select Check script to compile the draft against the current drawing. A missing layer or syntax error appears above the editor. A source location moves the caret to the error. Successful validation keeps the draft open without creating files or changing playback. Editing clears the result. Choose Save project copy to validate again and attach the new controller, or Esc to discard the draft. P40 and P41 predate Check script.

## portable-grid | GridRelease and the portable draft editor

In the P44 kit directory run `./vetorim-studio --project examples/starlock.json examples/grid-step.vts Grid.vproj` with a fresh name. Run `./vetorim-cli export Grid.vproj GridRelease` and `./vetorim-player --replay GridRelease/project.vplay examples/starlock.replay` for 29 checks. The script includes a block comment and declares STEP as 100. Up and left negate STEP. Down and right use the positive value.

Open vetorim-studio.exe in the P44 Windows kit. Choose File → New Tidepost animation and press F4. Replace `light.visible = true;` in dusk with `light.visible = false;`. Select Check script. Validation leaves the draft open and does not save. To test the diagnostic, remove the final semicolon of the changed statement and check again. Restore it, check again and choose Save project copy. Press Space and click the sun. The tower should go dark.

## native-correction | Verify a missing semicolon in the F4 dialog

Run `cargo test --locked --offline -p vetorim-studio native_script_correction` in a VS54 Windows workspace. The test removes a semicolon from a modified template, inserts it at the compiler location and checks again. For the bundled Tidepost controller a missing semicolon after the light assignment in dusk points to the closing brace at line 19, column 5. The parser reports where it expected the terminator. In P44 use Check script and restore the semicolon immediately after the assignment. Save project copy and preview the result with Space.

## preview-timeline | Scrub the Windows preview timeline by dragging

In the VS55 Windows workspace build, open Tidepost and press Space. Drag the gold marker or click the strip under the preview status. Each seek restarts the simulation and pauses at the chosen time. This resets clicks, counters and other runtime changes. Press F to continue or Space to return to editing. A game deadline sets the range first, then the selected animated layer's period, then the longest period. The right edge reaches the deadline or the last millisecond before a loop repeats. Static scenes without a deadline have no strip. The strip is included in the P44 Windows kit.

## destination-markers | Select purple destination markers on the timeline

In the VS56 Windows workspace run `target/debug/vetorim-studio examples/orbit.json`. Select the animated probe and press Space. Purple diamonds on the preview strip show first-cycle destinations of the selected autoplay track. Click a diamond to pause at its exact arrival time. J and L browse adjacent destinations. Space returns to the inspected destination for editing. Clicking away from a diamond seeks freely. Seeking restarts the scene and clears runtime interactions. A deadline hides arrivals at or beyond the end of the round. Overlapping markers favor the nearest center, then the earlier destination. In the P44 Windows kit run `./vetorim-studio examples/orbit.json`.

## fine-seek | Fine millisecond navigation with comma and period

In a VS57 Windows workspace build, open `target/debug/vetorim-studio examples/orbit.json`. Select the probe, press Space and click a purple destination. Press comma to inspect 1 ms earlier or period to inspect 1 ms later. Hold Shift while tapping either key for 10 ms. Each tap restarts the simulation at the new time and pauses, clearing runtime interactions and destination focus. Timing stays within the current timeline, from zero through the deadline or the last millisecond before a loop repeats. F resumes. N advances the live simulation by 100 ms. P43 predates these fine steps.

## constant-arithmetic | Compute grid spacing with checked constant arithmetic

In a VS58 workspace copy of examples/grid-step.vts, replace the STEP declaration with these two lines.

```ts
private const CELL:int = 24;
private const STEP:int = (this.CELL + 1) * 4;
```

The compiler computes 100 before export. Use an earlier private int constant by name or qualify it with this. Multiplication binds more tightly than addition and subtraction. Equal precedence groups from left to right. A single minus can prefix a literal or name. Write `0 - (CELL + 1)` to negate a group. Separate adjacent minus signs with whitespace. Each declaration allows 64 operands and 16 nested pairs of parentheses. Every intermediate result must fit a signed 32-bit integer, so `2147483647 + 1 - 1` fails at the plus sign. Division, mutable fields, Boolean operands and forward references are invalid. VS58 supports these expressions in private int constants. VS59 also accepts them directly in moveBy arguments. Counter updates still take a single operand. P43 needs the original literal declaration.

## movement-formulas | Calculate moveBy axis offsets

In the VS59 workspace, use `private const CELL:int = 24;` in a Starlock controller. Move right with `ship.moveBy(this.CELL * 4 + 4, 0);` or up with `ship.moveBy(0, 0 - (CELL + 1) * 4);`. Each moves one 100-pixel cell. Keep the matching column or row update and edge guard. Each axis accepts its own 64 operands and 16 nested groups. All intermediate operations must fit a signed 32-bit integer. The final offset on each axis must be between -10000 and 10000 inclusive. A mutable score or Boolean cannot set the distance. P43 requires a literal or a signed constant name for each axis.

## formula-grid | Edit Starlock grid-formulas.vts and reopen a scaled copy

Use the VS60 workspace build from the repository root. Choose a fresh folder name.

```powershell
target/debug/vetorim-studio --project examples/starlock.json examples/grid-formulas.vts FormulaGrid.vproj
target/debug/vetorim-studio FormulaGrid.vproj
```

Press Space and then Up. The ship and cockpit move 100 pixels together. Return to design mode with Space. In FormulaGrid.vproj/controller.vts change `SCALE:int = 4` to `SCALE:int = 3` and save. Press F5 in Studio to reload and preview. Up now moves 75 pixels. The board still uses 100-pixel cells, so use this shorter step only to inspect the effect. Press Space and F7 to save a separate project-N.vproj in the launch folder. Reopen that numbered folder in Studio to verify the shorter step.

In the original FormulaGrid project restore 4, reload with F5 and press Up to confirm alignment. Press Space and F11 to create a new release-N folder for Player and web. A failed F5 keeps the last accepted code in memory. Fix the error and retry before copying or exporting. P43 predates the formulas.

## portable-formulas | GridStudio.cmd and fine timing in P44

Open GridStudio.cmd in the P44 Windows kit. Press Space and Up to move one cell. Return to design mode with Space. Press F7 and reopen the numbered project copy before changing controller.vts. Change SCALE from 4 to 3 and press F5 to preview a 75-pixel step. Restore 4 and press F5 before playing the full game on the 100-pixel grid.

For fine timing run `./vetorim-studio examples/orbit.json` from the kit folder. Select the probe, press Space and click a purple diamond. Tap comma or period to seek backward or forward by 1 ms. Hold Shift for 10 ms. Seeking resets runtime interactions. F resumes playback.

## studio-command-bar | Windows Design and Preview command bar

In the VS61 Windows workspace build, run `target/debug/vetorim-studio examples/empty.json`. The Design bar sits above the stage. Click Rectangle and Ellipse, then Undo and Redo. Select an object and use Fill to choose its color. Script opens the controller editor for an attached script. Preview switches to playback. Click Pause, then +100 ms to step forward. Rewind pauses at the start and Restart runs from the start. Watch cycles through script fields. Input shows input state for the selected layer. Edit returns to the drawing. Export writes a new Player and web release. Release on the same button to activate it. Move away before releasing to cancel. P44 predates the command bar.

## object-properties | Properties panel and local coordinates

In the VS62 Windows workspace run `target/debug/vetorim-studio examples/starlock.json`. Select the ship’s cockpit. Properties shows the ellipse named cockpit, its parent ship, the fill swatch and local coordinates X 18 and Y -20. The initial stage position is X 81 and Y 384. Use the minus and plus buttons beside X or Y for a one-pixel change. Width and Height use ten-pixel steps, limited to 1 through 10000. Fill opens the color picker. Rename changes the layer ID. Undo and Redo work for these edits. Click another object or press Tab to refresh the selection. During Preview, return to Edit to change properties. Press S to save a separate drawing. The P44 kit predates this panel.

## layer-tree | Select covered objects in the Layers panel

Open `target/debug/vetorim-studio examples/starlock.json` in the VS63 Windows workspace. In Design, use Layers below Properties to select a covered object. The six rows on each page show parents before their children and frontmost siblings first. A small indent marks a child. Page arrows select the first row on the adjacent page. Clicking a row highlights it and refreshes Properties. Selecting on the stage or pressing Tab also brings the selection into view. The list follows the hierarchy while the source retains paint order. Use Shift+P for the parent and Shift+C for the frontmost child. Press U to detach and Ctrl+Z to undo. Layer selection alone does not change the drawing. The panel is hidden during Preview. P44 predates the layer tree.

## visual-retiming | Drag keyframes to retime motion destinations

In the VS64 Windows workspace, open `target/debug/vetorim-studio examples/orbit.json`. Select probe in Layers. In Design, click a diamond below the stage to select a motion destination. Drag the first marker right until the timing label reads 1800 / 4800 ms. Release to apply, or press Esc during the drag to cancel. The other destinations remain at 2400 and 3600 ms. The probe returns to its start at 4800 ms. The drawing and path stay fixed. The editor snaps to available integer weights and shows the resulting time while dragging. The two adjacent legs must each retain positive duration. Dense markers can overlap. Use J and L to select adjacent stops and 8 or 9 to adjust their weights separately. Ctrl+Z undoes one drag. Press S to save a new drawing or F11 to export. Preview clicks still seek without editing. P44 predates visual retiming.

## syntax-overlay | Script syntax highlighting and error underline

In the VS65 Windows workspace open `target/debug/vetorim-studio examples/starlock.json --script examples/grid-formulas.vts`. Choose Script or press F4. Keywords, types, decimal numbers and comments use distinct colors. Remove a semicolon and choose Check script. Read the diagnostic above the editor and look for the red mark at the reported position. The next edit clears the mark. Restore the semicolon and check again before choosing Save project copy. Cancel leaves the accepted controller unchanged. Colors are a reading aid. The compiler decides validity. Selected text and non-ASCII characters retain their native styling. Highlighting skips rows over 65535 UTF-16 units and drafts over 131072 units. The compiler still enforces the 65536-byte script limit. P44 predates the color overlay.

## reusable-components | Insert a reusable probe.vcomp from a component library

Use the VS66 Windows workspace. Open `target/debug/vetorim-studio examples/empty.json` and choose File → Insert component. Select examples/probe.vcomp twice. Each copy contains a moving probe with a port and lens. The second root starts 24 pixels farther right and down. In Preview click the left side of the first probe to pause it. The second continues. Return to Design, select a root in Layers and drag it to position the group. Ctrl+Z undoes one insertion or edit. Save the drawing with S or export both targets with F11.

To build your own library, select a root and choose File → Save selection as component. Pick a fresh .vcomp filename in a folder you manage. The copy keeps descendants, paint order, motion and self-contained click actions. It omits the surrounding scene, external controller and global key bindings. References outside the group are rejected. A scene with an attached controller accepts visual components without inline click actions. Insertion generates fresh IDs and selects the root. Editing a copy leaves the library file and other copies unchanged. P44 predates the library.

From the workspace root use fresh output names.

```powershell
target/debug/vetorim-studio --insert-component examples/empty.json examples/probe.vcomp One.json
target/debug/vetorim-studio --insert-component One.json examples/probe.vcomp Pair.json
target/debug/vetorim-cli check Pair.json
target/debug/vetorim-cli build Pair.json Pair.vplay
target/debug/vetorim-cli web Pair.vplay PairWeb
```

## vs67-browser | BrowserCheck.cmd and six real Chromium template replays

Run BrowserCheck.cmd from the Windows workspace with Rust, cached Cargo dependencies, Python, Node 22 and Chrome or Edge installed. The launcher builds offline, prefers Chrome in Program Files and uses Edge if Chrome is absent. For another installed Chromium path, build the debug workspace and run `python -B tests/templates.py --browser "C:\path\to\browser.exe"`. Each launch has a 15-second timeout. Keep browser security settings unchanged.

Expect six passes totaling 92 assertions. Two independent component instances and retimed Orbit contribute four each. Starlock contributes 40 and Tidepost 42 including 22 Canvas pixel reads across the two projects. The edited versions check one changed behavior each, a reversed arrow binding and a lamp that turns off at dusk. The suite drives synthetic DOM events on a deterministic clock. It does not assess manual interaction or performance.

A successful run writes a fresh target/VS67-*.json with UTC time, executable name, full product version, browser user agent, counts and SHA-256 digests of exported files and check scripts. The executable version is read before and after testing because the browser user agent may show only the major version. Treat reports as local evidence, not signed attestations. A failure does not invalidate or replace an older report. Check the current output path. Without --browser the template suite only exercises Player and Node and creates no browser report. Run `python -B tests/templates.py --verify-report target/VS67-NAME.json` using the actual filename to compare the six results with newly generated files. A match checks consistency only. It cannot authenticate a browser run.

## typed-arrays | Inventory with Array<int> and items.length

Run `target/debug/vetorim-studio examples/flight.json --script examples/inventory.vts` from the VS68 workspace. In Preview click the sun twice for scores 7 and 9. Click the basket to spend two points. Restart and click the sun to see 7 again. The private array holds a growth amount and a balance. Declare `private var items:Array<int> = [1, 2 * 3];` and use `items[0]++;` or an int constant index. Length is fixed and read-only. Use up to 32 int fields and elements in total. Dynamic indexing is unavailable in VS68. The VS66 Studio cannot compile this syntax.

Build with `target/debug/vetorim-cli build examples/flight.json --script examples/inventory.vts inventory.vplay` using a fresh output. Run `target/debug/vetorim-player --replay inventory.vplay examples/inventory.replay` for nine assertions.

## number-constants | fractional.vts and Math.round pixel movement

Open the VS69 workspace with target/debug/vetorim-studio examples/flight.json --script examples/fractional.vts. Preview and press Right. Each press applies a relative offset of (8, -4) in addition to timeline motion. The controller scales three units by 2.5, computes a rise of -3.75 and explicitly rounds each distance. Math.round(-1.5) is -1. Math.floor and Math.ceil select lower and upper integer bounds. Constants support finite decimal arithmetic with +, -, * and /. Use earlier int or Number constants. Avoid mutable operands and implicit conversion. The stage still uses integer pixels. Build with target/debug/vetorim-cli build examples/flight.json --script examples/fractional.vts fractional.vplay in a fresh location. Run target/debug/vetorim-player --replay fractional.vplay examples/fractional.replay for eight assertions at deterministic times.

## live-indices | carousel.vts and a variable cursor

From a VS70 workspace run target/debug/vetorim-studio examples/flight.json --script examples/carousel.vts. In Preview click the sun three times to see scores 4, 7 and 10. The controller updates items[cursor] += bonus[cursor] before advancing cursor. A fourth click skips both out-of-range accesses, keeps score 10 and advances cursor to 4. Click the basket twice to return to slot 2 with score 9. Use an int field and a nonempty Array<int>. VS70 limits variable indices to integer updates. VS72 adds moveBy axes. Constant indexing and length remain available in their earlier contexts. Restart resets every slot. Build with target/debug/vetorim-cli build examples/flight.json --script examples/carousel.vts carousel.vplay using a fresh filename. Run target/debug/vetorim-player --replay carousel.vplay examples/carousel.replay for 16 assertions. A VS66 Player cannot read indexed instructions.

## live-number | odometer.vts and mutable Number fields

In the VS71 workspace run target/debug/vetorim-studio examples/flight.json --script examples/odometer.vts. Preview and click the sun four times to accumulate one unit. The basket subtracts a quarter. Restart and click the basket twice. At -0.5, nearest is 0, lower is -1 and upper is 0. Use private var distance:Number = 0.0; then distance += 0.25; and nearest = Math.round(distance); with nearest declared as a public int. The source of a live update can be one Number field or a constant expression. A live division by zero skips just that operation. Up to 32 private Number fields are separate from integer storage.

Build with target/debug/vetorim-cli build examples/flight.json --script examples/odometer.vts odometer.vplay using a fresh name. Run target/debug/vetorim-player --replay odometer.vplay examples/odometer.replay for 13 checks. Use a VS71 or later Player. Live Number fields do not yet give the stage subpixel coordinates.

## runtime-axes | steps.vts with live moveBy distances

In the VS72 workspace open target/debug/vetorim-studio examples/flight.json --script examples/steps.vts. In Preview press Right twice. The envelope follows its timeline with extra displacements (12, -1) then (-5, -2). The third step exceeds 10000 pixels and the fourth has no array element. Both skip movement and still advance cursor. Restart resets the sequence. Write envelope.moveBy(offsets[cursor], Math.round(rise)); with a private Array<int>, an int cursor and a Number field for rise. Either axis accepts a constant expression, one int field or element, or a rounded Number field. Live distances cannot be combined in a larger expression yet.

Build with target/debug/vetorim-cli build examples/flight.json --script examples/steps.vts steps.vplay using a new filename. Run target/debug/vetorim-player --replay steps.vplay examples/steps.replay for 12 deterministic checks.

## fraction-array | vector-step.vts with Array<Number> velocity

Run target/debug/vetorim-studio examples/flight.json --script examples/vector-step.vts in the VS73 workspace. Press Space to preview and Right repeatedly. The private velocity array starts with 1.25 and -1.5. Each input applies rounded distances and then increases horizontal velocity by 0.5 and decreases vertical velocity by 0.25. Keep the fractional values in Array<Number>. Use Math.round(velocity[X]) for the integer stage. Use literal indices or int constants in VS73. Number fields and elements share 32 slots independently of Array<int>. Restart restores both arrays.

Build with target/debug/vetorim-cli build examples/flight.json --script examples/vector-step.vts vector-step.vplay using a fresh file. Run target/debug/vetorim-player --replay vector-step.vplay examples/vector-step.replay for 11 assertions.

## stride-array | stride.vts and dynamic fractional indices

From VS74 run target/debug/vetorim-studio examples/flight.json --script examples/stride.vts. Preview with Space. Press Right three times to add 2, 3 and 5 horizontal pixels to the envelope track. A fourth press skips movement and advances cursor. Left moves the cursor back and changes the gain mode. The script uses steps[cursor] += gain[mode]; and envelope.moveBy(Math.round(steps[cursor]), -1); with two Array<Number> fields and two int cursors. Read and write indices are checked independently. An invalid one skips just the current operation. Restart restores the original fractions.

Build with target/debug/vetorim-cli build examples/flight.json --script examples/stride.vts stride.vplay at a fresh path. Run target/debug/vetorim-player --replay stride.vplay examples/stride.replay for 20 checks.

## array-methods | palette-steps.vts with reverse() and fill(value)

Run target/debug/vetorim-studio examples/flight.json --script examples/palette-steps.vts in the VS75 workspace. In Preview press Right twice to reverse both arrays and restore their order. Press Left to fill each from its middle value. Right now preserves the repeated offsets (4, 3). Restart restores the original arrays. Use steps.reverse(); and steps.fill(steps[cursor]); in handlers or helpers. Both modify the array in place. Match the argument to the element type. An invalid live index skips the fill without altering the destination.

Build with target/debug/vetorim-cli build examples/flight.json --script examples/palette-steps.vts palette-steps.vplay in a fresh location. Run target/debug/vetorim-player --replay palette-steps.vplay examples/palette-steps.replay for 17 assertions.

## bounded-array | trail.vts and Array.withCapacity

Run target/debug/vetorim-studio examples/flight.json --script examples/trail.vts in the VS76 workspace. In Preview press Right twice then Up to reverse two pairs of offsets. Left pops one pair. Down clears the trail. Right appends again. Use private var steps:Array<int> = Array.withCapacity(3); and steps.push(2); in a handler. Use steps.length for the current size and steps.capacity for the limit. A full push and empty pop do nothing. Read steps[cursor] with an int field. Keep one spare int slot for each dynamic length. Number arrays accept fractional pushes.

Build with target/debug/vetorim-cli build examples/flight.json --script examples/trail.vts trail.vplay in a fresh location. Run target/debug/vetorim-player --replay trail.vplay examples/trail.replay for 28 assertions.

## undo-steps | undo-steps.vts with typed pop results and constant indices

Run target/debug/vetorim-studio examples/flight.json --script examples/undo-steps.vts in the VS77 workspace. Press Space, Right twice and Left twice. The envelope returns to (100, 82). Use removed = steps.pop(); to recover an int and lastLift = lifts.pop(); to recover a Number. Check length first because an empty pop leaves the scalar unchanged. Read steps[0] or steps[this.FIRST] while the array has elements. A constant index must fit the capacity and costs one shared int slot per distinct index.

Build with target/debug/vetorim-cli build examples/flight.json --script examples/undo-steps.vts undo-steps.vplay in a fresh location. Run target/debug/vetorim-player --replay undo-steps.vplay examples/undo-steps.replay for 27 assertions.

## live-formula | acceleration.vts with live Number expressions

Run target/debug/vetorim-studio examples/flight.json --script examples/acceleration.vts in the VS78 workspace. Press Space and Right three times to reach (105, 75). Use speed += acceleration * dt; and distance += speed * dt; with scalar Number fields. Use Math.round(speed * dt) for a movement axis. Up checks failed calculations and Left reverses velocity. A missing sample or division by a live zero skips the whole instruction. Number supports binary64 values independent of arrays. See examples/odometer.vts for a scalar-only controller.

Build with target/debug/vetorim-cli build examples/flight.json --script examples/acceleration.vts acceleration.vplay in a fresh location. Run target/debug/vetorim-player --replay acceleration.vplay examples/acceleration.replay for 27 assertions.

## speed-limit | speed-limit.vts with Math.abs Math.min Math.max

Run target/debug/vetorim-studio examples/flight.json --script examples/speed-limit.vts in the VS80 workspace. Press Space, Right three times and Left twice. Right clamps speed before moving and Left brakes from recorded samples. Use speed = Math.min(LIMIT, Math.max(-LIMIT, speed)); to limit both directions. Convert the magnitude to an integer with Math.ceil(Math.abs(speed)). A missing sample skips the affected instruction. Keep each live formula within 255 compiled steps after constant folding.

Build with target/debug/vetorim-cli build examples/flight.json --script examples/speed-limit.vts speed-limit.vplay in a fresh location. Run target/debug/vetorim-player --replay speed-limit.vplay examples/speed-limit.replay for 22 assertions.

## sun-clock | sun-clock.vts with Event.ENTER_FRAME and TimerEvent.TIMER

Run target/debug/vetorim-studio examples/flight.json --script examples/sun-clock.vts in the VS81 workspace. Press Space to preview. Right freezes the moving sun while the timer keeps counting. Press F to pause all simulation and R to restart. Use sun.addEventListener(Event.ENTER_FRAME, animate); with an Event parameter for 20 ms frames. Use badge.addEventListener(TimerEvent.TIMER, sample, 60); with a TimerEvent parameter. One listener per object. The sun runs before the badge in scene order. Only click listeners can bind keys.

Build with target/debug/vetorim-cli build examples/flight.json --script examples/sun-clock.vts sun-clock.vplay in a fresh location. Run target/debug/vetorim-player --replay sun-clock.vplay examples/sun-clock.replay for 51 assertions. A long advance processes periodic events at the first 250 boundaries of 20 ms each. It skips later periodic events without replaying them on the next update. Motion and the scene clock advance through the full interval. One-shot cues still run unless the scene has ended.

## fractional-condition | shuttle.vts with Number comparisons

Run target/debug/vetorim-studio examples/flight.json --script examples/shuttle.vts in the VS82 workspace. Press Space to watch the sun shuttle between x positions 675 and 681. Compare progress >= bounds[1] and velocity > 0 before reversing velocity. Use a Number field, a statically addressed fixed Number element or a constant expression on the right. The Right key records visits at zero. Both signed zeros compare equal.

Build with target/debug/vetorim-cli build examples/flight.json --script examples/shuttle.vts shuttle.vplay in a fresh location. Run target/debug/vetorim-player --replay shuttle.vplay examples/shuttle.replay for 20 assertions.

## launch-state | launch-state.vts with String fields and Unicode length

Run target/debug/vetorim-studio examples/flight.json --script examples/launch-state.vts in the VS83 workspace. Press Space, Right and Left. Use Y to inspect phase and message. Up restores the saved message and Ready phase. Use private var phase:String = "Ready"; then phase = "Running"; in a handler. Use message += phase; for text append and letters = message.length; for Unicode scalar count. Values hold 1024 UTF-8 bytes. Text comparisons are exact.

Build with target/debug/vetorim-cli build examples/flight.json --script examples/launch-state.vts launch-state.vplay in a fresh location. Run target/debug/vetorim-player --replay launch-state.vplay examples/launch-state.replay for 19 assertions.

## numeric-locals | local-steps.vts with numeric local variables

Run target/debug/vetorim-studio examples/flight.json --script examples/local-steps.vts in the VS84 workspace. Press Space then Right three times. A local int index and local Number displacement read array elements. The third press skips invalid reads and contributes zero movement. Press Left to rewind. Write var index:int = cursor; and var dy:Number = heights[index] * 2; in an action block. Use locals without this and initialize each before reading it.

Build with target/debug/vetorim-cli build examples/flight.json --script examples/local-steps.vts local-steps.vplay in a fresh location. Run target/debug/vetorim-player --replay local-steps.vplay examples/local-steps.replay for 20 assertions.

## numeric-helpers | scaled-steps.vts with typed parameters and return values

Run target/debug/vetorim-studio examples/flight.json --script examples/scaled-steps.vts in the VS85 workspace. Press Space and Right twice, then Left. Use private function scale(value:Number, factor:Number):Number { return value * factor; } before a handler. In that handler write var distance:Number = scale(steps[cursor], 2);. Call void helpers as separate statements. Changing the int parameter dx inside draw leaves the caller value unchanged. Use intermediate locals instead of nesting calls.

Build with target/debug/vetorim-cli build examples/flight.json --script examples/scaled-steps.vts scaled-steps.vplay in a fresh location. Run target/debug/vetorim-player --replay scaled-steps.vplay examples/scaled-steps.replay for 19 assertions.

## bounded-for | path-sum.vts with bounded for loops

Run target/debug/vetorim-studio examples/flight.json --script examples/path-sum.vts in the VS86 workspace. Press Space, Right, Up, Right and Left. Use for (var i:int = 0; i < offsets.length; i++) { dx += offsets[i]; } to sum int array elements. The limit is read once. A live limit outside 0 through 32 skips the loop. Keep the cursor read-only and do not nest loops.

Build with target/debug/vetorim-cli build examples/flight.json --script examples/path-sum.vts path-sum.vplay in a fresh location. Run target/debug/vetorim-player --replay path-sum.vplay examples/path-sum.replay for 19 assertions.

## local-position | local-position.vts with fractional coordinates

Run target/debug/vetorim-studio examples/flight.json --script examples/local-position.vts in the VS87 workspace. Press Right to move the parent and place the basket. Let the sun drift by 0.25 per frame. Press Left to read basket.y into a scalar Number including its track displacement and excluding its parent. Set basket.y = height + 2.5 to change the offset. Drawing and picking round offsets to integer pixels.

Build with target/debug/vetorim-cli build examples/flight.json --script examples/local-position.vts local-position.vplay in a fresh location. Run target/debug/vetorim-player --replay local-position.vplay examples/local-position.replay for 19 assertions.

## fade | fade.vts and inherited alpha

Run target/debug/vetorim-studio examples/flight.json --script examples/fade.vts in the VS88 workspace. Press Right twice and Left once. Read local opacity with var amount:Number = basket.alpha; and change it with `basket.alpha = 0.5;`. Parent opacity multiplies each child. Alpha zero keeps click handling active.

Build with target/debug/vetorim-cli build examples/flight.json --script examples/fade.vts fade.vplay in a fresh location. Run target/debug/vetorim-player --replay fade.vplay examples/fade.replay for 14 assertions. Use examples/fade-pixels.replay on a GPU for eight color checks.

## affine-geometry | Affine geometry and inverse picking

VS89 supplies Rust geometry for future display transforms. A parent at (100, 30) with horizontal scale 2 and clockwise rotation 90 degrees takes the child origin (5, 3) to (97, 40). Scale first, rotate next and translate last. A collapsed parent prevents inverse picking throughout its subtree. Run cargo test --locked -p vetorim-core -p vetorim-display --lib for the geometry examples. VS89 scripts still use x, y and alpha only for numeric display properties.

## native-transform | Native transformed rendering and input

In VS90 Rust code, pass Transform { rotation: 90.0, scale_x: 2.0, scale_y: 1.0 } to Engine::set_transform with an object ID. Check the Boolean result. A child at (20, 0) under this parent at (100, 100) moves to (100, 140). Clicks use the inverse matrix. Overlap uses the world bounding boxes. Restart restores the authored transform, which defaults to identity. Run cargo test --locked -p vetorim-engine transformed_stage_interaction. This increment exposes the Rust runtime API only.

## pivot | pivot.vts with rotation scaleX scaleY

Run target/debug/vetorim-studio examples/flight.json --script examples/pivot.vts in the VS91 workspace. Press Right to turn the parent 90 degrees and move the basket origin to (290, 175). Press Left to reflect the basket. Press Up to collapse it upon overlap. Use `event.currentTarget.rotation += 90;` and `basket.scaleY *= -1;`. Read a local Number before calculating with the property. Negative scales mirror about the local origin.

Build with target/debug/vetorim-cli build examples/flight.json --script examples/pivot.vts pivot.vplay in a fresh location. Run target/debug/vetorim-player --replay pivot.vplay examples/pivot.replay for 22 assertions. Use examples/pivot-pixels.replay for six GPU checks.

## twin-drift | twin-drift.vts typed instances with extends and new

Run target/debug/vetorim-studio examples/flight.json --script examples/twin-drift.vts in the VS92 workspace. Press Right twice and Left once. Drift extends Motion. Declare each object with its own initializer such as `private var east:Drift = new Drift();`. Changes to east.speed leave west.speed at 1.25. Each numeric field consumes one slot per instance. Restart resets both objects.

Build with target/debug/vetorim-cli build examples/flight.json --script examples/twin-drift.vts twin-drift.vplay in a fresh location. Run target/debug/vetorim-player --replay twin-drift.vplay examples/twin-drift.replay for 23 assertions.

## flight-crew | flight-crew.vts inherited instance methods

Run target/debug/vetorim-studio examples/flight.json --script examples/flight-crew.vts in the VS93 workspace. Right calls the inherited leader.step() and then leader.accelerate(). Left advances the partner without accelerating it. A public zero-argument void method can use this.distance += this.speed; with matching Number fields. Each update counts toward the caller's instruction budget.

Build with target/debug/vetorim-cli build examples/flight.json --script examples/flight-crew.vts flight-crew.vplay in a fresh location. Run target/debug/vetorim-player --replay flight-crew.vplay examples/flight-crew.replay for 20 assertions.

## closed-contour | Closed contour geometry and Bezier handles

VS94 introduces a Rust geometry model. Use ClosedPath::new with 3 through 32 knots. A corner has both controls at its anchor. For a curve, edit the outgoing control of the first knot or the incoming control of the next knot. Use ClosedPath::edited and retain the original on error. A local x coordinate of 2500 maps to 50 pixels in a 200-pixel-wide shape. Run cargo test --locked -p vetorim-core --lib to verify geometry. VS94 alone adds no new scene syntax.

## harbor-path | harbor.json custom path and sail reflection

Run target/debug/vetorim-studio examples/harbor.json --script examples/harbor.vts in the VS95 workspace. Click the sail at (460, 260) and click its reflection at (340, 260). Right also changes tack. A shape with a path uses 3 through 32 rows of [x, y, incomingX, incomingY, outgoingX, outgoingY]. Keep every coordinate in 0 through 10000. Place both handles on an anchor for a corner. The last row connects to the first. The hull and sail include curves.

Check with target/debug/vetorim-cli check examples/harbor.json --script examples/harbor.vts. Build with target/debug/vetorim-cli build examples/harbor.json --script examples/harbor.vts harbor.vplay in a fresh location. Run target/debug/vetorim-player --replay harbor.vplay examples/harbor.replay for nine assertions. Use examples/harbor-pixels.replay for nine GPU samples.

## studio-pen | Studio pen tool and Bezier drawing

Run target/debug/vetorim-studio examples/empty.json in the VS96 workspace. Press Z or choose Shape > Pen tool or close path on Windows. Click (100, 100), drag from (300, 100) to (340, 160), then click (300, 300) and (100, 300). Press Enter or Z to commit. The translucent preview becomes a filled path. Use Ctrl+Z and Ctrl+Y to undo and redo. Press S to save after closing.

While drawing, Backspace removes the last anchor, the arrows nudge it one pixel, and C resets its handles to a corner. Esc cancels. Use 3 to 32 anchors and avoid crossings. Fix an invalid draft before closing. Recovery only stores closed paths.

## studio-vertices | Studio vertex editing and Bezier control points

Run target/debug/vetorim-studio examples/harbor.json --script examples/harbor.vts in the VS97 workspace. Click (460, 260) to select the sail. In Design press Y or choose Shape > Edit path points. Drag the incoming handle from (460, 140) to (480, 160). Press Enter to apply. Press Space to preview, then click the sail to test its reflection.

Tab selects the next anchor and Shift+Tab the previous one. Keys 1, 2 and 3 select the anchor, incoming handle and outgoing handle. Use arrows for fine adjustments. C resets the current anchor to a corner. R reverts the open draft. Esc cancels. Keep the controls inside the original layer box. Recovery saves committed edits only.

## glass-opacity | Glass.json layer opacity and transparency

Run target/debug/vetorim-studio examples/glass.json --script examples/glass.vts in VS98. In Design select pane and press [ or ] for ten percentage points per step. The Windows Shape menu offers both commands. Recipes accept select-id pane followed on the next line by opacity 37. Use an integer from 0 through 100. Undo any changes before testing the original.

Press Space and click (300, 200). Both shapes disappear. Press R to restore 60 percent on pane and 50 percent on glint. The child paints at 30 percent. A transparent layer still receives clicks.

Check with target/debug/vetorim-cli check examples/glass.json --script examples/glass.vts. Build with target/debug/vetorim-cli build examples/glass.json --script examples/glass.vts glass.vplay in a fresh location. Run target/debug/vetorim-player --replay glass.vplay examples/glass.replay for nine assertions.

## prism-gradient | Prism linear gradients with horizontal and vertical color stops

Run target/debug/vetorim-studio examples/prism.json --script examples/prism.vts in the VS99 workspace. Press Space and click (450, 150). The blue tile turns clockwise. Its horizontal gradient now runs from top to bottom. The separate vertical bar stays at 60 percent opacity. Press R to restore the scene.

Set color to #0028F0 and add "gradient":{"axis":"horizontal","end":"#A028F0"} on a layer. Use vertical for top to bottom. Remove gradient for solid color. Both stops follow alpha and the local transform.

Check with target/debug/vetorim-cli check examples/prism.json --script examples/prism.vts. Build with target/debug/vetorim-cli build examples/prism.json --script examples/prism.vts prism.vplay in a fresh location. Run target/debug/vetorim-player --replay prism.vplay examples/prism.replay for six assertions.

## studio-gradient-edit | Studio gradient editing in Design and recipes

Open target/debug/vetorim-studio examples/prism.json --script examples/prism.vts in VS100. Select the tile in Design. Press Shift+I to change its end color or I for the start. Windows opens a picker. In the experimental Linux UI enter six hex digits and press Enter or Esc to cancel. Press Shift+H for the other axis or Shift+O to remove the second stop. Ctrl+Z undoes one change.

For a Studio recipe put select-id tile on one line and gradient vertical A028F0 on the next. Use gradient horizontal 00AAFF for a left-to-right gradient. Use gradient off to restore solid paint. Do not include a hash before recipe colors. Opacity remains independent.

## capsule-import | Capsule SVG import as editable layers

In Windows Studio Design choose File > Import SVG... and open examples/capsule.svg in an empty scene. Undo removes all eight imported layers together. Redo restores them. Use solid #RRGGBB fills and integer rectangles, circles, ellipses or polygons. Use a 900 by 540 viewport. Convert unsupported graphics before importing. Avoid duplicate IDs.

Run target/debug/vetorim-studio --import-svg examples/empty.json examples/capsule.svg capsule.json using a new output. Check with target/debug/vetorim-cli check capsule.json --script examples/capsule.vts. Run target/debug/vetorim-studio capsule.json --script examples/capsule.vts and press Space. Click (440, 244) or press Right to move the moon. Build with target/debug/vetorim-cli build capsule.json --script examples/capsule.vts capsule.vplay and run target/debug/vetorim-player --replay capsule.vplay examples/capsule.replay for seven assertions.

## drop-cubic-import | Drop SVG cubic path import and handle editing

Use a single closed path with explicit absolute M, L and C commands, integer coordinate pairs and a final Z. Import examples/drop.svg through File > Import SVG in Windows Studio Design. Press Y, then 2 and Right to move the incoming handle of the first anchor. Enter applies the edit. Undo before running the original example.

Run target/debug/vetorim-studio --import-svg examples/empty.json examples/drop.svg drop.json using a new output. Check with target/debug/vetorim-cli check drop.json --script examples/drop.vts. Run target/debug/vetorim-studio drop.json --script examples/drop.vts and press Space. Click (400, 100) or press Right to move the drop. Build with target/debug/vetorim-cli build drop.json --script examples/drop.vts drop.vplay and run target/debug/vetorim-player --replay drop.vplay examples/drop.replay for eight assertions.

## lamps-groups | Lamps display groups and parent click routing

Run target/debug/vetorim-studio examples/lamps.json --script examples/lamps.vts in VS103. Press Space. Click (350, 240) between the lamps to toggle the pair from the background panel. Click the panel again to restore them. Click the cyan lamp at (460, 240) to shift both lights right. Press R to restart.

A group uses shape "group", an id, pos, size and color. Assign parent on the children. Group color is ignored. Its box has no direct hit area. The cyan lamp combines the 80 percent rack and 50 percent dimmer for 40 percent opacity. Select a group in Layers or with Shift+P on its child.

Check with target/debug/vetorim-cli check examples/lamps.json --script examples/lamps.vts. Build with target/debug/vetorim-cli build examples/lamps.json --script examples/lamps.vts lamps.vplay at a fresh destination. Run target/debug/vetorim-player --replay lamps.vplay examples/lamps.replay for 18 assertions.

## studio-group-layers | Studio grouping siblings and ungrouping

Run target/debug/vetorim-studio examples/prism.json --script examples/prism.vts in VS104. In Design select the tile at (450, 150). Press Shift+M and click the bar at (140, 150). Enter creates a group and selects it. Press Shift+Right to move both, then Shift+U to ungroup. Undo reverses one transaction. Space outside Group mode starts preview.

In Group mode use Tab or the Layers panel to focus and Space to toggle membership. The plus sign indicates membership. Esc cancels. Use only siblings. For recipes put group duo tile bar on a line to create a named group. Later use select-id duo followed on another line by ungroup. A group with motion, actions, a gradient, rotation, scaling or nondefault opacity must be made neutral before ungrouping. Keep the controller attached to check references.

## vane-transforms | Vane authored rotation and mirrored scale

Run target/debug/vetorim-studio examples/vane.json --script examples/vane.vts in the VS105 workspace. Start preview with Space. Click the turquoise blade at (420, 300) to read the hub's initial rotation and scales and return it to identity. Restart to restore the vertical blade.

Use select-id hub and transform 90 150 -50 on separate recipe lines for 90 clockwise degrees, 150 percent horizontal scale and a vertical reflection at half size. Use transform reset for identity. In JSON set angle, scale_x_percent and scale_y_percent. Use whole degrees within +/-3600 and signed percentages with magnitude 10 through 1000. Reset transforms before editing motion targets or moving children across rotated or scaled parents. VS114 supports transformed path vertices.

Check with target/debug/vetorim-cli check examples/vane.json --script examples/vane.vts. Build with target/debug/vetorim-cli build examples/vane.json --script examples/vane.vts vane.vplay at a fresh destination. Run target/debug/vetorim-player --replay vane.vplay examples/vane.replay for 13 assertions.

## studio-transform-handles | Studio transform handles and mirror shortcuts

Open target/debug/vetorim-studio examples/vane.json --script examples/vane.vts in VS106. Click the blade at (420, 300), release and use Shift+P to select hub. Press Shift+F in Design. Press R for identity. Drag the top handle from (400, 144) to (456, 200) to turn clockwise by 90 degrees. Drag the right handle 50 pixels right and the bottom handle 50 pixels up. Press Y to mirror vertically. This recreates the saved pose. Press X to reflect horizontally too.

Use 1, 2 or 3 for rotation, horizontal scale or vertical scale. Right or Up adds one degree or percentage point. Left or Down subtracts one. X and Y flip signs. Invalid changes keep the last valid preview. Enter applies all changes together. Esc cancels. Save after applying. The handles stay on screen even if the pivot is outside the stage.

## marquee-lettering | Marquee single-line vector lettering

Open target/debug/vetorim-studio examples/marquee.json --script examples/marquee.vts in VS107. Press Space. Clicking the center of the O at (450, 270) increments gaps. Click the left stroke at (410, 270) to slide the sign 40 pixels right and increment letters. Click (450, 270) again to hit the moved stroke.

Use "shape":{"text":"GO!"} in the object. Include id, pos, size and color. Use 1 to 48 characters including at least one visible character. Choose A-Z, 0-9, spaces or . , ! ? : + - /. For square cells use width (6 times the character count minus 1) times the cell size and height 7 times the cell size. A three-character label with ten-unit cells needs 170 by 70. Standard position, scale, rotation, opacity and fills apply. Save JSON to keep text editable. SVG contains outlines.

Check with target/debug/vetorim-cli check examples/marquee.json --script examples/marquee.vts. Build with target/debug/vetorim-cli build examples/marquee.json --script examples/marquee.vts marquee.vplay at a fresh destination. Run target/debug/vetorim-player --replay marquee.vplay examples/marquee.replay for 11 assertions.

## studio-edit-text | Studio add text and edit text commands

Open target/debug/vetorim-studio examples/marquee.json --script examples/marquee.vts in VS108 on Windows. In Design click (410, 270). Choose Shape > Edit text..., replace GO! with GO. and click Apply. The upper stroke of the exclamation point disappears. Press Space and click the O stroke to move the sign. Return to Design with Space. Use Shape > Add text... to add LEVEL 2 at the center. Undo removes the new label. Save with S after editing.

In a recipe write select-id caption on one line and edit-text "GO." on the next. Use add-text "LEVEL 2" to create a selected layer. Double quotes preserve spaces. Use 1 to 48 characters with at least one visible glyph from A-Z, digits or . , ! ? : + - /. Use uppercase explicitly. Editing preserves the old box. For square cells in LEVEL 2 use size 410 70.

## pulse-opacity-keys | Pulse timeline opacity keyframes

Open target/debug/vetorim-studio examples/pulse.json --script examples/pulse.vts in VS109. Press Space. The left light completes a two-second cycle. Click it at (280, 250) to pause its fade and set its base to 40 percent. It accepts clicks even when transparent. Press Right to reverse and play or Left to reset and restore the base to 80 percent. The right light keeps its independent one-second cycle.

Add "opacity_keys":[[250,0],[750,100]] inside motion. The first number is a thousandth of the cycle and the second is a percentage of local alpha. For 2000 ms this fades to zero at 500 ms and returns to full strength by 1500 ms. Use 1 to 32 increasing positions within 1 through 999 and whole percentages from 0 through 100. Endpoints are always at full strength. Omit the field to remove animation. Set delta to {"x":0,"y":0} for a stationary layer.

Check with target/debug/vetorim-cli check examples/pulse.json --script examples/pulse.vts. Build with target/debug/vetorim-cli build examples/pulse.json --script examples/pulse.vts pulse.vplay at a fresh destination. Run target/debug/vetorim-player --replay pulse.vplay examples/pulse.replay for 11 assertions.

## studio-opacity-curve | Studio opacity curve graph editing

Open target/debug/vetorim-studio examples/pulse.json --script examples/pulse.vts in VS110. Select the right light at (620, 250) in Design. Press Shift+A or choose Motion > Opacity keys... on Windows. Drag the middle key from (450, 460) to (450, 380) to raise the minimum from 20 to 60 percent. The left light stays at its starting pose during editing. Press Enter and then Space to see both clocks run.

Click inside the graph to add or select a key. Time increases from left to right. Higher points mean higher opacity. Tab cycles keys. Left and Right adjust time by one thousandth, Up and Down adjust strength by one percentage point. Delete removes a key. Esc discards the draft. Enter applies it as one edit. A first key on a static layer creates a two-second stationary loop. Removing all keys retains an existing motion.

In a recipe use select-id signal and opacity-key 500 60 on separate lines. This adds or replaces the key halfway through the cycle. Use remove-opacity-key 500 to remove it.

## rotor-rotation-keys | Rotor rotation keyframes and full turns

Run target/debug/vetorim-studio examples/rotor.json --script examples/rotor.vts in VS111. Press Space. Click the blade to pause and set its base rotation to zero. Press Right to reverse and play. Left resets the clock and sets the base to 90 degrees. R restarts playback.

Add "rotation_keys":[[500,720],[750,-90]] inside motion. In a 4000 ms cycle the layer turns twice clockwise during the first two seconds, turns back 810 degrees over the next second and returns to its initial heading over the last second. Offsets are relative to angle or Script rotation. Use 1 to 32 strictly increasing integer times in thousandths from 1 to 999 and signed whole degrees within +/-3600. Omit rotation_keys for a constant offset of zero.

Check with target/debug/vetorim-cli check examples/rotor.json --script examples/rotor.vts. Build with target/debug/vetorim-cli build examples/rotor.json --script examples/rotor.vts rotor.vplay at a fresh destination. Run target/debug/vetorim-player --replay rotor.vplay examples/rotor.replay for 20 assertions.

## studio-rotation-curve | Studio rotation curve quarter turns

Open target/debug/vetorim-studio examples/rotor.json --script examples/rotor.vts in VS112. Click the blade at (400, 320) in Design and press Shift+P to select hub. Press Shift+R or choose Motion > Rotation keys... on Windows. Tab selects the second key at 750 thousandths. Press Page Up twice to change -90 to 90 degrees. Enter applies the draft. Press Space. Three seconds into playback the blade points left.

Click to insert or select a key. Drag above the center line for positive offsets and below it for negative offsets. Use Up and Down for one degree or Page Up and Page Down for 90 degrees. Left and Right adjust time by one thousandth. Delete removes the selected key and Esc cancels the draft.

Use select-id hub and rotation-key 750 90 on separate recipe lines. Use remove-rotation-key 750 to delete it. Times must be 1 to 999 and whole degrees must be within +/-3600.

## swell-shape-tween | Swell shape tween and curved paths

Open target/debug/vetorim-studio examples/swell.json --script examples/swell.vts in VS113. Press Space. The top edge of the water moves from a crest to a trough and back in two seconds. Click water to pause or resume. Click the exposed sky to increment misses. Left reverses and plays the wave.

For a path layer add shape_target inside motion. Supply an array of rows in the same order as the source path. Each row has six integers for the anchor, incoming handle and outgoing handle in local coordinates from 0 to 10000. Use the same number of knots, matching start points and winding. Every displayed intermediate contour must remain simple. Set delta to {"x":0,"y":0} for a fixed origin. The 65 poses share the scene limit of 32768 contour and lettering samples. Omit shape_target for a static contour.

Check with target/debug/vetorim-cli check examples/swell.json --script examples/swell.vts. Build with target/debug/vetorim-cli build examples/swell.json --script examples/swell.vts swell.vplay at a fresh destination. Run target/debug/vetorim-player --replay swell.vplay examples/swell.replay for 12 assertions.

## studio-shape-target | Studio shape target editor and tween handles

Open target/debug/vetorim-studio examples/swell.json --script examples/swell.vts in VS114. Click the water at (450, 330) in Design. Use Shift+Z or Shape > Edit shape target... on Windows. Press 3 and drag the outgoing handle from (330, 450) to (330, 306). Press Enter then Space. The center of the trough now reaches y=360 at one second. The original crest is unchanged.

Tab cycles knots. Use 1 for the anchor, 2 for the incoming handle and 3 for the outgoing handle. Press R to revert edits. Delete stages removal of a saved target, R cancels removal, Enter applies, Esc cancels the draft. Use Y to edit the source. A new target starts as a copy of the source. Keep knot correspondence and avoid crossing contours in intermediate poses.

In recipes use select-id water and shape-point 1 out 3000 6000 on separate lines. Number knots starting at 1. Choose anchor, in or out and two grid coordinates from 0 through 10000. Use remove-shape-target to clear the target without losing motion.

## studio-track-overview | Inspect four local tracks in Studio

Open examples/swell.json in design mode and select water. Use Motion > Track overview or Shift+X. Read position, opacity, rotation and shape on one local cycle. Drag across the rows or use 1, 2 and 3 for quarter, half and three-quarter time. At 1000 ms the water reaches its shape target. Left and right arrows step one millisecond. The right edge stops one millisecond before restart. Paused tracks can be inspected too. Other layers stay at their initial poses and controllers do not run. NO KEYS marks an empty row. Static layers have no clock. Esc closes the panel without editing.

## studio-track-navigation | Step through coincident track markers

Select water in examples/swell.json and open Shift+X in Studio. Tab moves to the next distinct key time across position, opacity, rotation and shape. Shift+Tab moves backward. On water the first jump reaches the shape target at 1000 ms and the next wraps to zero. Prev key and Next key on the Windows toolbar work the same way. Keys rounded to the same millisecond share one stop even if the layer starts paused. Use arrows for adjacent milliseconds.

## duplex-group-playback | Duplex group playback and nested symbol clocks

Run vetorim-studio examples/duplex.json --script examples/duplex.vts and press Space. Left starts the west pair and Right starts the east pair. Click each panel's controls to pause or reset only that pair. Declare west as a Sprite for a static group. In a handler call west.playTree() to start all its motion tracks, west.pauseTree() to hold them and west.resetTree() to stop them at zero facing forward. Nested groups and hidden tracks are included. A non-group target fails scene linking. Child clocks keep independent periods. Use examples/duplex.replay for 21 playback assertions.

## daybreak-scene-frames | Daybreak one-shot scene frame cues

Run vetorim-studio examples/flight.json --script examples/daybreak.vts and press Space. Use sun.addEventListener(Event.AT_FRAME, rise, 50) in the constructor with a private rise handler accepting event:Event and returning void. At one second the sun moves once. Two more cues move it at frames 300 and 310. A positive frame index up to 180000 counts 20 ms ticks. Simultaneous handlers run in layer order. Pause freezes time and restart rearms cues. Timed sources share eight slots and cannot be buttons or bind keys. Verify 22 assertions with examples/daybreak.replay.

## daybreak-labels | Navigate Sunrise and Dusk labels in Daybreak

Run vetorim-studio examples/flight.json --script examples/daybreak.vts and press Space. Press Page Down to pause at Sunrise on frame 50. Press again for Record at the same time, then once more for Dusk on frame 310. Page Up goes backward and wraps. Add a unique fourth argument such as "Sunrise" to an Event.AT_FRAME registration. Use 1 to 24 ASCII letters, digits and underscores starting with a letter. Unnamed cues still execute during the jump. Seeking restarts the scene and drops previous input. The periodic catch-up limit applies. Page keys in design mode reorder layers.

## outpost-scenes | Switch landscapes in Outpost

Run vetorim-studio examples/outpost.json --script examples/outpost.vts and press Space. Left selects Dunes and Right selects Fjord. Declare public var fjord:SceneGroup; and call fjord.activate(); from a handler. Use distinct top-level groups. The first declaration starts active. Inactive moons ignore input and resume motion on return. Navigation stays shared. Timers and frame cues run globally. Check examples/outpost.replay for 26 assertions.

## switchboard-label | Update vector lettering with Switchboard

Run vetorim-studio examples/switchboard.json --script examples/switchboard.vts and press Space. Bind public var status:Label; to a text layer. Write status.text = "ON"; inside a handler. Assign a String literal or constant using uppercase lettering up to 48 characters. Right powers on and Left powers off. The new glyphs fill the original box and their gaps let clicks through. Restart restores the drawing. Verify nine behavior assertions in examples/switchboard.replay.

## overlays-checkbox | Toggle independent CheckBox controls in Overlays

Run vetorim-studio examples/overlays.json --script examples/overlays.vts and press Space. Left toggles Grid and Right toggles Guides. Down locks Grid. Declare grid as CheckBox and gridTick as Sprite, then use grid.bindMark(gridTick) in the constructor. Use a static child mark drawn above the box. Handle clicks with event.currentTarget.checked = !event.currentTarget.checked; to share logic between controls. Marks start checked. Verify 20 assertions in examples/overlays.replay.

## presets-radio | Choose RadioButton options in Presets

Run vetorim-studio examples/presets.json --script examples/presets.vts and press Space. Left and Right select Pace. Up and Down select Sky. Bind slow.bindChoice(slowDot, slow) and fast.bindChoice(fastDot, slow) in the constructor. Each RadioButton needs its own passive Sprite child and click listener. Call event.currentTarget.select() in the shared handler and read event.currentTarget.selected in a condition. Restart returns to Slow and Day. Verify 22 assertions in examples/presets.replay.

## weatherdesk-combo | Open a ComboBox in Weather Desk

Run vetorim-studio examples/weatherdesk.json --script examples/weatherdesk.vts and press Space. Bind theme.bindList(themeList, themeValue) to a child group and text Label. Use two or more static clickable rows inside the group. Toggle theme.expanded in the header handler. Call theme.choose("ICE") in a row handler to set the caption and close the list. Try Left then Up and Right then Down. Verify 21 assertions in examples/weatherdesk.replay.

## mixer-slider | Drag Slider controls in Mixer

Run vetorim-studio examples/mixer.json --script examples/mixer.vts and press Space. Bind speed.bindThumb(speedKnob) on a rectangular Slider with a static Sprite child at x zero. Read pace = speed.value; in a click handler. Drag Speed and Light separately. Left locks Speed and Right assigns 25 percent. The track must provide 100 pixels of travel. Check 19 assertions in examples/mixer.replay.

## manifest-input | Submit TextInput fields in Manifest

Run vetorim-studio examples/manifest.json --script examples/manifest.vts and press Space. Declare a TextInput rectangle with a passive Label child containing a hyphen. Call pilot.bindText(pilotCaption) and listen for Event.SUBMIT. Read pilotName = event.currentTarget.text; into a String field. Enter R S with a space in Pilot and press Enter before typing the Crew code. Backspace deletes and Escape keeps the draft. The limit is 12 uppercase letters, digits or spaces. Verify 15 assertions in examples/manifest.replay.

## lagoon-image | Import a BMP Image in Lagoon

Run vetorim-studio --import-bmp examples/shore.json examples/lagoon.bmp new.json. Declare public var image1:Image; and attach a MouseEvent.CLICK listener to the generated group as in examples/lagoon.vts. Its passive rectangle children store the colors. Use uncompressed 24-bit BMP up to 64 by 64 pixels and leave space for a group and one object per horizontal color run. The 512-object limit includes existing layers. Click the sun or press Right in preview. Verify ten assertions in examples/lagoon.replay.

## airlock-audio | Play an Audio cue in Airlock

Run vetorim-studio examples/airlock.json --script examples/airlock.vts and press Space. Click Vent or press Right to trigger a hiss. Left stops it. Use vetorim-studio --attach-wav drawing.json vent effect.wav new.json with a canonical 8-bit unsigned mono WAVE at 8000 Hz, at most 8000 samples. Declare public var vent:Audio; and use vent.play() or vent.stop() in a handler. The pcm8 data stays in the drawing. Stop acts on the shared channel. Windows and web can play sound. Headless replays remain silent. Verify seven checks in examples/airlock.replay.

## scanline-video | Play a Video sequence in Scanline

Use vetorim-studio --import-video examples/signal-base.json clip.json 200 examples/signal-1.bmp examples/signal-2.bmp examples/signal-3.bmp. Declare public var video1:Video; and call video1.play(), video1.pause() or video1.reset() from a handler. Run vetorim-studio examples/scanline.json --script examples/scanline.vts and press Space. Right plays, Left pauses and Down resets. Use 2 to 64 equal-sized 24-bit BMPs and 20 to 60000 ms per frame. All groups and rectangles share the 512-object limit. Verify 19 assertions in examples/scanline.replay.

## workspace-tour | Five workflows from the current workspace

Use docs/workflows.md for the five entry points. Pair examples/flight.json with fractional.vts for typed motion or pivot.vts for transforms. Use matching JSON and VTS files for Harbor, Swell and Scanline. Run python -B tests/workflows.py with Cargo dependencies cached and Node available to build isolated copies, export Studio projects and compare behavior in standalone Player and simulated web playback. Verify actual browser and device output separately.
