# Studio manual

[Documentation](README.md) / [First game](getting-started.md) / [Script reference](vetorim-script.md)

This guide describes the Windows workspace build. The [IDE design](studio-architecture.md) describes future work separately.

## Find an object and edit it

From the repository root, open the Mixer example.

```powershell
./target/debug/vetorim-studio examples/mixer.json --script examples/mixer.vts
```

In Design, click the Speed track. If its thumb covers the part you want, use **Tab** or **Shift+Tab** and check the selected ID in the status bar. A child moves relative to its parent. **Ctrl+Z** undoes one edit and **Ctrl+Y** redoes it. A drag counts as one edit. Keep the sample unchanged while following this guide.

## Check the controller

Press **F4** in Design with a controller attached. In [Mixer](../examples/mixer.vts), find `speed.bindThumb(speedKnob)` and the `changeSpeed` handler. Use **Check script** to validate a draft. A parser error points to a line and character column, starting at one. Fix the first error and check again. Use **Save project copy** for a separate editable project. See [controller editing](vetorim-script.md#edit-a-controller-in-windows-studio) for recovery on failure.

## Inspect a running scene

| In Studio | Effect |
| --- | --- |
| Space | Switch between Design and Preview and reset playback |
| B in Preview | Inspect from time zero, paused |
| N in Preview | Advance 100 ms and stay paused unless the round ends |
| F in Preview | Pause or resume |
| R in Preview | Restart and play |

Try dragging Speed and Light separately in a running preview. **Left** toggles the Speed lock. Unlock it, then press **Right** to select 25 percent. The [Mixer replay](../examples/mixer.replay) shows the expected thumb positions. On Windows, leaving the window during an active slider drag by switching focus interrupts that drag. After returning, press again to move it. A visible timed scene can keep counting down while focus is elsewhere.

## Save the right artifact

Use **Shift+S** in Design to choose a fresh drawing path. A JSON drawing alone does not carry a separate controller file. Keep both sources or use a [paired project](workflows.md#save-and-export-both-targets). Use the CLI to export a checked project for Player and the web.

See [all Studio controls](../README.md#studio-controls), [recovery after interruption](../README.md#recover-after-interruption) and [platform checks](platforms.md).
