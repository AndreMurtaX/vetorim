# Vetorim documentation

Build a 2D game or vector animation from a drawing and optional typed controller. Start with [your first game](getting-started.md) to create a six-second challenge from an empty stage.

## Try Ember Run

Launch the experimental [native downhill example](../crates/vetorim-render/examples/ember_run.rs) from the repository root with `cargo run --locked -p vetorim-render --example ember_run`. Press Space to start, pause or resume. Tap Left or Right to steer in two-meter steps, or drag across the stage. Up jumps and Down brakes briefly. Press R to reset, then Space to launch again.

Follow the flags for 720 meters. Deep snow beyond the blue markings slows the sled. Steer around dark rocks or jump over them. The timer tracks simulation time. This Rust rendering experiment runs separately from Studio and the web exporter. See the [projection limits](architecture.md#3d02---chase-camera-and-clipping).

The camera turns with steering and follows the upcoming bend. Press Space to pause at an obstacle and see how its position changes relative to the sled. To inspect a repeatable mid-jump view without opening a window, run `cargo run --locked -p vetorim-render --example ember_run -- --turn turn.bmp` with a new output path. This capture requires a compatible GPU.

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
