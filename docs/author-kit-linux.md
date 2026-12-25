# Vetorim | Experimental Linux authoring preview

This folder is for native x86-64 GNU/Linux testing on Debian and Ubuntu. Native verification is pending. Run the commands from a writable copy of this folder on a filesystem that permits execution. Preserve the executable bits and the exact spelling of each Play file when copying.

## Start with a headless check

```sh
./Rush/Play --replay examples/rush.replay
./Pace/Play --replay examples/pace.replay
```

Expect 18 assertions for Rush and 10 for Pace. With a Vulkan adapter, repeat with examples/rush-pixels.replay and examples/pace-pixels.replay to check 26 and seven assertions respectively. Offscreen rendering excludes window decorations and the status bar.

With a working Vulkan adapter, run `./vetorim-player --capture Rush.vplay examples/rush-frame.replay Rush.bmp` to save the final stage in a new file. Use a new filename on each run.

## Play and edit

The experimental windows require X11 or XWayland with DISPLAY set, XKB detectable repeat, the fixed X11 font, a compatible 24-bit TrueColor visual and Vulkan. A Wayland-only session without XWayland is unsupported.

```sh
./Rush/Play
./Pace/Play
./vetorim-studio Rush.json
```

Collect six moving targets in six seconds in Rush. Right collects the pink square. R restarts the round. In Pace, click a shape to toggle its motion. Down controls the diamond.

In Studio, Space enters and exits preview. Drag a shape in edit mode. Press C to change its fill or M to change its motion curve. S saves a numbered JSON copy and E exports a numbered .vplay file in the launch directory. The window uses keyboard controls without Windows menus or file dialogs. At the close prompt, Esc resumes editing and Shift+F12 discards unsaved changes.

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
