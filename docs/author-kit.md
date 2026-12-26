# Vetorim | Windows authoring preview

## Explore the Windows Studio tools

In Design, select an object in Layers to inspect it in Properties. Open an animated drawing such as examples/orbit.json and select the probe. Drag a destination marker along the timeline to change its arrival time. Ctrl+Z undoes the edit. Switch to Preview to try the new timing.

To try the component library, open examples/empty.json in Studio and use File → Insert component twice with examples/probe.vcomp. Each insertion selects the new root. Move it to separate the copies. In Preview click a probe to pause it independently. Return to Design and use File → Save selection as component with a new filename to reuse a group. For a scripted example, open GridStudio.cmd and press F4 to see highlighted source and check diagnostics.

## Start with a built-in project

Open vetorim-studio.exe and choose File → New Starlock game or File → New Tidepost animation in design mode. Note the new project-N.vproj name. Press Space to preview and Space again to return to design mode. F4 edits a controller copy. F7 saves another editable project.

From the kit directory run `./vetorim-studio --template starlock MyGame.vproj` or `./vetorim-studio --template tidepost MyHarbor.vproj`. Always choose a fresh name. Run `./vetorim-cli export MyGame.vproj GameRelease` and `./vetorim-player --replay GameRelease/project.vplay examples/starlock.replay` for 29 checks of the game. For the animation use `./vetorim-cli export MyHarbor.vproj HarborRelease` and `./vetorim-player --replay HarborRelease/project.vplay examples/tidepost.replay` for 30 checks.

## Check a draft before saving

Open vetorim-studio.exe in this Windows kit. Choose File → New Tidepost animation and press F4. Replace `light.visible = true;` in dusk with `light.visible = false;`. Select Check script. Validation leaves the draft open and does not save. To test the diagnostic, remove the final semicolon of the changed statement and check again. Restore it, check again and choose Save project copy. Press Space and click the sun. The tower should go dark.

## Inspect signed movement

In this kit directory run `./vetorim-studio --project examples/starlock.json examples/grid-step.vts Grid.vproj` with a fresh name. Run `./vetorim-cli export Grid.vproj GridRelease` and `./vetorim-player --replay GridRelease/project.vplay examples/starlock.replay` for 29 checks. The script includes a block comment and declares STEP as 100. Up and left negate STEP. Down and right use the positive value.

## Browse the examples

Open index.html in this folder to browse all 13 scripted projects offline. Use Tab and Enter to follow a play link, then Back to return. Each card names the matching editable .vproj folder.

## Try the formula grid and fine timing

Open GridStudio.cmd in this Windows kit. Press Space and Up to move one cell. Return to design mode with Space. Press F7 and reopen the numbered project copy before changing controller.vts. Change SCALE from 4 to 3 and press F5 to preview a 75-pixel step. Restore 4 and press F5 before playing the full game on the 100-pixel grid.

For fine timing run `./vetorim-studio examples/orbit.json` from the kit folder. Select the probe, press Space and click a purple diamond. Tap comma or period to seek backward or forward by 1 ms. Hold Shift for 10 ms. Seeking resets runtime interactions. F resumes playback.

## Inspect a motion path

From this Windows kit folder run `./vetorim-studio examples/orbit.json`. Select the animated probe and press Space. Click a purple diamond to pause at a destination. Use J and L to browse destinations. Drag the gold handle to seek freely between diamonds. Seeking resets runtime interactions. Press F to resume or Space to return to editing.

## Export a project to desktop and web

Open ControlsStudio.cmd and press F11 or choose File → Export for Player and web. The first free release-N directory receives project.vplay and the Web folder. Studio uses the live drawing and last accepted controller. Save editable changes separately with F7.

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

Open Controls/Play.exe to play. To inspect the pause icon, open ControlsStudio.cmd and select the left dark bar at (387, 477) in design mode. Press Space, Shift+Y and Left. Look for enabled=false by pausePad. Press Right to restore input.

Open Controls-Web/index.html to try both buttons. Inside the stage, click the two bars on the amber pad twice. The first click stops both tracks and dims the pad. The second has no effect. Click the triangle on the green pad to continue. Left and Right use the same handlers. The separate Pause button outside the stage freezes the whole player.

## Try Scoreboard

Open Scoreboard/Play.exe to play. Open ScoreboardStudio.cmd to edit the project. Press F4 immediately, while still in design mode. Change `public var bonus:int = 5;` to `public var bonus:int = 10;` and leave the reset in saveScore unchanged. Choose Save project copy, then press Space to preview. Click the sun once to light two lamps. Press Space again to return to design mode.

Open Scoreboard-Web/index.html for the browser version. Click the sun three times to earn 30 points and light all five lamps. Click the basket once to save. Click the balloon six times to empty the meter, then click it again to restore the saved score. Press R to restart. Compare Bonus.vproj and Scoreboard.vproj to see how the second drawing adds a meter. The refreshMeter method updates all five covers.

## Control two timelines

Open FlightStudio.cmd in this kit to edit the original drawing without an attached script. Press F9 and then Space to create and preview shared controls. The sun stays inactive. To try the scripted version with shortcuts, open Dispatch/Play.exe. Open Dispatch-Web/index.html to try the scripted web version. Click the balloon panel or press Right to toggle the envelope. Click the badge or press Left to toggle the basket. Both share one handler in Dispatch.vproj/controller.vts. Click the sun to return the balloon home. Press R to restart.

## Edit a script with F4

Open FlightStudio.cmd and press F9 once. Stay in design mode, select the balloon and press F3 to locate its handler. Press F4 and change `clicks++;` to `clicks += 3;`. Choose Save project copy. Studio attaches the updated script and leaves the previous files intact. Press Space and click the balloon to see the counter reach 3. See docs/vetorim-script.md for reload and recovery instructions.

To try the other controllers directly, open Hold/Play.exe or Capacity/Play.exe.

## Try Hold and Capacity

Use Hold-Web/index.html or Capacity-Web/index.html for the web versions. In Hold, press Right twice and Left once. Only the first pause of each moving track counts. Click the sun to resume both. The two-stop limit lasts until restart. In Capacity, click the balloon to pause, click the basket twice to board two passengers and click the balloon to depart. The sun adds a seat up to five. Press R to restart.

## Try Airmail

Open Airmail/Play.exe to play or run `./vetorim-studio Airmail.vproj` to edit. Open Airmail-Web/index.html for the web version. Lives and points appear in the playback status. Click the sun to earn 25 points, the balloon to lose 10 points and one life, or the basket to refill lives and reset points. After three misses click the sun to pause the balloon. Press R to restart. Edit Airmail.vproj/controller.vts to change the reward, then rebuild to a new destination with `./vetorim-cli web Airmail.vproj MyAirmail`.

## Play Starlock

Open Starlock/Play.exe to play. To edit, open vetorim-studio.exe, choose File → Open scripted project (scene.json)... and select Starlock.vproj/scene.json. Press Space to preview. For the offline web version open Starlock-Web/index.html and keep the adjacent files in place.

Steer with arrows or the turquoise buttons. Avoid the red mines. Once the ship reaches the gold station, click the padlock and then the exposed star. A check mark confirms victory. Press R to restart. If you need a route, try Up, Right, Up, Up, Right, Right, Right.

Use `./vetorim-cli check Starlock.vproj` from the kit folder to validate your changes. To explore movement, shortcuts and contact tests, build examples/flight.json with examples/pilot.vts, examples/helm.vts or examples/docking.vts. For example, run `./vetorim-cli web examples/flight.json --script examples/pilot.vts MyPilot` with a fresh output name.

## Start with an editable project

Start vetorim-studio.exe. Choose File → Open scripted project (scene.json)... and select Tidepost.vproj/scene.json. Press Space to preview. Click the sun, lamp and ferry. Press F7 to create a separate editable copy. Press Space again to return to editing. Use the same menu to open Sunvault.vproj/scene.json for the puzzle.

Airmail, Boarding, Bonus, Capacity, Controls, Dispatch, Flight, Hold, Scoreboard, Starlock, Sunvault, Tickets and Tidepost each have a .vproj folder with scene.json and controller.vts. Copy both files together. Changes to this folder do not update the bundled Player or web page until you rebuild. From the kit directory run `./vetorim-cli check Tidepost.vproj` and `./vetorim-cli web Tidepost.vproj MyHarbor` with a fresh destination. The examples folder contains separate reference copies.

## Generate a controller and try a guarded action

For the graphical workflow, start vetorim-studio.exe. Use Ctrl+O to open examples/flight.json alone. Select the sun and press F8. Press Space and Y, then click the sun to watch the counter. Edit the generated controller.vts and press F5 to reload. Press Y again to inspect the counter.

From the kit directory run `./vetorim-studio --starter examples/flight.json envelope Balloon.vproj` with a fresh output. Inspect Balloon.vproj/controller.vts. Run `./vetorim-cli web Balloon.vproj MyBalloon` to a new directory. Open MyBalloon/index.html and click the balloon to pause it. The basket keeps moving.

Open Boarding-Web/index.html. Click the basket to dock, then click the sun three times. The guard issues at most two tickets. Click the balloon twice to start and stop the flight. A third click does nothing until you click the sun again. The matching source is Boarding.vproj/controller.vts.

## Tickets and the controller tools

Open Tickets/Play.exe to play. For the editable version, start vetorim-studio.exe from this folder. Choose File → Open source... for examples/flight.json, then File → Attach or replace controller... for examples/tickets.vts. Press Space and Y to see the balance. Click the balloon to pause its motion, click the sun twice, then click the balloon to fly. Press F6 for a new web-N folder. Open its index.html and keep both adjacent files.

From PowerShell in this folder, use `./Tickets/Play.exe --replay examples/tickets.replay` for 16 checks. To rebuild to a fresh directory use `./vetorim-cli.exe web examples/flight.json --script examples/tickets.vts MyTickets`.

Open Tickets-Web/index.html for the bundled offline page. The language guide uses workspace paths. In this kit, use the executables in this folder and fresh local output names instead of target/debug and target paths.

## Scripted projects

Open Sunvault/Play.exe or Flight/Play.exe. To edit, start vetorim-studio.exe, choose File → Open source... for examples/sunvault.json and File → Attach or replace controller... for examples/sunvault.vts. Press Space to preview. Save the controller in a text editor and press F5 to reload. Reattach after reopening.

Open Tidepost-Web/index.html and click the sun, lighthouse lamp and ferry windows. To check the same controls in the bundled Player, run `./Tidepost/Play.exe --replay examples/tidepost.replay` from the kit root. Expect 30 assertions.

Open Sunvault-Web/index.html or Flight-Web/index.html with the adjacent CSS and JS files in place. In Sunvault, toggle the circle and triangle, press the green arrow and click the uncovered star. In Flight, click the balloon to pause its travel or the sun to reset it. Edit the JSON and VTS files under examples. The bundled games and pages are snapshots. Rebuild to fresh paths using the commands in docs/vetorim-script.md with this folder's tools.


This local debug build contains the editor, command-line tools, standalone Player, sample projects and an offline authoring guide. Keep the folder writable. No Rust installation is needed to run the included executables.

## Gallery

Open Gallery/Rush.svg, Gallery/Pace.svg or Gallery/Skiff.svg in a browser to see the game after one collection, the two easing curves at 500 ms and the boat at 4800 ms. These are still images. To reproduce the boat view, run `.\vetorim-player.exe --svg Skiff.vplay examples/skiff-svg.replay MyBoat.svg` in this folder. Use a fresh name.

## Play

- Open **Tandem** and double-click **Play.exe**. Press Left for red, Right for blue or click a panel to pause and resume that balloon. Red passes in front. R restarts.
- Open **Crosswind** and double-click **Play.exe**. Press each arrow once in any order within five seconds. R restarts. Gallery/Crosswind.svg shows all four gems at 800 ms.
- Open **Trio** and double-click **Play.exe**. Collect any two stars within three seconds. Click them or press Left, Up or Right. R restarts. Gallery/Trio.svg shows the surviving mint star after a win.
- Open **Rush** and double-click **Play.exe**. Collect all six moving lights in six seconds. Right collects the pink square. Press R to restart.
- Open **Fleet** and double-click **Play.exe**. Click the mint sail to pause its boat. Press Right to pause the original. Gallery/Fleet.svg shows the boats after the mint sail was clicked and 4800 ms elapsed.
- Open **Skiff** and double-click **Play.exe**. Click the sail or press Right to pause and resume the boat.
- Open **Pace** and double-click **Play.exe**. Compare the orange circle with the turquoise diamond. Click each to pause or resume its motion. Down toggles the diamond. Space pauses the whole scene.

Keep each Play.exe beside its own project.vplay. Closing the window ends playback.

## Make a project

1. Double-click **vetorim-studio.exe**. The built-in Lake scene opens.
2. Choose File → Open source and select **Tandem.json**, **Crosswind.json**, **Trio.json**, **Rush.json**, **Skiff.json**, **Fleet.json** or **Pace.json** from this folder. To start with an empty stage use Ctrl+N.
3. Drag a shape. Use C to change its color. Press M on a moving object to switch between smooth and linear movement.
4. Press Space to preview and Space again to edit. Press Shift+S to save a new JSON document. Choose a fresh name such as MyScene.json.
5. Press Shift+E to export for Player. Use a new path such as MyScene.vplay. Exporting alone does not save the editable source.

To check keyboard access, press Shift+T in edit mode. Trio requires zero clicks with the arrow keys. Rush needs at least five. Ctrl+G restores the all-target rule. Open Rush.json and press Shift+W to assign its three free arrows. The minimum drops from five clicks to two. Press Ctrl+Z to undo.

To change Trio, open Trio.json and press Shift+G once to raise the goal from two to three. Press Space to play. Use a fresh filename to save the harder version.

Open PowerShell in this folder to validate and run your own scene.

```powershell
.\vetorim-cli.exe check MyScene.json
.\vetorim-player.exe MyScene.vplay
.\vetorim-player.exe --bundle MyScene.vplay MyGame
```

The last command creates a new folder. Keep the JSON file for editing. Opening a new project resets undo history. Recovery uses the project opened at the start of the session or via Ctrl+O. Saving a copy keeps the current recovery key.

## Inspect a project

In PowerShell run `.\vetorim-cli.exe inspect Rush.json | ConvertFrom-Json | Select-Object -ExpandProperty counts`. Expect six layers, six animated layers, six collectibles and six instructions. Run `.\vetorim-cli.exe inspect Pace.vplay` to see the stage coordinates and actions of each exported layer. Keep editing the original JSON.

## Rebuild Rush from its recipe

```powershell
.\vetorim-studio.exe --edit examples\empty.json examples\rush.recipe Rebuilt.json
.\vetorim-cli.exe build Rebuilt.json Rebuilt.vplay
.\vetorim-player.exe --replay Rebuilt.vplay examples\rush.replay
```

Expect 18 assertions. Replace rush with pace and use fresh output names to check the animation with 10 assertions.

## Check rendered colors

With a working graphics adapter, open PowerShell in this kit and run the two launchers without a visible window.

```powershell
.\Rush\Play.exe --replay examples\rush-pixels.replay
.\Pace\Play.exe --replay examples\pace-pixels.replay
```

Rush checks 22 pixels and four game states including timeout and victory. Pace checks seven pixels. The adapter name, device type and backend appear in the terminal. These checks sample stage colors independently of the window and status bar.

## Capture a stage image

For a scalable still image, run `.\vetorim-player.exe --svg Pace.vplay examples\pace.replay Pace.svg` from PowerShell in this kit. Choose a new file. Open it in a browser to inspect the final frame without a GPU replay.

In Studio, start preview with Space and pause with F. Press N to step 100 ms at a time. Use Ctrl+B or File → Save paused or final frame to choose a new BMP name. Finished games also allow capture. This requires a wgpu adapter. Save your editable JSON separately.

Run `.\vetorim-player.exe --capture Rush.vplay examples\rush-frame.replay Rush.bmp`. Open Rush.bmp to see the stage after one collection. Use a fresh output name each time. The 900 × 540 image excludes the status bar.

## Offline authoring guide

Read `docs/rag/guide.md` or index docs/rag/vetorim-v1.jsonl in a local retrieval tool. To search the included material with Python, run `python -B docs/rag/search.py linear smooth easing`. The guide includes developer verification instructions that require a source checkout.
## Rename a balloon

Open Tandem.json in Studio. Click the blue outer edge at (584, 233). Press F2 and replace blue_envelope with azure. Choose Rename. Press Space to preview and Right to pause or resume the blue balloon. Return to editing with Space. Ctrl+Z restores the original ID, its child links and its click action in one step. Save a fresh JSON file to keep an edit. External replay files still use the original names.

Minimizing Studio or Player freezes its playback clock. Restoring the window preserves manual pause. A visible window keeps playing when another application receives focus.

## Edit overlapping balloons

Open Tandem.json. Click the blue balloon's center at (649, 233), then Shift+click there to reach the stripe. Press C to recolor it. Shift+P selects the balloon. Shift+Page Up brings the whole blue group forward. Press Space to preview. Pause with F and use Shift+V to save a new static SVG. Keep the JSON for further edits.

## Recolor a sail in Fleet

Use fresh output names. The Lilac recipe (examples/lilac.recipe) selects the mint sail by ID, moves to its mast, then to the frontmost child (the pennant) and finally to the pennant's sibling (the sail). This also works when another layer covers the boat.

```powershell
.\vetorim-studio.exe --edit Fleet.json examples/lilac.recipe Lilac.json
.\vetorim-cli.exe check Lilac.json
.\vetorim-cli.exe build Lilac.json Lilac.vplay
.\vetorim-player.exe --replay Lilac.vplay examples/fleet.replay
.\vetorim-player.exe --svg Lilac.vplay examples/fleet-svg.replay Lilac.svg
```

Expect six replay assertions. Compare Lilac.svg with Gallery/Fleet.svg. Only the mint sail on the left changes to lilac.

In Studio edit mode, click the mint sail in Fleet.json. Press Shift+P, Shift+C and Shift+N in order to visit the same layers. Press C to cycle the selected fill.
