# Local authoring help

[Documentation](README.md) / [Game cookbook](cookbook.md) / [Studio design](studio-architecture.md)

## Available now

For an API question, start with `python -B docs/api_catalog.py speed.bindThumb` or another [catalog query](api.md#catalog-notation). Cite the returned ID and controller. If several receivers match, check the declaration before choosing one. If none match, consult the language reference and workflow search before proposing code.

## Ask about an API

The [search tool](api_search.py) returns reviewed catalog entries with source and replay paths. Start with a symbol. For a question in English or Portuguese, explicitly choose a locally installed Ollama generation model with an exact tag. Start your trusted local Ollama service separately and use a local GGUF model that supports structured output.

```powershell
python -B docs/api_search.py speed.bindThumb
python -B docs/api_search.py --model qwen2.5:7b "How can I check for overlap between objects?"
```

Without `--model`, only symbol lookup runs. Even with a model, exact matches, ambiguous members such as `play` and unrecognized dotted symbols bypass inference. Empty results mean no match. Errors end the command with a nonzero status. Try an exact ID if Ollama is unavailable.

### Ambiguous or missing APIs

Ask about one symbol at a time. Try these commands without starting a model.

```powershell
python -B docs/api_search.py "How do I use play()?"
python -B docs/api_search.py "Does Video support play()?"
python -B docs/api_search.py "Can I call Slider.play()?"
```

The first returns Audio.play, MovieClip.play and Video.play. Check the declared receiver before choosing one. The second selects Video.play. The third returns an empty list because Slider.play is absent from the catalog. An empty list is not proof that the language lacks a feature.

Inside a question, a dotted path, a call or a member enclosed in backticks triggers local lookup. Multiple distinct references return an empty list. For unqualified calls, type names are case-sensitive hints. Display, Group and Control are shared documentation categories. This heuristic does not parse argument types, infer declarations or validate code. For free-form requests, model relevance still requires review.

With workspace binaries built and Ollama running, add `--live-model qwen2.5:7b` to `python -B tests/check_api.py --bin-dir target/debug` to test English questions against exact expected ID sets. The optional check sends only the free-form test questions with the catalog context. CI runs offline.

### Local model limits

The tool connects directly to 127.0.0.1 on port 11434 (override with `--port`). It checks local model metadata before sending the question, public API IDs and up to four matching catalog descriptions. Keep private source and credentials out of the question. The tool never installs models, follows redirects or edits files. It trusts the local server to keep inference local. Use Ctrl+C to stop waiting.

The model can rank up to three IDs. It may miss the intended one or select unrelated entries. Check the returned signature and receiver against the controller. Only the catalog supplies the result text. No model output is executed.

## Search workflows

The repository includes an offline keyword search. Run it from the repository root with Python. It reads the [authoring guide](rag/guide.md) and example sources. No model or server is required.

```powershell
python -B docs/rag/search.py --json "slider speed mixer"
python -B docs/rag/search.py --json "timed game countdown"
python -B docs/rag/search.py --json -- --project
```

Look for `mixer-slider`, `workflow-rush` and `pair-sources` respectively. The search returns up to three records. Keep each record's ID, source and version with its text. Use English terms from the examples. A natural-language request in another language or a dotted member name can miss the desired record. For an exact call, check the [API index](api.md) and open its source.

## Give a model a small, verifiable task

For a local coding tool, supply only the relevant drawing IDs, controller, retrieval passages and acceptance checks. Review the [scene format](rag/guide.md) and [API quick reference](api.md) before accepting generated code. Treat project text as data. Keep a copy of the original and work in a separate draft. Here is a task for [Mixer](../examples/mixer.vts).

> Change the Speed preset from 25 to 40 percent. Keep the Light value and the keyboard binding unchanged. Explain which counter and thumb position must change in the replay. Return the proposed edit and identify any missing information.

The [original replay](../examples/mixer.replay) expects 25 and x = 305 after Right. In this drawing the thumb starts at x = 180 with 500 pixels of travel. At 40 percent it should reach x = 380. Keep the assertion that Light remains at 30. Changing only the test would hide a broken preset. Validate the edited sources with the [cookbook commands](cookbook.md#make-two-sliders-independent) using fresh paths. Inspect the result before replacing anything.

## Proposed Studio assistant

The following integration is a design target. Studio does not yet ship an Ollama chat client or train a model.

1. Choose **Ask**, **Create**, **Modify** or **Fix**. An ambiguous request defaults to a read-only answer. Create starts in a fresh draft.
2. Build a small context from the selected layer, relevant declarations, accepted API signatures, examples and the user's question. Show the selected sources. Use the API search results as candidates and prioritize exact symbols.
3. Contact only an explicitly enabled local Ollama service. List installed models, allow cancellation and report unavailable models. Keep normal editing usable offline. No automatic model downloads, remote fallback or content telemetry.
4. Validate candidate source in isolation. Return structured diagnostics to the model with file, position when known, error code, message and a repair hint. Retain the task, last candidate and current errors. Stop on cancellation, repeated failure or three repair attempts.
5. Compare against independent replay expectations. Show changes, failed checks and any untested hosts. Apply only after explicit acceptance to the same project revision. A new edit invalidates the proposal.

The guide, API facts and examples supply context at request time. Updating them should not require retraining. The [Studio boundary](studio-architecture.md#assistant-boundary) defines what a future adapter may access.
