# Vetorim | Windows authoring preview

This local debug build contains the editor, command-line tools, standalone Player, sample projects and an offline authoring guide. Keep the folder writable. No Rust installation is needed to run the included executables.

## Play

- Open **Rush** and double-click **Play.exe**. Collect all six moving lights in six seconds. Right collects the pink square. Press R to restart.
- Open **Pace** and double-click **Play.exe**. Compare the orange circle with the turquoise diamond. Click each to pause or resume its motion. Down toggles the diamond. Space pauses the whole scene.

Keep each Play.exe beside its own project.vplay. Closing the window ends playback.

## Make a project

1. Double-click **vetorim-studio.exe**. The built-in Lake scene opens.
2. Choose File → Open source and select **Rush.json** or **Pace.json** from this folder. To start with an empty stage use Ctrl+N.
3. Drag a shape. Use C to change its color. Press M on a moving object to switch between smooth and linear movement.
4. Press Space to preview and Space again to edit. Press Shift+S to save a new JSON document. Choose a fresh name such as MyScene.json.
5. Press Shift+E to export for Player. Use a new path such as MyScene.vplay. Exporting alone does not save the editable source.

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

In Studio, start preview with Space and pause with F. Press N to step 100 ms at a time. Use Ctrl+B or File → Save paused or final frame to choose a new BMP name. Finished games also allow capture. This requires a wgpu adapter. Save your editable JSON separately.

Run `.\vetorim-player.exe --capture Rush.vplay examples\rush-frame.replay Rush.bmp`. Open Rush.bmp to see the stage after one collection. Use a fresh output name each time. The 900 × 540 image excludes the status bar.

## Offline authoring guide

Read `docs/rag/guide.md` or index docs/rag/vetorim-v1.jsonl in a local retrieval tool. To search the included material with Python, run `python -B docs/rag/search.py linear smooth easing`. The guide includes developer verification instructions that require a source checkout.