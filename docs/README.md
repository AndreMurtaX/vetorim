# Vetorim documentation

Build a 2D game or vector animation from a drawing and optional typed controller. Start with [your first game](getting-started.md) to create a six-second challenge from an empty stage.

## Preview a scripted 3D scene

On Windows run [SpiresStudio.cmd](../SpiresStudio.cmd) in a checkout with cached dependencies, or use the first command below. The second command opens the regular editor for the same drawing and script.

```shell
cargo run --locked -p vetorim-studio -- --preview-3d examples/spires.json examples/spires.vts
cargo run --locked -p vetorim-studio -- examples/spires.json --script examples/spires.vts
```

Use the arrow keys to move the orange probe along the cross. Return to the center to change axes. A and D orbit the scene, W and S tilt the camera, Z and X zoom. Space freezes the simulation while the camera remains active. R reloads the saved drawing and script, restarting the controller while retaining the view and pause state. A failed load keeps the last working pair. Append a new BMP path to the first command to capture the initial frame without opening a window.

Click a visible column to highlight it in gold and open the inspector. The panel opens away from the click. Use the minus and plus buttons while running or paused. Close it with the top-right X or click empty space. To start with a selection, add `--select probe` after the script path and before any BMP output path.

With a column selected, click a tool or press its shortcut. To open directly in a mode, append `--tool move`, `--tool size` or `--tool turn` after the optional selection and before the BMP path.

| Tool | Mouse gesture |
| --- | --- |
| 1 Move | Drag a red X, green Y or blue Z arrow along its shaft. |
| 2 Size | Drag a square along the object's width, height or depth axis. Width and depth expand on both sides. The base stays at the same elevation. |
| 3 Turn | Drag around the gold ring. Clockwise increases yaw. |
| G Grid + Snap | Toggle the ground grid and snapping. Each grid interval spans 40 units. Drags change values in steps of 8 units or 5 degrees from the starting value. Turn this off for single units or degrees. |

The simulation and camera hold still during a drag. Release to record one edit or press Esc to cancel. Losing mouse capture on Windows keeps the last applied value. If an axis points straight at the camera or a handle is covered, orbit or zoom out, or use the inspector.

| Property | Effect | Step |
| --- | --- | --- |
| X, Y, Z | Offset from the scripted placement, positive right, up and forward | 8 units |
| Width, Height, Depth | Footprint width, height above the base and footprint length | 8 units |
| Yaw | Rotation about the vertical axis through the center | 5 degrees |

Q and E change depth. F or **Reset object** restores all seven defaults of the selected layer. On Windows use Ctrl+Z and Ctrl+Y to undo and redo edits. On macOS use Command+Z and Command+Shift+Z. Ctrl+Z and Ctrl+Y also work in the Mac preview. Undo during a drag cancels only that gesture and keeps the redo history. R reloads the drawing and controller and clears unsaved adjustments and history on success.

**Save** writes all layers to a new numbered snapshot beside the drawing, for example `spires.json.v3d-0001`. Select any column and click **Load** to restore the highest numbered snapshot, including after reopening the preview. Match by exact layer ID. Reordering is safe. Renamed, missing, duplicate or additional IDs reject the snapshot without applying any changes. Move an invalid latest file aside to access the previous one. Camera and game state stay separate. Neither action modifies the drawing or the controller.

Edit [the drawing](../examples/spires.json) and [the controller](../examples/spires.vts) to experiment. Each solid rectangle starts as a column with a square footprint. Width sets both base dimensions and height sets elevation. Moving a layer right increases X, moving it up increases Z. The stage center is the world origin on the ground. Use up to 40 opaque rectangles with translation only. The preview forwards arrow bindings and advances the existing engine. Preview clicks stay local and never trigger script events. Camera and depth changes leave the drawing and regular 2D exports unchanged. See the [projection contract](architecture.md#3d05---reusable-projection-and-studio-preview).

## Try Ember Run

Launch the [native downhill game](../crates/vetorim-render/examples/ember_run.rs) from the repository root with `cargo run --release --locked -p vetorim-render --example ember_run`. Use Left or Right on the start screen to select a challenge. Press Space to launch.

| Level | Gold gems needed out of 22 | Time | Shield points |
| --- | ---: | ---: | ---: |
| Suncrest / Easy | 6 | 60 s | 6 |
| Cinder Pass / Sport | 12 | 45 s | 4 |
| Polar Veil / Expert | 18 | 35 s | 2 |

Reach the finish at 720 meters with enough gems, time and at least one shield point. The last tick counts. Line up the white pointer with the gold zone below the score. Tap Left or Right to move two meters or drag across the stage. Up jumps over rocks and Down brakes briefly. You can collect while airborne. Deep snow beyond the markings slows the sled.

On the descent, tap Up again when UP LAND appears. A clean touchdown within 240 ms earns 200 points and a speed boost. M toggles Windows sound. Your setting lasts until exit. See the [release checks](ember-release.md).

Every gem adds speed and scores 100 points times the current streak, up to five times. Missing a gem or hitting a rock breaks the streak. Rocks also cost a shield point. Finishing successfully adds one point per remaining hundredth of a second and 250 per remaining shield point. Each level keeps its best winning score until exit.

Space pauses or resumes during play. After a loss, Space retries. After a win, Space selects the next challenge, cycling to Easy after Expert. R returns to the level selector. This native game runs separately from Studio and the web exporter. See the [projection limits](architecture.md#3d02---chase-camera-and-clipping).

The camera turns with steering and follows the upcoming bend. Press Space to pause at an obstacle and see how its position changes relative to the sled. To inspect a repeatable mid-jump view without opening a window, run `cargo run --release --locked -p vetorim-render --example ember_run -- --turn turn.bmp` with a new output path. This capture requires a compatible GPU.

## Where your game runs

| Goal | Open | What runs |
| --- | --- | --- |
| Edit and try a change | Drawing or editable project in Studio | Native Studio Preview |
| Play on a desktop | Compiled `.vplay` in the standalone Player | Native runtime without a browser or IDE |
| Share a web version | Exported `index.html` with its sibling files | JavaScript and Canvas 2D in a browser |

Keep the editable drawing and controller. The two distribution formats serve different hosts. See [platform evidence](platforms.md) for the scope of the desktop checks.

## Choose a task

| I want to | Start here | Next |
| --- | --- | --- |
| Draw and preview | [Studio manual](studio.md) | [Five guided workflows](workflows.md) |
| Build a mechanic | [Game cookbook](cookbook.md) | [Editable examples](../README.md#explore-the-examples) |
| Write a controller | [Vetorim Script](vetorim-script.md) | [API quick reference](api.md) and [symbol catalog](script-api.md) |
| Define a scene | [Scene format and recipes](rag/guide.md) | [CLI commands](../README.md#command-line) |
| Use local authoring help | [Search and assistant design](assistant.md) | [Retrieval corpus](rag/vetorim-v1.jsonl) |
| Distribute a project | [Export both targets](workflows.md#save-and-export-both-targets) | [Standalone checks](../README.md#verify-a-standalone-project) |

## Maintain the tools

Read the [engineering decisions](architecture.md) for current boundaries, the [Studio design](studio-architecture.md) for the proposed IDE, and the [development log](development.md) for verification and known limitations. Follow the [contributor instructions](../AGENTS.md). The [documentation maintenance checklist](studio-architecture.md#documentation-maintenance) describes how to keep examples, search and help aligned.
