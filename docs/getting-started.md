# Your first game

[Documentation](README.md) / [Studio manual](studio.md) / [Game cookbook](cookbook.md)

Build **Rush**, a game about collecting six moving lights before the clock runs out. You can play it on the desktop without a browser. The last step also creates a web edition.

## Build the tools

Use PowerShell at the root of a Windows x64 checkout with Rust and Cargo installed. The first build needs access to uncached dependencies. Use a fresh output folder each time. Keep the same shell open for all steps.

```powershell
cargo build --locked --workspace
$out = Join-Path $PWD ("target/rush-" + [guid]::NewGuid())
New-Item -ItemType Directory -Path $out | Out-Null
```

## Create the drawing

Studio can apply a text recipe without opening a window. The [recipe](../examples/rush.recipe) starts from [an empty stage](../examples/empty.json), adds six collectibles and sets the round length with `limit 6000`. Time is in milliseconds.

```powershell
./target/debug/vetorim-studio --edit examples/empty.json examples/rush.recipe "$out/rush.json"
./target/debug/vetorim-cli check "$out/rush.json"
```

To see the drawing, run `./target/debug/vetorim-studio "$out/rush.json"`. Press **Space** to enter Preview. Click a moving light and watch the score. Return to Design with **Space** and close the window. Leave the drawing unchanged for the replay.

## Check the game

```powershell
./target/debug/vetorim-cli build "$out/rush.json" "$out/rush.vplay"
./target/debug/vetorim-player --replay "$out/rush.vplay" examples/rush.replay
```

Expect **Replay passed: 18 assertions**. The [replay](../examples/rush.replay) checks that pausing preserves time, a timeout blocks further collection and a final keyboard action can win with one millisecond left. If a check fails, confirm that the recipe and replay come from the same checkout.

## Play and share

```powershell
./target/debug/vetorim-cli web "$out/rush.json" "$out/Web"
./target/debug/vetorim-player "$out/rush.vplay"
```

Click the six targets. **Right** can collect the pink square. **Space** pauses the standalone Player and **R** restarts it. Close Player and open `Web/index.html` under the output folder for the browser version. Share the whole Web folder. Keep `rush.json` for editing.

**Try a variation.** Open a copy of the drawing in Studio. In Design, press **T** to change the time limit and **Shift+T** to inspect it. The original replay expects six seconds. Update a copy of its timing checks when changing the rules.
