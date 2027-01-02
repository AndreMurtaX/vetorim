# Vetorim documentation

Build a 2D game or vector animation from a drawing and optional typed controller. Start with [your first game](getting-started.md) to create a six-second challenge from an empty stage.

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
