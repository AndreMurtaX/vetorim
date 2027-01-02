# API quick reference

[Documentation](README.md) / [Language reference](vetorim-script.md) / [Game cookbook](cookbook.md)

Browse the [symbol catalog](script-api.md) or search the [JSON source](api-catalog.json) with the [offline lookup tool](api_catalog.py).

## Catalog notation

Run these commands at the repository root with Python 3.10 or later.

```sh
python -B docs/api_catalog.py Slider.bindThumb
python -B docs/api_catalog.py speed.bindThumb
python -B docs/api_catalog.py play
```

The first two queries return the same entry. The last returns audio, clip and video candidates. Lookup is case-sensitive. An instance name only matches a literal example in the catalog. Unknown queries return an empty list. Use the canonical ID for integrations.

Version 1 stores symbols by unique ID in a list. Each symbol names an example with a drawing, controller, replay and expected assertion count. Signatures summarize usage. Display, Control and Group describe sets of receivers and cannot be used as declared types. T denotes a supported element type. Use the linked controller for concrete syntax and binding requirements.

After editing the JSON, run `python -B docs/api_catalog.py --write` and then `python -B tests/check_api.py --bin-dir target/debug` with the workspace binaries built. The check compares the generated page, checks explicit receiver declarations for shared member names, compiles the controllers, rejects a misspelling per entry and replays each complete example. Descriptions and type details require review. The catalog covers selected APIs and makes no claim about every overload or platform.

## Selected calls

These are selected calls from working controllers. The linked examples show the declarations and matching drawing IDs. Use [the language contract](vetorim-script.md#lexical-and-syntactic-contract) for syntax. Features in the [proposed language model](vetorim-script.md#proposed-language-and-component-model) need separate implementation evidence.

## Input and state

| Expression from an example | Behavior | Source |
| --- | --- | --- |
| `speed.bindThumb(speedKnob)` | Attach the child sprite to the slider | [Mixer](../examples/mixer.vts) |
| `speed.addEventListener(MouseEvent.CLICK, changeSpeed)` | Register the handler for presses and changes during a drag | [Mixer](../examples/mixer.vts) |
| `pace = event.currentTarget.value` | Read the percentage in the handler | [Mixer](../examples/mixer.vts) |
| `speed.value = 25` | Set a preset. The example explicitly copies it into the counter | [Mixer](../examples/mixer.vts) |
| `power.bindKey(Keyboard.RIGHT)` | Activate a control from the keyboard | [Switchboard](../examples/switchboard.vts) |
| `status.text = "ON"` | Change a label on stage | [Switchboard](../examples/switchboard.vts) |
| `pilot.bindText(pilotCaption)` | Connect an input to its caption | [Manifest](../examples/manifest.vts) |
| `pilot.addEventListener(Event.SUBMIT, savePilot)` | Handle submission separately from typing | [Manifest](../examples/manifest.vts) |
| `vent.play()` and `vent.stop()` | Start or stop the audio cue | [Airlock](../examples/airlock.vts) |

## Why a slider may not work

A [Slider](vetorim-script.md#slider) needs a static rectangular track and a passive thumb drawn after it. Make the thumb a direct leaf child at local x zero. Leave at least 100 local pixels of travel after subtracting the thumb width. Check the [drawing](../examples/mixer.json) alongside the script.

A drag that changes the rounded percentage calls the listener again. Releasing ends the drag. To debug an unexpected value, compare the thumb position and the counter in the [replay](../examples/mixer.replay). Checking only the counter can hide an incorrectly placed thumb.

## More controls

See [Label](vetorim-script.md#label), [CheckBox](vetorim-script.md#checkbox), [RadioButton](vetorim-script.md#radiobutton), [ComboBox](vetorim-script.md#combobox), [TextInput](vetorim-script.md#textinput), [Image](vetorim-script.md#image), [Audio](vetorim-script.md#audio) and [Video](vetorim-script.md#video). See the [authoring guide](rag/guide.md) for drawing fields.
