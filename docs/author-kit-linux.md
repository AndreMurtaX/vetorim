# Vetorim | Experimental Linux authoring preview

## Start with a built-in project

From the kit directory run `./vetorim-studio --template starlock MyGame.vproj` or `./vetorim-studio --template tidepost MyHarbor.vproj`. Always choose a fresh name. Run `./vetorim-cli export MyGame.vproj GameRelease` and `./vetorim-player --replay GameRelease/project.vplay examples/starlock.replay` for 29 checks of the game. For the animation use `./vetorim-cli export MyHarbor.vproj HarborRelease` and `./vetorim-player --replay HarborRelease/project.vplay examples/tidepost.replay` for 30 checks.

## Inspect signed movement

In the P42 kit directory run `./vetorim-studio --project examples/starlock.json examples/grid-step.vts Grid.vproj` with a fresh name. Run `./vetorim-cli export Grid.vproj GridRelease` and `./vetorim-player --replay GridRelease/project.vplay examples/starlock.replay` for 29 checks. The script contains a block comment and uses a single signed movement constant.

## Browse the examples

Open index.html in this folder to browse all 13 scripted projects offline. Use Tab and Enter to follow a play link, then Back to return. Each card names the matching editable .vproj folder.

## Export a project to desktop and web

In an X11 session open `./vetorim-studio Controls.vproj` and press F11. The first free release-N directory receives project.vplay and the Web folder. Studio uses the live drawing and last accepted controller. Save editable changes separately with F7.

From this folder run `./vetorim-cli export Controls.vproj MyRelease` for the saved version. Choose a new output name. Check it with `./vetorim-player --replay MyRelease/project.vplay examples/controls-state.replay` and expect 18 assertions. Open MyRelease/Web/index.html to play in a browser. Keep index.html, style.css and player.js together.

To try typed constants, pair examples/controls.json with examples/named-controls.vts or examples/scoreboard.json with examples/named-score.vts using the command below. The supplied constants produce the same exports as the original scripts.

## Create your own project from two files

Run these commands from the kit directory with fresh output names. Studio validates the drawing and controller together. Keep scene.json and controller.vts in the new folder when moving it.

```text
./vetorim-studio --project examples/controls.json examples/controls.vts MyPanel.vproj
./vetorim-cli check MyPanel.vproj
./vetorim-cli build MyPanel.vproj MyPanel.vplay
./vetorim-player --replay MyPanel.vplay examples/controls-state.replay
./vetorim-cli web MyPanel.vproj MyPanel-Web
```

Expect 18 input assertions. Open MyPanel-Web/index.html to try the exported scene. An existing project folder is never overwritten.

## Try Controls

In X11 run ./Controls/Play or edit with ./vetorim-studio Controls.vproj.

Open Controls-Web/index.html to try both buttons. Inside the stage, click the two bars on the amber pad twice. The first click stops both tracks and dims the pad. The second has no effect. Click the triangle on the green pad to continue. Left and Right use the same handlers. The separate Pause button outside the stage freezes the whole player.

## Try Scoreboard

In an X11 session run ./Scoreboard/Play to play or ./vetorim-studio Scoreboard.vproj to edit.

Open Scoreboard-Web/index.html for the browser version. Click the sun three times to earn 30 points and light all five lamps. Click the basket once to save. Click the balloon six times to empty the meter, then click it again to restore the saved score. Press R to restart. Compare Bonus.vproj and Scoreboard.vproj to see how the second drawing adds a meter. The refreshMeter method updates all five covers.

## Control two timelines

In an X11 session run `./vetorim-studio examples/flight.json` and press F9 then Space. To try the scripted version with shortcuts, run `./Dispatch/Play`. Open Dispatch-Web/index.html to try the scripted web version. Click the balloon panel or press Right to toggle the envelope. Click the badge or press Left to toggle the basket. Both share one handler in Dispatch.vproj/controller.vts. Click the sun to return the balloon home. Press R to restart.

## Try Hold and Capacity

Use Hold-Web/index.html or Capacity-Web/index.html for the web versions. In Hold, press Right twice and Left once. Only the first pause of each moving track counts. Click the sun to resume both. The two-stop limit lasts until restart. In Capacity, click the balloon to pause, click the basket twice to board two passengers and click the balloon to depart. The sun adds a seat up to five. Press R to restart.

## Try Airmail

On X11 run `./Airmail/Play` to play or `./vetorim-studio Airmail.vproj` to edit. Open Airmail-Web/index.html for the web version. Lives and points appear in the playback status. Click the sun to earn 25 points, the balloon to lose 10 points and one life, or the basket to refill lives and reset points. After three misses click the sun to pause the balloon. Press R to restart. Edit Airmail.vproj/controller.vts to change the reward, then rebuild to a new destination with `./vetorim-cli web Airmail.vproj MyAirmail`.

## Play Starlock

On a supported X11 session run `./Starlock/Play` to play or `./vetorim-studio Starlock.vproj` to edit. Press Space in Studio to preview. For the offline web version open Starlock-Web/index.html and keep the adjacent files in place.

Steer with arrows or the turquoise buttons. Avoid the red mines. Once the ship reaches the gold station, click the padlock and then the exposed star. A check mark confirms victory. Press R to restart. If you need a route, try Up, Right, Up, Up, Right, Right, Right.

Use `./vetorim-cli check Starlock.vproj` from the kit folder to validate your changes. To explore movement, shortcuts and contact tests, build examples/flight.json with examples/pilot.vts, examples/helm.vts or examples/docking.vts. For example, run `./vetorim-cli web examples/flight.json --script examples/pilot.vts MyPilot` with a fresh output name.

## Start with an editable project

Run `./vetorim-studio Tidepost.vproj` on the experimental desktop backend. Press Space to preview and F7 to copy.

Airmail, Boarding, Bonus, Capacity, Controls, Dispatch, Flight, Hold, Scoreboard, Starlock, Sunvault, Tickets and Tidepost each have a .vproj folder with scene.json and controller.vts. Copy both files together. Changes to this folder do not update the bundled Player or web page until you rebuild. From the kit directory run `./vetorim-cli check Tidepost.vproj` and `./vetorim-cli web Tidepost.vproj MyHarbor` with a fresh destination. The examples folder contains separate reference copies.

## Generate a controller and try a guarded action

From the kit directory run `./vetorim-studio --starter examples/flight.json envelope Balloon.vproj` with a fresh output. Inspect Balloon.vproj/controller.vts. Run `./vetorim-cli web Balloon.vproj MyBalloon` to a new directory. Open MyBalloon/index.html and click the balloon to pause it. The basket keeps moving.

Open Boarding-Web/index.html. Click the basket to dock, then click the sun three times. The guard issues at most two tickets. Click the balloon twice to start and stop the flight. A third click does nothing until you click the sun again. The matching source is Boarding.vproj/controller.vts.

## Tickets and the controller tools

Run `./vetorim-studio examples/flight.json --script examples/tickets.vts` in this folder. Press Space and Y to see the balance. Click the balloon to pause it, click the sun twice and click the balloon to fly. F6 creates a new web-N folder. Run `./Tickets/Play --replay examples/tickets.replay` for 16 checks.

Open Tickets-Web/index.html for the bundled offline page. The language guide uses workspace paths. In this kit, use the executables in this folder and fresh local output names instead of target/debug and target paths.

## Scripted projects

Try ./Sunvault/Play or ./Flight/Play. Preview the puzzle with `./vetorim-studio examples/sunvault.json --script examples/sunvault.vts` and press Space.

Open Tidepost-Web/index.html and click the sun, lighthouse lamp and ferry windows. To check the same controls in the bundled Player, run `./Tidepost/Play --replay examples/tidepost.replay` from the kit root. Expect 30 assertions.

Open Sunvault-Web/index.html or Flight-Web/index.html with the adjacent CSS and JS files in place. In Sunvault, toggle the circle and triangle, press the green arrow and click the uncovered star. In Flight, click the balloon to pause its travel or the sun to reset it. Edit the JSON and VTS files under examples. The bundled games and pages are snapshots. Rebuild to fresh paths using the commands in docs/vetorim-script.md with this folder's tools.


This folder is for native x86-64 GNU/Linux testing on Debian and Ubuntu. Native verification is pending. Run the commands from a writable copy of this folder on a filesystem that permits execution. Preserve the executable bits and the exact spelling of each Play file when copying.

## Start with a headless check

```sh
./Rush/Play --replay examples/rush.replay
./Pace/Play --replay examples/pace.replay
./Skiff/Play --replay examples/skiff.replay
./Fleet/Play --replay examples/fleet.replay
./Trio/Play --replay examples/trio.replay
./Crosswind/Play --replay examples/crosswind.replay
./Tandem/Play --replay examples/tandem.replay
```

Press Shift+T in Studio edit mode to inspect the goal and required clicks. Ctrl+G restores the all-target rule. Open Rush.json and press Shift+W to assign its three free arrows. The minimum drops from five clicks to two. Press Ctrl+Z to undo.

Tandem starts from examples/balloon.json. Apply examples/tandem.recipe to recreate the two balloons. Left controls red and Right controls blue. Gallery/Tandem.svg shows them at 1025 ms.

Crosswind uses all four arrows. To recreate its automatic bindings run `./vetorim-studio --edit examples/empty.json examples/crosswind.recipe Gems.json` with a fresh output name. Gallery/Crosswind.svg shows the four gems at 800 ms.

Trio requires two of three stars in three seconds. Gallery/Trio.svg shows the remaining star after victory. To change the goal, save `goal 3` as harder.recipe and run `./vetorim-studio --edit Trio.json harder.recipe Harder.json` with a fresh output name.

Gallery/Fleet.svg shows the mint sail paused on the left while the original boat reached the right. To recreate Fleet, apply examples/fleet.recipe to Skiff.json with Studio --edit. Choose a fresh output file.

Expect 18 assertions for Rush, 10 for Pace, 17 for Trio, 14 for Crosswind, 13 for Tandem and six each for Skiff and Fleet. With Vulkan, run `./Fleet/Play --replay examples/fleet-pixels.replay` to verify eight pixel samples. The Skiff pixel replay checks seven colors. With a Vulkan adapter, repeat with examples/rush-pixels.replay and examples/pace-pixels.replay to check 26 and seven assertions respectively. Offscreen rendering excludes window decorations and the status bar.

For a static vector snapshot without Vulkan, run `./vetorim-player --svg Pace.vplay examples/pace.replay Pace.svg` with a fresh output name.

With a working Vulkan adapter, run `./vetorim-player --capture Rush.vplay examples/rush-frame.replay Rush.bmp` to save the final stage in a new file. Use a new filename on each run.

## Gallery

Open Gallery/Rush.svg, Gallery/Pace.svg or Gallery/Skiff.svg in a browser to see the game after one collection, the two easing curves at 500 ms and the boat at 4800 ms. These are still images. To reproduce the boat view, run `./vetorim-player --svg Skiff.vplay examples/skiff-svg.replay MyBoat.svg` in this folder. Use a fresh name.

## Play and edit

The experimental windows require X11 or XWayland with DISPLAY set, XKB detectable repeat, the fixed X11 font, a compatible 24-bit TrueColor visual and Vulkan. A Wayland-only session without XWayland is unsupported.

```sh
./Rush/Play
./Pace/Play
./Skiff/Play
./Trio/Play
./Crosswind/Play
./Tandem/Play
./vetorim-studio Rush.json
```

Click the sail in Skiff or press Right to pause and resume the boat. Collect six moving targets in six seconds in Rush. Right collects the pink square. R restarts the round. In Pace, click a shape to toggle its motion. Down controls the diamond.

On experimental Linux, press I to edit the selected fill or O to edit the stage background. Type six hexadecimal digits without #, for example 002ABF. Press Enter to apply or Esc to cancel. Backspace removes one digit or clears an overlong entry. Use the number row and the letters A through F. Ctrl+O still opens a project.

In Studio, Space enters and exits preview. Drag a shape in edit mode. Press C to change its fill or M to change its motion curve. S saves a numbered JSON copy and E exports a numbered .vplay file in the launch directory. On experimental Linux, pause Studio preview with F or finish a game. Press Ctrl+B to save the stage through Vulkan to the first free frame-N.bmp in the launch directory (1 through 9999). Existing files are preserved. Native Linux testing is pending. The window uses keyboard controls without Windows menus or file dialogs. At the close prompt, Esc resumes editing and Shift+F12 discards unsaved changes.

On experimental Linux, press Ctrl+O from a clean Studio edit session. Use the arrows to browse JSON files in the launch folder, Enter to open and Esc to cancel. The status strip shows escaped names, including Unicode code points. It lists up to 9999 regular files with non-hidden UTF-8 names fitting 72 escaped characters. It skips symbolic links and subfolders. Restart Studio if the launch folder moves. Start Studio with a source path for other locations or long names.

Try opening Tandem.json from Rush.json. Press Space to preview the two balloons. Press Space again and change a color. Ctrl+O should now require saving with S before switching.

Use `./vetorim-studio --new` or Ctrl+N for an empty stage. To recover an interrupted blank project use `./vetorim-studio --recover --new`. For an interrupted edit of Rush.json, use `./vetorim-studio --recover Rush.json` in the original launch folder. Saving a copy keeps the original recovery key.

## Inspect a project

Run `./vetorim-cli inspect Rush.json` to see the layers, motion, key bindings and actions in a JSON report. Compare it with `./vetorim-cli inspect Rush.vplay`. Both commands are read-only and work without a display.

## Rebuild an example

Use fresh output names for each run.

```sh
./vetorim-studio --edit examples/empty.json examples/pace.recipe MyScene.json
./vetorim-cli check MyScene.json
./vetorim-cli build MyScene.json MyScene.vplay
./vetorim-player --replay MyScene.vplay examples/pace.replay
./vetorim-player --bundle MyScene.vplay MyAnimation
./MyAnimation/Play --replay examples/pace.replay
```

Keep Play and project.vplay together. Keep the editable JSON separately. For offline guidance read docs/rag/guide.md, index docs/rag/vetorim-v1.jsonl or run `python3 -B docs/rag/search.py linear smooth easing`.

## Recolor a sail in Fleet

Use fresh output names. The Lilac recipe (examples/lilac.recipe) selects the mint sail by ID, moves to its mast, then to the frontmost child (the pennant) and finally to the pennant's sibling (the sail). This also works when another layer covers the boat.

```sh
./vetorim-studio --edit Fleet.json examples/lilac.recipe Lilac.json
./vetorim-cli check Lilac.json
./vetorim-cli build Lilac.json Lilac.vplay
./vetorim-player --replay Lilac.vplay examples/fleet.replay
./vetorim-player --svg Lilac.vplay examples/fleet-svg.replay Lilac.svg
```

Expect six replay assertions. Compare Lilac.svg with Gallery/Fleet.svg. Only the mint sail on the left changes to lilac.

In Studio edit mode, click the mint sail in Fleet.json. Press Shift+P, Shift+C and Shift+N in order to visit the same layers. Press C to cycle the selected fill.
