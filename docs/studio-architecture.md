# IDE01 | Studio architecture

[Documentation](README.md) / [Current Studio manual](studio.md) / [Engineering decisions](architecture.md#confirmed-decisions)

**Status.** This is a design specification for desktop authoring. It introduces no new panels, package dependencies, file formats or model services. The [current manual](studio.md) describes what can be used today. Windows is the first implementation target. Validate native macOS and Linux hosts separately.

## One project, four views

The goal is to let an author select a layer, find its behavior, observe a running frame and evaluate a proposed edit without losing their place. A first launch should offer a blank drawing, a checked example and recent projects. Restore tabs only for existing files. Never discard a recovery draft to restore a session.

| Proposed workspace | Main surface | Context and actions |
| --- | --- | --- |
| Design | Stage and timeline | Project tree, assets, layer hierarchy, properties and transform tools |
| Code | Typed controller and related drawing | Symbol completion, signature help, go to declaration, search and diagnostics |
| Debug | Running preview beside source | Pause, inspect frame and fields, inspect a failed replay, then return to the source |
| Assistant | Request and proposed changes | Selected context, progress, cancel, diff, validation and explicit acceptance |

Keep the project tree on the left, the active document in the center and contextual tools on the right. A shared problems panel below the document should navigate to the source. Allow the stage and code to stay visible together. Commands in menus, keyboard shortcuts and a searchable palette should use the same enablement rules. Retain keyboard navigation and a visible focus indicator when panels collapse. Line stepping and breakpoints require source mapping and separate runtime design.

## Document ownership

Studio owns editable sources and project state. A document has an identity, a revision, a saved baseline and an optional draft. Selection refers to a stable layer ID within its document. Use one drawing model for tree, inspector and stage. If a text edit cannot be parsed, retain its draft and mark the last valid preview as stale.

| Transition | Required behavior |
| --- | --- |
| Select an object | Highlight its layer and properties. Navigate to its controller declaration or explain why there is no binding |
| Edit a property or drag | Update views from one revision. Commit one undo entry per completed gesture. Cancel restores the previous value |
| Rename a layer | Validate dependent references together. Reject conflicting IDs without partially editing the controller |
| Check a draft | Associate results with document and revision. Ignore late diagnostics. Show the original error when location or hint is unavailable |
| Preview | Compile a snapshot. Use the same engine as Player. Keep runtime positions, score and clock out of editable source |
| Lose and regain focus | Preserve completed input, end the captured drag and require a new press. Returning focus must not resume the gesture |
| Save or close | Keep dirty state on failure. Preserve recovery data. Offer save, discard or cancel before replacing dirty work |

Undo and redo must invalidate outstanding results even if text happens to match an older revision. A stale preview may stay visible with its original revision label. Disable export of the current draft until that revision passes validation.

## Boundaries and trade-offs

- **V01 and V07.** Keep the current Rust workspace and [package graph](architecture.md#confirmed-decisions). Begin with internal Studio modules and message types. A new crate or external protocol needs a separate decision.
- **V02.** Studio coordinates files, history, editor views and jobs. Player stays independent of authoring, model services and compiler access. The CLI remains the repeatable path for validation and export.
- **V03 and V04.** Use shared stage rendering and display hierarchy for preview. Keep editor overlays, selection handles and panel state outside scene serialization. Reusing the renderer limits visual drift but still requires host tests.
- **V05.** The compiler owns type checks and source diagnostics. The VM executes bytecode. Build authoring metadata from public language facts and compiler results. Avoid embedding editor objects or model instructions in bytecode.
- **V06.** Retain native and browser exports. Mark results by host. A native replay checks behavior in Player. A Node simulation and a real browser run provide different evidence.

A docked interface costs more layout and focus handling than the current stage window. Prototype one linked stage and inspector before choosing a UI toolkit. No stable plugin API or change to the script grammar is implied.

## Assistant boundary

Run optional inference off the UI thread. Each request carries a job ID, document ID and revision. Deliver progress and candidates through a bounded queue. Drop cancelled, duplicate and outdated replies. Require explicit local opt-in. Reject non-loopback endpoints and redirects, restrict context to selected project data and keep credentials and unrelated files out of requests.

The model can suggest changes to editable sources. It cannot invoke a shell, save, export, publish, install plugins or change tests used to judge its own proposal. Studio chooses the allowed checks and runs them on temporary copies with time and output limits. The author reviews the diff and can apply it as one undoable edit. Rejecting, cancelling or losing the model leaves the original intact. See [local authoring help](assistant.md#proposed-studio-assistant).

## Documentation maintenance

Keep English source documentation searchable by task and by symbol. The documentation index links existing references without moving their historical paths. Start with a curated [API quick reference](api.md). A later catalog should supply completion, hover help and model context from the same signatures, with stable identifiers, availability, constraints, an example and a replay for each entry. Complete API coverage is a future milestone.

| Change | Update together | Evidence |
| --- | --- | --- |
| Studio command | Studio manual, shortcut reference and relevant search passage | Keyboard and menu actions agree |
| Script member | Language reference, API entry, controller and replay | Valid example compiles and an invalid use produces a diagnostic |
| Scene field or recipe | Format, guide, examples and regenerated corpus | CLI check and retrieval replay |
| Export behavior | Cookbook and host support notes | Separate Player and web results |
| New guide | Index, source kit and documentation check | Links resolve in the distributed inventory |

## First implementation slice

Open Mixer in Design. Select Speed, show the matching ID and navigate to its handler. Edit a preset in a draft. Show the exact diagnostic for a broken draft and retain the prior preview. Repair it, preview the new value, then undo. Close and reopen without changing the original example. Test focus loss across panels, a missing file and an outdated job reply. This slice must work with no model installed. Defer inference until the same workflow accepts a validated candidate through an ordinary editor command.
