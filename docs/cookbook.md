# Game cookbook

[Documentation](README.md) / [Studio manual](studio.md) / [API quick reference](api.md)

Start with an example that already has a replay. Change one rule, predict what the player should see and add an assertion to a copy of the replay.

## Build a timed challenge

Follow [Rush](getting-started.md). In the [recipe](../examples/rush.recipe), `collect` makes a target count toward victory and `limit 6000` sets a six-second deadline. In the [replay](../examples/rush.replay), look for `advance 5999` and `remaining 1`. Keep a separate loss case so a game that always wins cannot pass.

## Make two sliders independent

Open [Mixer](../examples/mixer.json) with its [controller](../examples/mixer.vts). Each track owns its thumb. The two listeners update different fields. Test a change to one while observing the other. First [build the tools and create an output directory](getting-started.md#build-the-tools) in the same PowerShell session.

```powershell
./target/debug/vetorim-cli check examples/mixer.json --script examples/mixer.vts
./target/debug/vetorim-cli build examples/mixer.json --script examples/mixer.vts "$out/mixer.vplay"
./target/debug/vetorim-player --replay "$out/mixer.vplay" examples/mixer.replay
```

Expect **Replay passed: 19 assertions**. After **Right**, `pace` should be 25 and `glow` should still be 30 in this [sequence](../examples/mixer.replay). Test focus transitions separately in the host. This replay checks values and positions.

## Connect controls to feedback

| Goal | Study | What to check |
| --- | --- | --- |
| Show a switch state | [Switchboard script](../examples/switchboard.vts) | [Hit and miss counters](../examples/switchboard.replay) distinguish the label from its surroundings |
| Collect a pilot name | [Manifest script](../examples/manifest.vts) | [Submissions](../examples/manifest.replay) change when the user submits text |
| Add a sound cue | [Airlock script](../examples/airlock.vts) | [Burst count](../examples/airlock.replay) increases on play. Listen on a supported host to verify output |

For each row open `examples/<name>.json` with the same lowercase name as the script. See the [guided workflows](workflows.md) for more examples and export instructions.
