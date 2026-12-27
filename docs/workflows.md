# Five ways to try Vetorim

Start with the current Windows workspace. Older portable kits predate these examples. Run the commands from the repository root in PowerShell. A drawing stores the artwork and a controller stores the behavior. Keep them together when you share an editable project.

## Open an example

```powershell
cargo build --locked --workspace
./target/debug/vetorim-studio examples/flight.json --script examples/fractional.vts
```

Press **Space** to enter Preview. Press **Right** twice. Each press adds an offset of eight pixels right and four pixels up to the envelope's ongoing motion. The [replay](../examples/fractional.replay) isolates those offsets by keeping elapsed time at zero. Press **R** to restart, then **Space** to return to Design. For another example, replace the drawing and controller in the second command. Unless specified, both files use the example name in `examples/` with extensions `.json` and `.vts`.

## 1. Program motion with typed values

Keep [Flight](../examples/flight.json) open with one of these controllers at a time.

| Controller | What to try |
| --- | --- |
| [Fractional](../examples/fractional.vts) | Change the Number scale in a copy. Compare the rounded movement with the integer array and distance counter. |
| [Shuttle](../examples/shuttle.vts) | Watch the frame handler update a Number against Array<Number> bounds. Compare it with the 20 ms timer. |
| [Launch State](../examples/launch-state.vts) | Use Right, Left and Up to change, inspect and reset String state. |
| [Scaled Steps](../examples/scaled-steps.vts) and [Path Sum](../examples/path-sum.vts) | Compare typed parameters, local variables and a numeric return with a bounded for loop over offsets. |
| [Flight Crew](../examples/flight-crew.vts) | Use Right and Left to move two independently instantiated Rockets with inherited fields and methods. |

The [language reference](vetorim-script.md) describes a statically checked subset. Arrays are one-dimensional numeric collections. Nested arrays and arrays of records remain proposals. Loops have a 32-iteration limit. Data classes use statically resolved instances.

## 2. Transform a display object

Use Flight with [Pivot](../examples/pivot.vts). Right sets the envelope position to (500, 100), rotates it 90 degrees and stretches its horizontal scale to 1.5. Left mirrors the basket vertically. Inspect the expected child positions in [Pivot replay](../examples/pivot.replay). Then use [Fade](../examples/fade.vts) with Flight and compare Right and Left to see alpha change independently of geometry.

## 3. Edit vector artwork

Open [Harbor](../examples/harbor.json) with [its controller](../examples/harbor.vts). Select the sail at (460, 260) in Design, press **Y** and move the incoming Bézier handle from (460, 140) to (480, 160). Press Enter, then Space and click the sail. Return to Design and use Ctrl+Z to undo the edit.

- In an empty drawing, press **Z**, place at least three anchors and drag one to curve the outline. Press Enter to close it.
- In [Prism](../examples/prism.json), use Shift+I to change the end color of the tile gradient. Shift+M starts sibling grouping. Select a second sibling and press Enter. Shift+F opens transform handles. Try them on the hub in [Vane](../examples/vane.json).
- In [Marquee](../examples/marquee.json), select the lettering and use **Shape > Edit text**. In [Glass](../examples/glass.json), compare the parent and child opacity values.
- Use **File > Import SVG** with [Capsule](../examples/capsule.svg). The importer accepts a limited set of shapes and closed paths. See the [authoring guide](rag/guide.md) for the supported subset.

## 4. Inspect clocks, tweens and scenes

Select the water in [Swell](../examples/swell.json). Shift+X opens position, opacity, rotation and shape tracks. Tab advances to the shape target at 1000 ms. Esc returns to Design. In Preview click the water to pause or resume. Left reverses the wave.

Compare [Pulse](../examples/pulse.json) for opacity keys and [Rotor](../examples/rotor.json) for rotation. In [Duplex](../examples/duplex.json), Left and Right start separate groups of motion tracks. Flight with [Daybreak](../examples/daybreak.vts) runs labeled frame actions including Sunrise at frame 50. In [Outpost](../examples/outpost.json), Left and Right switch between scenes.

## 5. Add controls and media

| Example controller | Interaction in Preview |
| --- | --- |
| [Switchboard](../examples/switchboard.vts) | Right changes a Label to ON. Left restores OFF. |
| [Manifest](../examples/manifest.vts) | Click Pilot, type a code and press Enter. TextInput accepts up to 12 uppercase letters, digits or spaces. |
| [Overlays](../examples/overlays.vts) | Left and Right toggle independent CheckBox marks. |
| [Presets](../examples/presets.vts) | Select RadioButton options with the two arrow pairs. |
| [Weather Desk](../examples/weatherdesk.vts) | Press Left then Up to choose a ComboBox entry. |
| [Mixer](../examples/mixer.vts) | Drag a Slider thumb. Right sets Speed to 25 percent. |
| [Lagoon](../examples/lagoon.vts) | Click the Image to move all its color runs together. |
| [Airlock](../examples/airlock.vts) | Right triggers an air hiss. Left stops the shared Audio channel. |
| [Scanline](../examples/scanline.vts) | Right plays a silent Video, Left pauses and Down resets. |

[Image](vetorim-script.md#image) and [Video](vetorim-script.md#video) use small opaque BMPs. All generated layers count toward the 512-object scene limit. [Audio](vetorim-script.md#audio) uses up to one second of mono PCM per cue on Windows and Web Audio hosts.

## Save and export both targets

Use unused output names. The Studio project preserves the original controller. The CLI exports a standalone Player file and a web folder.

```powershell
./target/debug/vetorim-cli check examples/scanline.json --script examples/scanline.vts
./target/debug/vetorim-studio --project examples/scanline.json examples/scanline.vts scanline.vproj
./target/debug/vetorim-cli export scanline.vproj scanline-release
./target/debug/vetorim-player --replay scanline-release/project.vplay examples/scanline.replay
./target/debug/vetorim-player scanline-release/project.vplay
```

Expect 19 replay assertions. Open `scanline-release/Web/index.html` to try the browser export. Keep the Web folder intact.

## Reproduce the evidence

With Rust dependencies cached and Python and Node on PATH, run `python -B tests/workflows.py`. It builds a fresh copy offline, checks the bundled exports, creates Studio projects, exports each and compares replay results in Player and a simulated JavaScript host. Run `python -B tests/validate.py` for workspace checks including Studio preview tests. See [development evidence](development.md) for GPU coverage. These checks do not establish real-browser behavior, audible output or manual desktop interaction.
