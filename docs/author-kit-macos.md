# Vetorim | Experimental macOS command-line kit

## Check Metal playback

Use a native Python and Rust installation. From the source root, build into a new folder with `python3 -B tests/preview.py target/MacKit --graphics`. A successful run checks 20 bundled launchers and two bitmap captures. From the resulting kit directory, run `./Rush/Play --replay examples/rush-pixels.replay` for 22 pixel checks among 26 assertions. To inspect a frame, use `./vetorim-player --capture Rush.vplay examples/rush-frame.replay RushFrame.bmp` with a fresh output name. Run `./Rush/Play` to try a visible window. Visible interaction requires separate confirmation.

## Start with a built-in project

From the kit directory run `./vetorim-studio --template starlock MyGame.vproj` or `./vetorim-studio --template tidepost MyHarbor.vproj`. Always choose a fresh name. Run `./vetorim-cli export MyGame.vproj GameRelease` and `./vetorim-player --replay GameRelease/project.vplay examples/starlock.replay` for 29 checks of the game. For the animation use `./vetorim-cli export MyHarbor.vproj HarborRelease` and `./vetorim-player --replay HarborRelease/project.vplay examples/tidepost.replay` for 30 checks.

## Inspect signed movement

In the P42 kit directory run `./vetorim-studio --project examples/starlock.json examples/grid-step.vts Grid.vproj` with a fresh name. Run `./vetorim-cli export Grid.vproj GridRelease` and `./vetorim-player --replay GridRelease/project.vplay examples/starlock.replay` for 29 checks. The script contains a block comment and uses a single signed movement constant.

## Browse the examples

Open index.html in this folder to browse all 13 scripted projects offline. Use Tab and Enter to follow a play link, then Back to return. Each card names the matching editable .vproj folder.

## Export a project to desktop and web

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

### Visible native input

In a logged-in Mac desktop session, run `./Controls/Play` from the built kit. Bring the Player to the front. Use short key presses and click inside the stage.

1. Click the amber pause bars twice. The envelope and basket stop and the pad dims on the first click. The second click must leave them stopped.
2. Press Right. Both tracks resume and the amber pad lights up.
3. Press Left twice. Confirm the same stopped state, then click the green triangle to resume.
4. Press Space to freeze the whole player. Click the amber bars and press Left. Press Space again. Both tracks should still move and the amber pad should still be lit.
5. Press Left, then R. Check that both tracks restart with the amber pad lit. Close the window and check that the terminal prompt returns.

Record the source ZIP hash, macOS version, machine architecture, the first failed step and any terminal diagnostics. A replay or browser run alone cannot confirm AppKit input.

### Automated and browser checks

Run `./Controls/Play --replay examples/controls-input.replay` for 21 checks of the mixed input sequence. This sends logical Player events and resets the engine directly. It cannot test window focus, mouse coordinates from AppKit, the physical R key or closing the window.

Run ./Controls/Play --replay examples/controls-state.replay to check 18 input assertions without a window.

Open Controls-Web/index.html to try both buttons. Inside the stage, click the two bars on the amber pad twice. The first click stops both tracks and dims the pad. The second has no effect. Click the triangle on the green pad to continue. Left and Right use the same handlers. The separate Pause button outside the stage freezes the whole player.

## Try Scoreboard

Run ./Scoreboard/Play --replay examples/scoreboard.replay to verify 94 assertions without a window.

Open Scoreboard-Web/index.html for the browser version. Click the sun three times to earn 30 points and light all five lamps. Click the basket once to save. Click the balloon six times to empty the meter, then click it again to restore the saved score. Press R to restart. Compare Bonus.vproj and Scoreboard.vproj to see how the second drawing adds a meter. The refreshMeter method updates all five covers.

## Control two timelines

Run `./Dispatch/Play --replay examples/dispatch.replay` for 15 headless checks. Open Dispatch-Web/index.html to try the scripted web version. Click the balloon panel or press Right to toggle the envelope. Click the badge or press Left to toggle the basket. Both share one handler in Dispatch.vproj/controller.vts. Click the sun to return the balloon home. Press R to restart.

## Try Hold and Capacity

Use Hold-Web/index.html or Capacity-Web/index.html for the web versions. In Hold, press Right twice and Left once. Only the first pause of each moving track counts. Click the sun to resume both. The two-stop limit lasts until restart. In Capacity, click the balloon to pause, click the basket twice to board two passengers and click the balloon to depart. The sun adds a seat up to five. Press R to restart.

## Try Airmail

Run `./Airmail/Play --replay examples/airmail.replay` for 16 headless checks. Open Airmail-Web/index.html for the web version. Lives and points appear in the playback status. Click the sun to earn 25 points, the balloon to lose 10 points and one life, or the basket to refill lives and reset points. After three misses click the sun to pause the balloon. Press R to restart. Edit Airmail.vproj/controller.vts to change the reward, then rebuild to a new destination with `./vetorim-cli web Airmail.vproj MyAirmail`.

## Play Starlock

Run `./Starlock/Play --replay examples/starlock.replay` from this directory for 29 headless checks. For the offline web version open Starlock-Web/index.html and keep the adjacent files in place.

Steer with arrows or the turquoise buttons. Avoid the red mines. Once the ship reaches the gold station, click the padlock and then the exposed star. A check mark confirms victory. Press R to restart. If you need a route, try Up, Right, Up, Up, Right, Right, Right.

Use `./vetorim-cli check Starlock.vproj` from the kit folder to validate your changes. To explore movement, shortcuts and contact tests, build examples/flight.json with examples/pilot.vts, examples/helm.vts or examples/docking.vts. For example, run `./vetorim-cli web examples/flight.json --script examples/pilot.vts MyPilot` with a fresh output name.

## Start with an editable project

Use the command line to check projects. The experimental graphical Studio requires an active desktop and Metal. This kit walkthrough tests the command line.

Airmail, Boarding, Bonus, Capacity, Controls, Dispatch, Flight, Hold, Scoreboard, Starlock, Sunvault, Tickets and Tidepost each have a .vproj folder with scene.json and controller.vts. Copy both files together. Changes to this folder do not update the bundled Player or web page until you rebuild. From the kit directory run `./vetorim-cli check Tidepost.vproj` and `./vetorim-cli web Tidepost.vproj MyHarbor` with a fresh destination. The examples folder contains separate reference copies.

## Generate a controller and try a guarded action

From the kit directory run `./vetorim-studio --starter examples/flight.json envelope Balloon.vproj` with a fresh output. Inspect Balloon.vproj/controller.vts. Run `./vetorim-cli web Balloon.vproj MyBalloon` to a new directory. Open MyBalloon/index.html and click the balloon to pause it. The basket keeps moving.

Open Boarding-Web/index.html. Click the basket to dock, then click the sun three times. The guard issues at most two tickets. Click the balloon twice to start and stop the flight. A third click does nothing until you click the sun again. The matching source is Boarding.vproj/controller.vts.

## Tickets and the controller tools

Run `./Tickets/Play --replay examples/tickets.replay` for 16 checks. Rebuild the web application with `./vetorim-cli web examples/flight.json --script examples/tickets.vts MyTickets` using a new folder.

Open Tickets-Web/index.html for the bundled offline page. The language guide uses workspace paths. In this kit, use the executables in this folder and fresh local output names instead of target/debug and target paths.

## Scripted projects

Use `./Sunvault/Play --replay examples/sunvault.replay` and `./Flight/Play --replay examples/flight.replay` for headless playback.

Open Tidepost-Web/index.html and click the sun, lighthouse lamp and ferry windows. To check the same controls in the bundled Player, run `./Tidepost/Play --replay examples/tidepost.replay` from the kit root. Expect 30 assertions.

Open Sunvault-Web/index.html or Flight-Web/index.html with the adjacent CSS and JS files in place. In Sunvault, toggle the circle and triangle, press the green arrow and click the uncovered star. In Flight, click the balloon to pause its travel or the sun to reset it. Edit the JSON and VTS files under examples. The bundled games and pages are snapshots. Rebuild to fresh paths using the commands in docs/vetorim-script.md with this folder's tools.


Use Terminal in the folder containing this guide. The kit targets the architecture of the local Rust toolchain and Python process. The VS135 source passed Metal and hidden AppKit checks on Apple Silicon. Native verification of this packaged kit is pending. The remaining command-line examples can run without a window. Builds are unsigned and architecture-specific.

## Replay the seven scenes

```sh
./Rush/Play --replay examples/rush.replay
./Pace/Play --replay examples/pace.replay
./Skiff/Play --replay examples/skiff.replay
./Fleet/Play --replay examples/fleet.replay
./Trio/Play --replay examples/trio.replay
./Crosswind/Play --replay examples/crosswind.replay
./Tandem/Play --replay examples/tandem.replay
```

Run `./vetorim-cli inspect Trio.json` to check collection_controls. The three bound arrows can satisfy the two-star goal without clicks.

Tandem starts from examples/balloon.json. Apply examples/tandem.recipe to recreate the two balloons. Left controls red and Right controls blue. Gallery/Tandem.svg shows them at 1025 ms.

Crosswind uses all four arrows. To recreate its automatic bindings run `./vetorim-studio --edit examples/empty.json examples/crosswind.recipe Gems.json` with a fresh output name. Gallery/Crosswind.svg shows the four gems at 800 ms.

Trio requires two of three stars in three seconds. Gallery/Trio.svg shows the remaining star after victory. To change the goal, save `goal 3` as harder.recipe and run `./vetorim-studio --edit Trio.json harder.recipe Harder.json` with a fresh output name.

Gallery/Fleet.svg shows the mint sail paused on the left while the original boat reached the right. To recreate Fleet, apply examples/fleet.recipe to Skiff.json with Studio --edit. Choose a fresh output file.

Expect 18, 10, six, six, 17, 14 and 13 assertions respectively. Preserve the executable name Play, its execute permission and the adjacent project.vplay. The replay files simulate game input and elapsed time. Pixel assertions require a Metal adapter and separate verification.

## Author and inspect an animation

Choose unused names for every output. Keep the JSON source for subsequent edits.

```sh
./vetorim-studio --edit examples/empty.json examples/skiff.recipe Boat.json
./vetorim-cli check Boat.json
./vetorim-cli build Boat.json Boat.vplay
./vetorim-cli inspect Boat.vplay
./vetorim-player --svg Boat.vplay examples/skiff-svg.replay Boat.svg
./vetorim-player --bundle Boat.vplay Boat
./Boat/Play --replay examples/skiff.replay
```

Open Boat.svg to see the sail at 4800 ms. Compare it with Gallery/Skiff.svg. Gallery/Pace.svg shows two motion curves at 500 ms. Gallery/Rush.svg shows five lights after one collection. These are static images.

## Author a timed game

```sh
./vetorim-studio --edit examples/empty.json examples/rush.recipe Game.json
./vetorim-cli check Game.json
./vetorim-cli build Game.json Game.vplay
./vetorim-player --replay Game.vplay examples/rush.replay
./vetorim-player --svg Game.vplay examples/rush-svg.replay Game.svg
```

Expect 18 assertions from the full replay. The second replay stops after the first collection. For offline help read docs/rag/guide.md or run `python3 -B docs/rag/search.py timed game countdown`.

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
