# Vetorim architecture

Vetorim is a Rust environment for authoring 2D games and interactive vector animations. A creator should be able to distribute a project to a standalone player without including the editor or compiler.

## 3D07 - AppKit preview history

The menu-free 3D window has its own AppKit input mode. Pass history shortcuts to the existing gesture and inspector handlers without enabling editor shortcuts or changing Player input. Unmodified Z still zooms. Undo before release restores the starting transform without consuming an older edit. A late release after cancellation leaves the restored state intact.

## 3D07 - Direct manipulation in the Studio preview

[Handles](../apps/vetorim-studio/src/preview3d/gizmo.rs) use the selected source layer and its projected mesh center. The toolbar and inspector consume their own hits before handle tests and scene picking. Move uses world axes. Size rotates the horizontal basis by the object's yaw. The projected length of a 32-unit segment at press time sets a constant sensitivity throughout the gesture. This approximation keeps input deterministic across event rates but may drift relative to the cursor over large perspective changes. Very short projections are omitted. The ring measures screen angle around the initial center.

Each drag owns one starting transform and freezes camera and script updates. Only the selected override changes during motion. Release commits a single history entry. Escape and Undo during a drag restore its starting value. Windows exposes capture ownership during the frame callback so a missing release cannot leave the preview frozen. The overlay and grid only affect preview figures. The snapshot format, engine and script interfaces remain unchanged.

## 3D06 - Native inspector and snapshots

The [inspector](../apps/vetorim-studio/src/preview3d/inspector.rs) handles panel hits before picking. A source layer owns X, Y and Z offsets, width, height, depth and yaw. Overrides are applied after the VM supplies the current rectangle center. Resizing keeps the horizontal center and base elevation fixed. Selection, motion and edited meshes use the same projected geometry. The editor keeps up to 64 undo states. A successful reload starts a new history.

The optional local snapshot uses a Vetorim3D 1 header and one whitespace-delimited row per layer. Rows contain the case-sensitive ID and seven integers in the order above. Translation limits are -10000 to 10000, dimensions 1 to 10000 and yaw -180 to 180 degrees. Load validates the complete ID set and ranges before replacing overrides. Files are bounded to 8192 bytes. Save uses exclusive creation and consecutive four-digit suffixes from 0001 to 9999. There is no automatic write, load or fallback to a different snapshot. This Studio-only format leaves the scene, bytecode, VM and 2D exports unchanged. See [preview controls](README.md#preview-a-scripted-3d-scene).

## 3D06 - Preview picking and adjustable depth

Scene3D retains instance indices through clipping, culling and stable sorting. Picking walks the same projected contours in reverse paint order, including edges. This follows the displayed approximation even when triangle intersections would give a different geometric ray hit. The two control strips ignore clicks.

Engine.indexed_frame preserves source indices through visibility filtering. The preview maps visible instances back to those indices and keeps one depth per layer. Each adjustment changes the Z scale around the existing center. The gold highlight is local to the projected mesh. A successful reload clears selection and overrides. A rejected reload preserves them. There are no new serialized fields, script events or export changes.

## 3D05 - Reusable projection and Studio preview

[vetorim_render::three_d](../crates/vetorim-render/src/three_d.rs) projects onto the existing 900 by 540 vector stage. Positive X points right, Y up and Z forward. Transform3D applies scale, then rotations in radians around X, Y and Z, then translation. Camera3D applies the inverse pose without scale. Focal length is in pixels. Clip convex faces at the positive near distance before division and round to stage coordinates. Ember Run shares the camera, clipper and path conversion while retaining its terrain strip order.

Scene3D instances share indexed Mesh3D data. Custom triangles are two-sided. The cube constructor culls back faces. Stable sorting by mean camera depth is an approximation. Intersections, large overlapping faces and views inside a cube may need different geometry or a depth buffer. Limit input to 512 triangles per scene and 1536 vertices per mesh. Invalid indices, non-finite values, zero scale and out-of-range camera-space coordinates are rejected. Subpixel or invalid paths and extreme projections beyond one million pixels can be omitted. Reserve stage capacity for any added overlays.

The [Studio preview](../apps/vetorim-studio/src/preview3d.rs) maps rectangle centers to X and Z relative to the stage center. It consumes the existing VM frame without extending the source schema, script types, bytecode or exporter. This lets [Spires](README.md#preview-a-scripted-3d-scene) use standard keyboard events and Sprite.moveBy. Native 3D script types, persistent 3D editing, textures and web projection are outside this increment.

## MAC01-R1 - Separate display and Canvas checks

R1 supersedes the original VS148 restriction on context access after the paused viewport has been captured. Size the WebDriver window using the browser chrome and the exported layout. Require 900 by 540 CSS pixels and sample pixel centers. Compare all six display points to a known sRGB palette passed through the screenshot ICC profile and the same BMP conversion. The display can clip saturated colors. Converting the screenshot back to sRGB alone cannot restore them.

After capture, read the existing default Canvas at the same six coordinates. Require opaque sRGB samples independent of the display profile. Both additional visual checks enforce a maximum error of eight per channel. Neither can substitute for the other or relax the exact VS147 replay checks. The extra Starlock interior reading is diagnostic only. Exported assets remain unchanged.

## MAC01 - Physical Mac validation

The [physical Mac](platforms.md#primary-mac-mini-check) becomes the primary macOS target. Run the same trusted sources directly or over authenticated SSH. The Mac is never a GitHub runner. A public workflow cannot submit code to the local network. VS147 hosted macOS remains an independent, manually dispatched check against Windows reports. This changes scheduling only. All original Safari assertions remain mandatory in both Mac paths.

## 3D04 - Ember Run alpine series

The [Windows game](README.md#try-ember-run) uses the same height function for physics, projection and shadows on each mountain. Separate bend and relief parameters change steering and airborne timing. Even obstacle rows leave a landing corridor. A second Up command while descending arms a short touchdown window. Resolve collisions before awarding a skill bonus. Keep the HUD independent of camera projection and use the outer snow color beyond the last visible strip.

The [art module](../crates/vetorim-render/examples/ember_run/art.rs) owns the palette and instruments. The [sound module](../crates/vetorim-render/examples/ember_run/sound.rs) derives cues from successive simulation snapshots. A 44.1 kHz stereo mixer feeds three 1024-frame Windows buffers. A slow render loop can underrun this queue. Device failure leaves gameplay available in silence. Neither module changes the public runtime, scene format or web exporter. The game is a native Rust example and retains session-only records. See the [release gates](ember-release.md).

## 3D03 - Ember Run time trial

The [native game](README.md#try-ember-run) uses three challenge configurations over one terrain. Each configuration supplies pickup and rock positions to both simulation and rendering. The simulation consumes each gem crossing once by distance. Jump height affects rocks, while gem collection depends on lateral alignment. Increasing difficulty shifts pickup lanes and obstacles, narrows collection zones and changes time, shield and quota limits.

Every 10 ms tick processes motion, pickups, impacts and then the outcome. An exhausted shield takes precedence. A qualifying finish on the deadline wins. A Space input in that same update cannot dismiss the result. Session records live outside individual attempts and reset on process exit. There is no save format change. The 3D02 rendering and platform limitations remain in effect.

## 3D02 - Chase camera and clipping

Ember Run now smooths camera yaw in the 10 ms simulation using steering and a 12-meter look ahead. The camera rotates around the sled. Distant peaks shift with yaw while the panel stays in screen coordinates. Pause freezes the view and reset clears the heading.

This supersedes the 3D01 depth clamp and final sled pass. Clip each world polygon against the plane four meters in front of the camera before dividing by depth. Interpolate crossing edges and merge consecutive corners that round to the same pixel. Draw longitudinal strips from far to near, inserting the sled before the first strip boundary behind it. At equal distance the sled covers the obstacle. Passed obstacles can now appear in front until they leave the view.

This order assumes a forward-facing camera and upright objects at strip boundaries. Intersecting meshes and objects spanning multiple strips can still overlap incorrectly. The experiment uses the existing vector stage without a general depth buffer. No change to V01 through V07 or to project files, scripting and web playback.

## 3D01 - Ember Run

The [native example](../crates/vetorim-render/examples/ember_run.rs) explores a three-dimensional course with a two-dimensional vector overlay. Its chase camera transforms world coordinates into camera space and divides by forward depth. The example projects the sampled height field, faceted sled and roadside geometry into existing Vetorim figures. It draws distant strips first, then the sled and panel. This keeps the current renderer and its 512-figure budget. Approximate ordering and a near-depth clamp can cause overlap or clipping artifacts. There is no depth buffer or general mesh importer.

A fixed 10 ms simulation samples the slope for acceleration, measures jump clearance relative to the surface and slows the sled after impacts. At most 250 ms are simulated per update. This arcade model favors repeatable control tests over rigid-body simulation. Run `cargo test --locked -p vetorim-render --example ember_run` to check camera perspective, mesh assembly, controls and finish timing. Pass a fresh BMP path to the example executable for a GPU capture of the starting view.

This experiment adds no script types, scene fields, Studio tools or web playback changes. The existing 2D product and V01 through V07 remain intact. A future reusable 3D scene interface will need separate native and browser evidence.

## AI02 - Receiver and missing-feature checks

The [search tool](assistant.md#ambiguous-or-missing-apis) resolves explicit code references in questions locally before model selection. It preserves all matching receivers when a member is ambiguous. Unknown qualified names and multiple distinct references yield no candidates. This conservative rule avoids substituting a plausible API for an unknown one but can miss a valid request. Keep the list interface and AI01 service boundary. Measure free-form relevance separately from deterministic checks. V01 through V07 remain unchanged.

## AI01 - Local API retrieval

The optional [command-line search](assistant.md#ask-about-an-api) resolves symbols before consulting a user-selected local model. The service receives a question, public IDs and up to four catalog descriptions after a local metadata check. It selects IDs only. The client rejects malformed selections and resolves evidence from DOC02. This limits invented APIs but cannot guarantee relevance. Test the protocol offline with simulated responses and assess bilingual relevance separately on an installed model. Studio integration, training and source edits are outside this increment. V01 through V07 remain unchanged.

## DOC02 - Vetorim Script API catalog

The [catalog](api-catalog.json) supplies stable lookup IDs for local tools and a [generated reference](script-api.md). The compiler remains authoritative. A curated index can explain source bindings without exposing internal compiler tables, at the cost of reviewing signature changes and adding coverage explicitly. Check the evidence with the CLI and Player and keep exact symbol lookup separate from ranked workflow retrieval. No runtime dependency, Studio integration, inference service or changes to V01 through V07 are required.

## IDE01 and DOC01 - Studio design and documentation

The [Studio specification](studio-architecture.md) proposes four views of a shared project revision. It preserves V01 through V07, keeping an optional local assistant outside Player and exported games. Implementation, UI toolkit and model integration remain open. The [documentation index](README.md) organizes current instructions by task and separates them from proposed capabilities. Existing references retain their paths. The source kit carries the guides and the documentation checks.

## VS177 - Focus restoration cannot restart a drag

A test-only trace in the Windows procedure records the press, both held moves and both focus notifications in dispatch order. Focus returns before the second move in the same update. Studio and Player must receive only the press at 70 percent and the first move to 85 percent. The second move to 60 percent and the following move to 100 percent must leave capture free and both values unchanged. A new press at 40 percent allows movement to 60 percent. Node checks the same sequence synchronously with simulated capture. No runtime or format changes.

## VS176 - Preserve movement before focus loss

The Windows test queues a press at 70 percent, a held move to 85 percent, WM_KILLFOCUS and a second held move to 60 percent in one update. Only the press and first move reach Studio and Player. Capture ends without discarding queued input. Restoring focus and moving to 100 percent leaves the sliders at 50 and 85 percent. A new drag works independently. Node checks the same order synchronously with simulated pointer capture. No runtime or format changes.

## VS175 - Focus loss during slider recovery

The Windows procedure releases capture on WM_KILLFOCUS only if its own window holds it. This also handles synchronous notifications between queued messages. Held moves require capture for either button. The initial press remains valid and no button release is synthesized. A new press resets the engine's previous slider selection. Exported canvases clear the active slider drag on window blur and release the pointer if captured. The next press starts independently.

The hidden Windows test queues a press on the second slider, focus loss and a held move over the first track before one update. Only Down reaches the application. Returning focus cannot resume movement. With or without a delayed release, a fresh drag moves the second slider from 40 to 60 percent while the first remains at 50 percent. Node dispatches the equivalent events synchronously. No format changes.

## VS174 - Mouse movement inside the recovery batch

The Windows test inserts a held move over the first track at x = 500. Release, move, press produces only Up and Down because the move has no capture. The second slider starts at 70 percent and reaches 100 percent on the following move. Press, move, release produces Down, Drag and Up in one update. The second slider ends at 60 percent and ignores the following move. The first stays at 50 percent in both orders. Node checks intermediate values synchronously with a reused pointer ID. No runtime or format changes.

## VS173 - Slider recovery within a single input batch

After the peer releases capture, the stage receives the delayed release and the second track press in the same update. Both orders set the second slider to 70 percent. Only a final press leaves capture on the stage and allows the following move to reach 100 percent. A final release leaves it at 70 percent. The first slider stays at 50 percent until explicitly clicked. Node dispatches adjacent events with one pointer ID without yielding. This checks handler order, not browser queue scheduling. No production or format changes.

## VS172 - Release identity during slider recovery

Win32 mouse messages carry no gesture identifier. A delayed button release at the old track coordinates ends the current drag at its last value. The next release is harmless. The web test mirrors that behavior for a reused pointer ID and checks that a different ID keeps control until its own release. Both tests use synthetic events. The Windows test checks real capture between hidden windows on one thread. No changes to production input or formats.

## VS171 - A second capture transfer during slider recovery

The Windows test pairs each input batch with an explicit capture ownership check. The hidden stage transfers capture to the same peer twice, first at 50 percent on one slider, then at 100 percent on the other while the recovery drag is active. Stale moves and optional late releases must leave both sliders unchanged. Another drag crosses the second track and moves only the first slider to 60 percent. Independent clicks then set the second to 20 percent and the first to zero. Both directions run with all four combinations of missing and delayed releases. Node simulates two capture losses using the same pointer ID. No runtime or format changes.

## VS170 - Switching sliders after capture transfer

The Windows test helper can start the recovery drag on a different track. Both Mixer directions run with a missing or delayed release before the next press. The first slider stays at 50 percent while the second starts at 70 percent and reaches 100 percent as the pointer crosses the original track. A final click returns the first slider to zero without moving the second. Player checks both thumb positions. Studio and the Node export also check the pace and glow counters. Windows uses two hidden windows on one thread. Node simulates capture loss and reuses the pointer ID. No runtime or format changes.

## VS169 - Windows slider capture transfer

The Windows thread queue can contain mouse messages for several windows. The stage now dispatches another window's mouse messages directly to that window. It forwards a held left-button move as a drag only while it owns capture. A late button-up can end the local gesture but must never release the new owner's capture. This preserves existing input and scene formats. A fresh press initializes the next slider interaction even when no release arrives.

The Windows test transfers capture from the hidden stage to a second hidden window on the same thread. It sends mouse input to both windows and tests a missing or delayed release. The old slider must stay at 50 percent, then accept a new drag to 100 percent and a click back to zero. This does not cover cross-process transfers.

## VS168 - Capture loss without button release

The Windows test loop checks that its hidden window owns mouse capture after pressing Peak 1 at 5999 ms. It calls ReleaseCapture without posting WM_LBUTTONUP, verifies capture is gone and checks that the application receives no input in that frame. A complete click on Peak 3 then wins immediately or times out one millisecond later. The exported canvas scores only on click, so the abandoned press scores nothing. Node also exercises the Mixer's lostpointercapture handler with unrelated and matching pointer IDs, a stale move and a new slider click. These checks distinguish capture loss from focus loss. Browser events are synthetic and do not establish physical pointer capture.

## VS167 - Focus loss during a mouse gesture

The hidden Windows test window receives separate button messages with focus loss between them. Studio and Player collect Peak 1 on button down at 5999 ms. Releasing before or after focus returns neither reverses nor repeats the hit. A completed win stays frozen. Otherwise the last millisecond can expire while away. The exported canvas collects on click. In Node, down and up alone never score. A separately delivered click scores only before expiry. Consequently the same physical gesture can have different outcomes across hosts. These tests preserve that distinction without choosing a new input policy. Synthetic notifications cannot establish whether a real browser generates click after a focus change.

## VS166 - Mouse collection after focus returns and playback resumes

The Windows test helper posts a left-button press and release at (290, 350) to the hidden window. Studio and Player verify the translated input pair before applying it to Peak 1. Node dispatches a canvas click at the same coordinates. With zero or one point before pause, a click after focus returns must be ignored until playback resumes. A fresh click scores at 5999 ms and fails at 6000 ms. The keyboard and mouse cases share the same clock and target checks. These synthetic events do not measure physical focus switching or mouse latency.

## VS165 - Collection after focus returns and playback resumes

The hidden Windows focus test now supports both restart and resume. Studio and Player pause at 5999 ms with zero or one point, receive focus loss and return, and ignore Left while paused. A separate resume frame must preserve the last millisecond without replaying Left. A new Left at 5999 ms scores and can win. At 6000 ms timeout takes precedence. A further key and click cannot change the terminal score. Node uses equivalent synthetic window events and a controlled clock. These tests do not measure physical foreground switching or native focus handling outside Windows.

## VS164 - Focus notifications during a final-millisecond pause

The Windows menu-test feature drives a hidden window through the existing message loop. It sends WM_KILLFOCUS and WM_SETFOCUS synchronously on separate frames and checks delivery in the window procedure. Synthetic keys reach Studio and Player through the regular key mapping. Test deltas replace wall time. Node dispatches blur and focus on the exported player's simulated window. Both paths check that focus changes preserve pause, a suppressed Left does not score, and restart clears the old round. These checks do not switch foreground applications or establish native focus behavior on other platforms. No release input or replay interface changes.

## VS163 - Restart while paused with one millisecond left

Pause at 5999 ms with zero or one target collected. Send Left or a click during the pause and repeat it immediately before R. Studio and Player process the repeated command, restart and an optional fresh hit in one update. Node dispatches equivalent DOM events at the same simulated time. The paused command must never score, including on the first idle tick after restart. A fresh hit targets the other collectible so it cannot mask a delayed hit. Retrying the suppressed command explicitly must work. This tests observable behavior without assuming an internal input queue.

## VS162 - Restart between two collection inputs

Studio and Player receive Left, R and a click (or click, R and Left) in a single timed update. A separate first-input control observes the round that restart erases. In Node, the exported player receives the three DOM events at the same simulated timestamp, with checks between events. At 5999 ms the first hit counts in the old round. At 6000 ms it is too late. In both cases the second hit belongs to a fresh 6000 ms round. A duplicate one millisecond later cannot score. Collecting the other target wins at the new 5999 ms mark and fails at 6000 ms. No runtime or format changes.

## VS161 - Pause between two collection inputs

Studio and Player process Left, pause and a complete click in one update, then test the reverse order. The exported player receives equivalent DOM events at one simulated timestamp in Node. At 5999 ms only the first target disappears. Repeating the second input during the pause and resuming alone must preserve that target identity and the last millisecond. Retrying immediately wins only for distinct targets. Waiting one live millisecond expires the partial score. Starting the batch at 6000 ms blocks both inputs and pause. These tests cover logical ordering without changing the runtime or replay format.

## VS160 - Paused collection with one millisecond left

Timed playback advances to 5999 ms before processing the pause control. Studio (F) and Player (Space) ignore Left and a click after that control and throughout a paused update. Resuming alone must not release queued input. A resume followed by both inputs in the same update uses the unspent millisecond. The exported JavaScript receives DOM events at identical simulated times in Node. Studio and Node use the Daybreak variant with cue counters. Player uses a minimal two-target scene to exercise its window input handler. No replay syntax or runtime behavior changes.

## VS159 - Keyboard and pointer collection at expiry

A temporary two-target variant binds Left to Peak 1. A click can select Peak 1 or Peak 3. Separate controls prove each input reaches Peak 1 alone. Studio delivers both orders in one update. Player and Node use consecutive commands at one simulated timestamp. After 5999 ms, distinct targets win and a shared target scores once. After 6000 ms, expiry blocks both orders. An additional millisecond and both inputs cannot complete a partial score at expiry or change a finished game. This covers logical input order, without measuring hardware simultaneity.

## VS158 - Collection on the last playable millisecond

Studio delivers a long interval and a click on Peak 1 together. With a 6000 ms deadline, the click at 5999 ms wins before the paired cues. With a 6001 ms deadline, the same click at 6000 ms wins after both cues. At either deadline or beyond, timeout blocks collection. A second click after another second must leave both outcomes frozen. Native Player and Node use separate advance and click replay commands. This tests observable outcomes without changing input scheduling or the single-instruction collection handler.

## VS157 - Deadlines beyond the periodic limit

A timed Daybreak variant moves Dip to 5800 ms and schedules Rise and Record at 6000 ms in reverse registration order. After the first 250 boundaries a single update still visits eligible one-shot cues. Expiry takes precedence at equality. Only a 6001 ms deadline permits both callbacks, with Record observing the second change. A split at 5000 ms also permits the sixth timer tick in that case. Studio uses an in-memory preview. Player and Node replay temporary CLI builds and web exports. These checks leave the runtime and file format unchanged.

## VS156 - Long updates at the periodic event limit

The 250-boundary limit applies independently to each advance, including one starting partway through a 20 ms frame. SunClock checks the last included boundary, skipped periodic callbacks, retained timer phase and the effect of splitting an interval in Studio, Player and the exported web host. A separate Windows test rejects a controller reload after a long advance. Daybreak still runs the 6000 and 6200 ms cues even though the periodic callback due at 6000 ms is skipped. A control engine advances in short steps and must reach the same visible state with a higher timer count. No scheduling policy or file format changed.

## VS155 - Timed preview reload

For playing timed scenes, Studio advances the accepted engine before processing F5 or its Playback menu equivalent. A rejected reload preserves that advanced state. A paused preview consumes no time, and a leading restart discards the interval. A valid replacement begins at zero. The Windows regression checks Daybreak frame cues and periodic listeners against an independent engine, then switches to SunClock. A separate in-memory test supplies a collectible through a controller and checks that the deadline takes precedence over callbacks at the same instant. This fixture does not establish editor support for opening a visual source that requires a controller to validate. No changes to timing, VM or serialization.

## VS154 - Controller reload during active preview

The Windows regression for VS5 uses a private temporary script and an untimed Flight scene. Keyboard F5 and the Playback menu exercise rejection while playing and paused. Earlier pause changes take effect. Failed reload leaves the accepted program, script field, elapsed time, frame and editor history intact. Both failure and success discard later restart and exit commands in the batch. The test calls the old handler while the file is invalid, then loads a different valid program and checks its behavior. Timed scenes that advance before input are outside this test. No production or format change.

## VS153 - Scripted preview startup failures

A failed start with an attached controller ends processing of the current input batch. Earlier edits remain committed. Subsequent commands in that batch cannot change the scene, history, selection or failure message. A new batch may repair the binding and start playback. The Windows regression renames the animated Flight envelope in memory after attaching its script. It exercises Space, destination inspection and controller reload through both keyboard and Playback menu commands. Recovery uses undo, then verifies the running controller with simulated clicks. No change to production dispatch, compiler, VM or persistence.

## VS152 - Commands at Studio mode boundaries

The Windows harness queues keyboard messages and native Edit and Playback commands before draining the queue once per batch. A test-only FIFO pairs each keydown and repeat with its own modifier state. Each batch reaches Studio in one update. The mode at each command determines whether it can edit the scene, including when entry and exit occur in the same batch. Tests freeze playback time to isolate ordering from parent motion. VS151 separately checks motion with advancing time. This tests queued delivery, not physical simultaneity. Production dispatch and runtime semantics are unchanged.

## VS151 - Alignment during playback and under transforms

The Windows test compares running and paused Studio frames with an independent instance receiving only transport events at the same time steps. Editing under rotation or scale must report a rejection for each command, including when only a grandparent rotates or two horizontal scales cancel. Both paths preserve selection, source and populated history. The test window samples the front rectangle at its transformed center even when preview hides selection. Synthetic modifier state is scoped to decoding each queued test key on the window thread. Production input mapping and scene semantics are unchanged.

## VS150 - Windows Studio alignment verification

The Windows-only menu-test feature drives a visible, non-activating Studio workspace with an in-memory nested rectangle. The test posts key messages with thread-local modifiers and resolves command IDs from enabled native Edit labels. It checks one event and one Studio update per step, the selected rectangle's center in the GDI back buffer and successful stage transfer. This covers the message pump and editor without global input injection. Physical keyboard delivery, popup hit testing, desktop composition and GPU presentation are outside this check. The Windows Actions job explicitly runs the ignored test and requires its named pass before browser verification.

## VS149 - Stage edge alignment

Studio maps Ctrl+Shift+arrow, Windows Edit commands and recipe alignment to the same placement operation. Use the selected layer's declared box at rest in stage coordinates. Right and bottom subtract the layer size from 900 and 540, so oversized layers can extend past the opposite edge. A group uses its stored box. Descendants move with their parent and do not expand that box. Reject rotation or scaling on the layer and each ancestor, including transforms that cancel in world space. The existing placement path converts back to parent coordinates and checks the local range before changing history. No change to scene serialization, playback or browser exports.

[Overview](../vetorim.md) · [Developer instructions](../AGENTS.md) · [Development log](development.md) · [Scene reference](rag/guide.md)

## VS33 integer field operands

An assignment between int fields uses a single instruction such as `{"copyfield":1}`, `{"addfield":0}` or `{"subfield":2}`. The destination stays named. The source is a zero-based slot in the containing program's counter list. The compiler emits counters in name order and computes slots from that same map. Readers must preserve the serialized order. Reordering declarations in bytecode requires remapping slots. This keeps instructions copyable and the operand bounded. Both branches validate each source index and named destination before execution. Each host reads the current source before writing, including when both refer to one field. Integer updates wrap at 32 bits. Old literal encodings are unchanged. Older Players reject the new operations.

## VS31 Windows controller editing

The renderer hosts a modal UTF-16 multiline control. Studio supplies the accepted source and listener line, retains rejected edits for correction and validates each save through the F7 project writer. Only a successful write of both files switches the script path and accepted snapshot. Visual undo and save state remain independent. The editor normalizes line endings to LF. A clipped paste blocks saving for that dialog.

## VS30 click inspection

The compiler can return listener locations alongside bindings, keyed by the object that registered the click. The parser captures the one-based source line of the handler name and maps shared registrations to it. Locations stay outside the serialized program. In design mode Studio validates the accepted controller snapshot against the current drawing and uses the same Engine click-owner lookup as pointer dispatch. F3 starts from the selected index, so no hit test, action execution or file reload occurs. A binding error takes precedence over a stale location.

## VS29 live integer comparisons

The compiler emits eqfield and gefield predicate terms for comparisons between declared int fields. Each term stores two field names. Reversing operands and applying logical negation cover all eight operators without subtraction or overflow. Both names must appear in the program counter table. The VM and JavaScript read the current values only on active branches. The older eq and ge literal representations remain unchanged. Earlier Players cannot read the new terms.

## VS28 early returns

Under V05, leading return guards become a single negated disjunction of their predicates. The VM and JavaScript already evaluate those terms from left to right and skip inactive reads. The handler executes its action list only when every guard is false. The generated terms share the existing condition budget. No jump opcode or runtime stack is introduced.

## W5 report validation

The local --report command checks a W4 document against the current ordered test inventory, rejects repeated keys and unexpected fields, and independently derives passed counts from exact per-case verdict strings. It never promotes a file to trusted browser evidence. Reports carry no proof of execution or build identity. Failed project counts include timeouts. The validator reads at most 256 KiB plus one byte and escapes diagnostics before printing.

## W4 offline web verification

The test index loads one fixed-size diagnostic frame at a time. It accepts messages from the current frame only and requires the expected case name and exact assertion count. Offline file origins may be opaque. The generated test page sends its public case name and verdict to its parent only when the frame name matches. Production exports contain no reporting code. A timeout counts as a failed case. Once all cases finish, the index offers a JSON download in the browser. Node tests simulate the queue and message handling separately from browser execution.

## VS27 Studio timeline controls

F9 uses the multi-layer generator with the drawing's animated IDs in display order. Studio validates the controller before creating the numbered project and attaches it only after both files are written. The same input path as F8 blocks conflicting edits and discards later queued commands while allowing a gesture to finish. Windows maps the File menu and unmodified F9 to the same command. The experimental X11 host maps the corresponding keysym.

## VS26 multi-layer starter

Under V02, Studio generates a controller from explicitly named scene layers with `--starter-group`. MovieClips share a currentTarget method and Sprites share a count-only method. A public counter covers both groups. The generator avoids member collisions and omits unused handlers. It reuses linking and exclusive project creation with the single-layer starter. No new runtime or project representation is required.

## VS25 shared event dispatch

Under V04 and V05 the compiler specializes each click handler against the object registering it. The parameter's currentTarget resolves to that field before program construction. Each binding is checked against its own declared type and retains source positions for errors. This repeats bounded handler parsing for shared methods and keeps the same native and web instruction formats. A nested click selects the nearest listener in the parent chain. An arrow selects the bound object directly. Neither path exposes the original hit object or pointer coordinates.

## VS24 playback status

A public int opts into the status line. V05 carries this as a Boolean public field on the counter declaration, omitted for private fields. Scene validation checks agreement across handlers. The engine and web player deduplicate and sort these ASCII names, read current values after dispatch and retain any collection status and deadline. This is a presentation option. The program can still update the fields, and tools can inspect private values. Older Players cannot read public counter metadata. Short labels suit the single native line.

## VS23 signed counter writes

V05 keeps arithmetic in the VM. Assignment to zero retains the zero opcode. Other literal assignments use a single-key object such as `{"setint":3}`. Both compound updates use `{"addint":25}` with a signed i32 operand. The compiler uses wrapping negation for subtraction so subtracting the minimum integer is defined. Each update consumes one instruction. The VM wraps on addition and JavaScript converts each sum to a signed 32-bit result. VS23 operands were limited to literals. VS33 adds field operands. The decoder rejects mixed instruction keys and validates the target as a declared counter in either branch. Older Players require a rebuild to read the new instructions.

## VS22 controller references

Under V05 the compiler resolves an optional `this.` on each reference to a declared controller member. Explicit and implicit references share the same binding, type checks and bytecode. There is no new runtime object or JavaScript receiver, and existing Player bundles need no interpreter change.

## Local retrieval interface

The search CLI offers text and JSON query output from the same ranking function. The JSON array carries the full source records and uses the existing three-result bound. JSONL remains the complete corpus export. Redirected search and status output uses UTF-8 independently of the Windows ANSI code page.

## Project language

On 2026-12-25 the maintainer established English as the language of the project. Use English for documentation, code comments, identifiers, examples, user-facing strings, diagnostics, records, review findings and version control metadata. Only direct interactive conversations with the maintainer in chat, a terminal or a CLI may use Portuguese. Keep user data, external names and existing history intact. See the [standing instructions](../AGENTS.md).

## Implementation status

The Rust 2024 workspace has twelve libraries in `crates/` and three applications in `apps/`. Each package has a `src/` directory. The repository also contains `examples/`, `docs/` and `tests/`.

- The Windows x64 preview has a fixed 900 × 540 stage. Stage resolves nested translations for rectangles, ellipses, triangles, diamonds and stars. A sprite with motion acts as a basic MovieClip with its own clock and up to 16 destinations with adjustable leg durations followed by a return to rest. Picking proceeds from front to back. Absolute keyframe times, rotation, scale and masks are pending.
- Studio can traverse every layer in either direction independently of hit testing. Cycling selects a source index and reports its rest position in stage space. Recipes can resolve the same selection by exact ID. Selection alone leaves the document and edit history unchanged. Repositioning computes a stage displacement from the current rest position and applies it to the local translation. The candidate must pass validation before it becomes an undoable edit. This preserves child offsets and motion paths. Studio supplies menu labels and input mappings to the Windows host. Native menu commands and keyboard shortcuts use the same edit handlers. The Player requests no menu. Studio supports selection, dragging, duplication, layer order, trajectory editing, click action assignment, bounded undo and redo, a close prompt, recovery after interruption, preview, source saves and export.
- The compiler emits a bounded program of up to 16 typed instructions per click. The VM calls the host for play, pause, toggle, reset, reverse and collect. The engine tracks score, time and victory separately from source data. The player reads JSON containing compiled instructions. [Vetorim Script VS1](vetorim-script.md) adds external, statically linked scene controllers. The language is currently limited to click handlers and the existing instruction set.
- Windows prefers wgpu 27 for the Studio and Player stage, using lyon 1 meshes. GDI draws the editor overlays, presents the completed frame and supplies a fallback. WebAssembly and non-Windows playback are unverified.

## Confirmed decisions

| ID | Decision | Rationale and consequences |
| --- | --- | --- |
| V01 | Use Rust, one Cargo workspace and the `vetorim-` package prefix. | Packages can evolve together with explicit responsibilities. |
| V02 | Separate Studio, Player and runtime. | Player runs content without loading the authoring environment. The applications reuse runtime libraries. |
| V03 | Use lyon for geometry and tessellation and wgpu for GPU drawing. | Geometry preparation and device submission are separate. The final mesh representation is open. |
| V04 | Use a display list with Stage, Sprite, MovieClip, timelines and events. | Interactive scenes require visual hierarchy and changes over time. Nested update order remains open. |
| V05 | Keep compiler, bytecode and VM independent. | Bytecode defines the contract between production and execution. The VM must run precompiled programs without the compiler. |
| V06 | Target desktop and web. W1 exports JavaScript and Canvas 2D. WebAssembly remains a future option. | Keep platform-specific storage, input and presentation at the host boundary. |
| V07 | Adopt P01 with 15 packages and 28 direct internal dependencies, approved 2026-12-25. | Reuse the engine without requiring the renderer or compiler. Keep the CLI independent of the engine. |

## P01 — Internal dependency graph

Approved under V07 on 2026-12-25. The table is the complete reference for regular direct internal dependencies. Each row names the consumer and the APIs it uses. Exclude third-party libraries, build tools and test-only dependencies.

| Package | Direct internal dependencies | Responsibility and reason |
| --- | --- | --- |
| `vetorim-core` | — | Shared identifiers, time and mathematical types independent of higher-level systems. |
| `vetorim-bytecode` | — | Instructions and programs independent of platform and scene types. |
| `vetorim-compiler` | `vetorim-bytecode` | Compile scripts to the instruction contract and report diagnostics. |
| `vetorim-vm` | `vetorim-bytecode` | Execute instructions and define the host interface. |
| `vetorim-assets` | `vetorim-core` | Associate resource IDs with host data. The preview stores a color palette. |
| `vetorim-display` | `vetorim-core` | Manage visual order, spatial bounds, picking and eventually hierarchical transformations. |
| `vetorim-timeline` | `vetorim-core` | Compute changes over time for the engine to apply. |
| `vetorim-events` | `vetorim-core` | Represent and route input using common coordinates and identities. |
| `vetorim-vector` | `vetorim-core` | Use shared geometry to prepare vector shapes and indexed lyon meshes. |
| `vetorim-format` | `vetorim-core`, `vetorim-bytecode` | Read, validate and write scene data including compiled instructions. |
| `vetorim-render` | `vetorim-core`, `vetorim-vector` | Draw ordered primitives using shared geometry. Own the graphics backend. |
| `vetorim-engine` | `vetorim-core`, `vetorim-format`, `vetorim-assets`, `vetorim-display`, `vetorim-timeline`, `vetorim-events`, `vetorim-vm`, `vetorim-vector` | Import documents, resolve resources, coordinate time, events and scripts, and prepare visible geometry. |
| `vetorim-studio` | `vetorim-format`, `vetorim-compiler`, `vetorim-engine`, `vetorim-render` | Edit, save and compile projects, then preview them with the same engine as Player. |
| `vetorim-player` | `vetorim-format`, `vetorim-engine`, `vetorim-render` | Decode exported content and present the running scene. |
| `vetorim-cli` | `vetorim-format`, `vetorim-compiler` | Check, inspect and compile documents without a window or running engine. |

### Reading the graph

Arrows in these partial views mean “depends directly on”. Package prefixes are omitted.

```mermaid
flowchart TD
    studio --> engine
    player --> engine
    studio --> render
    player --> render
    engine --> vector
    render --> vector
    render --> core
    engine --> core
    vector --> core
```

```mermaid
flowchart TD
    cli --> compiler
    cli --> format
    studio --> compiler
    studio --> format
    player --> format
    engine --> format
    engine --> vm
    compiler --> bytecode
    format --> bytecode
    vm --> bytecode
```

### Runtime contracts

1. Studio attaches an action to an object. The compiler translates it to bytecode. Studio and Player decode documents with the format library, while the engine owns the shared scene importer. Revisit this coupling if storage changes frequently.
2. The host provides input. The engine asks the display list which object is under the pointer and routes the event. The VM invokes the host interface. For example, a click on Lake’s sail toggles the sun’s motion. An object without a handler passes the click to the nearest ancestor with an action. Parent-first translation uses a separate evaluation order so array order remains the paint order. Cycles and collectible parents are invalid.
3. The engine processes queued input before advancing time, applies timeline changes and prepares geometry in draw order. Collected targets disappear from rendering and picking. A completed round freezes its timer until restart. The editable source remains unchanged.
4. The application passes the frame to the renderer. GPU types belong on the graphics side. The engine can run without a GPU but still depends on the vector library. Keep specialized instructions, meshes and playback rules outside core.

Preview and Player should show identical object states for the same initial content, input and time steps. The game regression tests cover both an embedded export and a freshly saved and recompiled scene.

### Build order and verification

1. `core`, `bytecode`
2. `assets`, `display`, `timeline`, `events`, `vector`, `compiler`, `vm`, `format`
3. `engine`, `render`, `cli`
4. `studio`, `player`

Run `python -B tests/verify.py` to compare package metadata against the table. Also check transitive dependencies. No library may depend on an application. Player must exclude Studio and compiler. CLI must exclude engine, VM and renderer. Engine must exclude renderer. Compiler and VM must remain independent of one another. Inspect third-party dependencies separately for each platform.

## Vector geometry and offscreen rendering

Picking treats both sides and the base of a triangle as closed. The apex uses integer half width, rounded down, as in lyon, GDI and SVG. The hit test compares integer products after checking local bounds, avoiding floating-point error on edges. Pixel coverage and geometric point containment can still differ at borders.

Diamond and star use a single normalized contour in core. Display tests edges and ray crossings in local space so a star notch exposes the layer behind it. Vector scales the same points for lyon. GDI rounds each vertex to a whole pixel. Tiny shapes may collapse in GDI and border coverage may differ on GPU. Use interior samples for replay. The new lowercase shape values extend v1. Existing scenes keep their original geometry and older readers reject scenes containing these new values.

The vector package tessellates fills in local coordinates, translates vertices to stage coordinates and retains paint order. Each visible slot holds at most one local mesh keyed by shape and dimensions. Movement and color changes reuse it. Removed slots are discarded and the cache is bounded by the 512-object scene limit. The desktop window retains only the last successful stage image. An identical background and ordered figure list reuse those pixels. Selection, path guides and status text are painted anew on every presentation. The shared Windows and Linux offscreen renderer packs position and opaque color attributes, submits one indexed draw to a BGRA8 texture and copies aligned rows into a top-down pixel buffer. Empty frames clear the entire attachment. The current path uses single sampling. The Windows host copies these pixels to the back buffer before drawing guides, selection and the status bar. Readback incurs synchronization and transfer costs. A direct surface is a future optimization. The host uses GDI for a CPU adapter or failed initialization. A failed render or stage transfer switches to GDI and redraws the same frame. The editor and runtime remain independent of that switch. No device type enters the runtime or scene format.

## Timed rounds

An optional scene time_limit_ms from 100 through 3600000 requires a collection target. Untimed scenes omit this field. Older readers reject the new field. For a running timed round the host advances the engine before dispatching new gameplay inputs. The host samples time once per update. The engine caps advancement at the remaining interval, including every track. At zero, timeout takes precedence over input. An earlier victory preserves remaining time. Both outcomes freeze input and motion until restart. Paused intervals do not count. A Studio step advances at most 100 ms, stopping at the deadline. Removing the last target requires disabling the limit first.

### G4 — Optional collection goal

A fixed collection_goal in a preview v1 scene lets a designer offer more choices than the number of targets required to win. Omission keeps the original dynamic all-target rule. An explicit null is invalid. The compiled scene must contain at least as many distinct collectibles as the fixed positive goal. The runtime tracks the available count separately from the required score. Replay score uses the required denominator. CLI inspection retains the available count and exposes the fixed goal only when present. Victory leaves uncollected objects visible and freezes gameplay. No new opcode or dependency is required. Older strict readers reject the optional field. Use matching Studio, CLI and Player versions for fixed-goal games.

## Keyboard activation

The optional key field on a scene object binds a single arrow to its own click program. The compiler carries the binding into the export. Validation requires a program and at most one owner per direction. Old sources omit the field. Older strict readers reject exports containing it. The hosts translate physical presses to typed arrows and suppress repeats. Studio retains period controls in edit mode. Preview and Player pass arrows to the same engine method while running. Keyboard activation does not hit-test or bubble. It skips collected owners and stops after victory. Duplication leaves the original binding intact and clears the copy. No new opcodes or internal dependencies are required.

### G5 — Collection controls

Windows filters Alt, AltGr and both Windows keys before translating key-down events so system shortcuts cannot reset a goal. Studio and CLI inspect the validated compiled scene for arrow bindings attached directly to collectibles. Each such key can collect exactly one distinct target. The minimum number of pointer collections is the required count minus the number of bound collectibles, floored at zero. This lower bound does not establish that the remaining targets can be reached before the deadline. Inspection reports for games add collection_controls with required, arrows in layer order and minimum_pointer_collections. Other reports and scene data stay unchanged.

### G6 — Assign free arrows

This authoring command considers each unbound collectible once in paint order. It keeps the lowest total squared distance for each subset of the four arrows. Each step extends only assignments from earlier layers. Prefer more assignments, then lower cost, keeping the first candidate on ties. The stage anchors are the midpoints of the left, top, right and bottom edges. Use doubled coordinates and 64-bit arithmetic for odd sizes and nested offstage positions. Existing keys are reserved even on non-collection actions. Studio writes ordinary key fields in one validated edit. Runtime, export format and replay commands are unchanged.

## Ordered click programs

T8 adds the reverse opcode. The compiler and VM use the existing action and target encoding. Only animated targets are valid. The VM flips the runtime track direction without changing elapsed phase or playback state. Each tick advances or subtracts milliseconds modulo the full period before weighted interpolation. Child translations compose as usual. Game time is independent of direction. Reset clears direction and pauses at zero. Restart restores forward playback and original autoplay. Existing files keep their meaning. Older Players cannot read programs containing reverse.

A v1 program retains the original op and target fields for the first command. An optional flat then array stores up to 15 more instructions. Single commands omit the array. The bytecode package enforces the same count and standalone collection rules during construction and deserialization. The format package resolves all motion references before playback. The VM evaluates the list in order on one host before time advances. Each instruction sees the effects of earlier instructions. Loops, recursion and external calls are unavailable. Older Players reject the then field. Use a matching Player for multi-action exports. Studio distinguishes assignment from explicit append. It compiles and validates the candidate scene before replacing the old one. Each successful append adds one undo step. The recipe equivalent is then followed by an action and target coordinates.

## Local desktop bundles

The optional authoring kit for Windows x64 MSVC, experimental GNU/Linux x86-64 and experimental command-line macOS checks the compiler host against the running platform. It builds explicitly for that host and reads binaries only from its target-specific debug directory. It selects the matching startup guide and native launcher filename. It assembles all three debug executables, editable examples and local retrieval material using an explicit inventory. Its twenty launchers remain independent Player bundles. Thirteen include editable controller projects and offline web exports. On macOS the Python process architecture must match the Rust host. Apple Silicon and Intel use separate native builds. Replay, recipes and static gallery export are available for testing without Metal. VS133 adds source-level Metal pixel checks. VS134 adds a main-thread AppKit host through objc2. It copies top-down BGRA stage readback to an AppKit-owned RGBA bitmap, composing editor guides separately. This keeps captures independent of UI drawing and incurs a CPU copy for changed frames. Presentation does not use a Metal swap chain. VS135 checks hidden windows in separate main-thread processes. Both hidden checks and Metal pixels passed on Apple Silicon. The maintainer subsequently confirmed the visible Controls Player sequence requested in chat on Apple M1 with VS138. This manual result is separate from automated reports and does not cover visible Studio interaction. VS136 tests a disposable copy of the kit with the same native host and a hardware Metal diagnostic per launcher and capture. The metal_kit report field lists verified launcher and capture names. The separate graphics field records device and backend types for the source checks. The authoring kit is a local verification artifact. Distribution and release packaging remain separate decisions.

The Player accepts a compiled .vplay and a new destination directory. It validates and serializes the scene before exclusive directory creation, then writes project.vplay and copies its own executable as Play.exe on Windows or Play on Linux and macOS. Both Unix hosts create the new binary with mode 0755 filtered by umask and checks the owner execute bit. The host filesystem must allow execution. Existing permissions remain unchanged. Only that executable name selects a neighboring project by default. Explicit scene arguments take precedence. Both interactive and single-argument replay modes use the same neighboring project lookup. The Player does not compile source scripts. Distribution does not add a workspace dependency. The folder is local, unsigned and specific to its host build.

## Opening a project

Studio embeds the empty scene for --new and Ctrl+N. Windows also offers New project in the File menu. New and Open share the same clean-document check and input batch boundary. Bare N remains preview stepping. All blank sessions use a separate studio:blank recovery key with independent session directories. The --recover --new command selects the latest valid interrupted blank session under the launch directory. Saving a copy preserves the session key until the author explicitly opens a project. Default launch still opens Lake.

On Windows, File → Open source and Ctrl+O send a distinct Open event. The host requests an existing JSON path and checks the working directory after success, cancellation or failure. It restores and verifies the original directory if Windows changes it. Studio anchors numbered outputs and recovery storage to absolute launch paths. Studio ignores Open in preview and requires a clean document. It constructs and validates the replacement engine before retiring the previous clean recovery session. A successful switch uses the same absolute path key as CLI startup, clears selection and history, and discards the remaining input batch to protect the new scene. Canceled and invalid choices preserve the current document. Experimental Linux offers a keyboard chooser for regular JSON files directly under the launch directory. It sorts escaped UTF-8 names and omits hidden names and labels longer than 72 ASCII bytes to prevent ambiguous truncation in the X11 status strip. Studio keeps its working directory fixed. The browser enumerates and opens relative to that directory and rejects a changed launch path before listing, on confirmation and after reading. Confirmation checks file type again. Linux uses the existing libc package for O_NOFOLLOW, O_NOCTTY and O_NONBLOCK on the final component and verifies the opened handle is a regular file. Scene::read_from enforces the same 2 MB limit. A selection identifies a path, so a regular file replaced at that path is read in its current state. The chooser consumes the remaining event batch after confirmation or cancellation. Explicit command-line paths remain available.

## Named outputs

Windows provides a Unicode path through the common save dialog. The host disables test file creation and requests no directory change. Studio handles extensions, compilation and the same exclusive file creation as numbered drafts. Only successful source saves clear the dirty flag. Named output is a copy. The startup document remains the session recovery key until the new source is opened. A failed write may leave a partial new file. Retry with a fresh name.

## Stage colors

Studio applies opaque RGB changes through the same scene validation and history as geometry edits. The stage palette works without a selected object. The Windows host owns the synchronous color dialog and converts COLORREF to and from RGB. Studio supplies the current value and applies only confirmed changes. Dialog time is excluded from the next tick. Custom swatches live for one invocation. The experimental Linux Studio uses an inline RGB field. Only the six valid hexadecimal digits shown in the status strip can be committed. A seventh character blocks confirmation until the entry is cleared. While editing, document switches and unrelated inputs are ignored. Both hosts call the same RGB edit handler. Recipes take six bare hexadecimal digits to preserve the existing # comment syntax. JSON and export formats retain #RRGGBB.

## Scene inspection

CLI inspection compiles a JSON source in memory or validates a compiled .vplay file. It emits a version 1 JSON report only on success. Layer order and IDs are preserved. World positions sum validated parent translations at rest, independent of paint order. Timelines are described with explicit defaults for easing, waypoints and leg weights. Ordered actions come from the compiled program, so whitespace and separators in the source do not affect the report. The CLI uses the existing workspace serde_json version directly. No new internal dependencies or runtime execution are required. The report is for inspection and cannot replace editable source. Shape, direction, easing and opcode values use lowercase strings. Object-shaped enum wrappers accepted accidentally by earlier preview readers are rejected. The compiler and bytecode reader share the same opcode vocabulary.

## Retrieval examples

The version 1 index contains guide passages, small source scenes and explicitly selected workflow records. Each workflow cites a recipe, names its base scene and embeds the recipe and companion replay in separate code blocks. The generator does not scan draft directories. The offline validation pipeline extracts those blocks from JSONL, applies them in a temporary directory and checks exact Player assertion counts. Starlock and Tidepost also embed a separate VTS controller. Starlock uses a setup block for its board before the main recipe because each Studio pass accepts 512 commands. Validation compares reconstructed scenes with the checked-in JSON, exports web files, checks mismatched bindings and replays compiled bytecode. Exact workflow names break score ties with guide entries. Existing topic IDs and the three-result search limit are unchanged.

## Recipe targets

Studio resolves parent-id, bind-id and then-id against the current scene by exact ID. These commands bypass hit testing only during authoring. The selected layer remains the child or action owner. Coordinate commands and ID commands share the parent validation, program limits, compilation and history paths. Runtime clicks retain normal hit testing and ancestor dispatch.

## Object dimensions

Studio uses the local top left as the anchor for size changes. Width and height affect only the selected shape, including picking and tessellation. Children inherit translation alone. Center-based motion guides move with the center while the stored offsets remain unchanged. Keyboard changes stop at the scene bounds for dimensions. Recipe sizes outside those bounds fail before the edit.

## Layer identity edits

Studio validates the proposed ID with the scene format and checks uniqueness before changing a copy. Parent references use exact ID equality. The compiler replaces only matching target tokens, preserving whitespace, command order and unrelated targets. The candidate must compile and load before it replaces the current source in one history entry. External replays and other files are independent.

## Repeatable authoring

Studio accepts a bounded edit recipe as a second input mode. Each command maps to editor input events and uses the regular selection, history and validation logic. Recipe text has no file operations. The host opens the source and recipe and creates one new source file only after all commands succeed and the scene has changed. The CLI still owns standalone compilation. The Player consumes compiled scenes and optional replay assertions. None of the three paths require a window for these operations.

Studio duplicates a subtree as one source edit. It determines membership from parent links and appends copies in the original paint order. The copied root keeps its external parent and uses the single-layer offset rule. Local paths and child offsets are unchanged. The compiler remaps exact target tokens in one pass per script. Only internal target and parent IDs change. Key bindings remain exclusive to the originals. Studio validates the compiled candidate and editable file size before replacing the scene and selecting the new root. This needs no new format, VM instruction or runtime dependency.

The offline Fleet workflow joins the reviewed Skiff and Fleet recipes into one command block with both file names. An agent starts from the empty project. Desktop kits also exercise the two separate edits, reopening the generated Skiff source, to check persistence across sessions.

Studio resolves relative selection against the current parent indices. The frontmost direct child has the highest paint index. Siblings share the same optional parent, including the stage. The next sibling follows Tab order with wraparound and excludes the selected layer. Navigation uses ordinary layer selection and preserves edit history. A missing relative leaves the selection unchanged and stops a recipe before output. The native kit exercises relative selection under an opaque cover and verifies an unobstructed edit against the Fleet SVG with one color substitution.

## Studio preview clock

The desktop frame clock preserves submillisecond remainders during ordinary playback. Windows iconic state and X11 unmap suspend elapsed time. Both boundaries discard their frame interval. A rapid minimize and restore within one input batch also discards that interval. Windows discards time in native menus, dialogs and interactive window moves. Focus loss alone does not suspend animation. Hosts still process queued input and close requests while suspended, skipping idle updates and presentation. Manual pause belongs to each application and survives restoration. Headless replay bypasses the wall clock.

Studio owns the preview pause flag. It suppresses scene clicks and automatic ticks while paused, so individual track states survive inspection. Step advances the same engine clock by 100 ms. Untimed previews discard the current update's wall time on pause, resume, step and restart. A timed preview charges the running interval before pause. Victory or timeout freezes the engine. Inspect from start restarts the engine and holds it at zero so stepping is independent of input latency. The flag never enters source, undo history, exports or Player. Player owns a separate pause flag. It discards the preceding interval on untimed updates containing Space or restart, including multiple transport events in one update. Timed games still check the deadline before processing input. Studio and Player independently run the same Rush and Pace replay scripts in tests. Studio maps the replay space command to F. This checks game state and motion without linking either application to the other.

T9 maps Ctrl+digits to a Studio preview command on Windows and the experimental Linux host. Studio chooses the deadline, selected period or longest period in that order. It restarts the engine and advances once to the chosen tenth, rounded down to milliseconds. This reconstructs the initial autoplay sequence, including parent motion, without storing input history. There is no seek command in Player or in the scene format.

T12 maps Shift+B in edit mode to paused inspection of the selected autoplay destination. Studio divides the cumulative incoming weight times the period by the total including the closing leg. It uses 64-bit integer arithmetic and rounds once to the nearest millisecond with half ties up. Times rounding to zero or a full loop, or reaching the deadline, are rejected before restart. The standard runtime advances the entire scene to the requested sample. It may differ from the exact geometric handle on a fast path or under a moving parent. This command only changes editor transport state.

T13 keeps the inspected index separate from the edit handle. While inspecting, J and L wrap through the track and sample each destination from the initial scene. An unreachable arrival leaves the previous index and preview intact. Space consumes the inspection index and restores the matching editing handle. Stepping, resuming, restarting, seeking by tenths or returning to zero clears the inspection index. Ordinary playback never enables browsing. Recovery warnings retain the stop number and elapsed time alongside the save instruction. No inspection state is stored in history or project data.

Recipe period and autoplay edits change the selected motion through the same validated history path as timing weights. They set absolute values and do not add click handlers. Repeating a value preserves redo history. The file format is unchanged.

## Motion paths

T7 adds optional motion.easing. The timeline computes the current leg from time and weights, then interpolates its endpoints using the selected curve. Linear advances at constant speed within each leg, including the closing leg. Different lengths or weights may produce different speeds. Smooth retains the original full-cycle cosine for simple loops and the per-leg cosine for paths. Serialization omits smooth to keep legacy output compatible. Older readers reject linear tracks. Studio and Player sample the same engine before composing child translations.

T2 extends preview v1 with optional waypoints. By default the timeline samples each leg with cosine easing, using integer division to locate the leg before interpolation. The first destination remains delta. Each subsequent point is another offset from the rest position. A repeated destination holds the pose for one leg. T3 adds optional integer weights for every leg, including return. Validation requires exactly two more weights than waypoints, each from 1 to 100. Absent or uniform weights preserve legacy sampling. For nonuniform timing, multiply elapsed milliseconds by total weight and subtract each leg's weight times the period until the current leg is reached. This avoids accumulating rounding errors. The host samples at integer milliseconds, so very short legs may pass between samples. Appending adds weight 1 before the return. Shift+K arms an insertion at the selected index. The first right press consumes this index and adds one destination with incoming weight 1. Insertion at zero promotes the new offset to delta and shifts the previous delta into waypoints. Further drag events edit the inserted stop and share a single undo snapshot. Equal timing stays implicit. The period is unchanged, so all leg durations are recalculated. Removing a destination removes its incoming weight and selects the following destination, or the previous one at the end. Reordering swaps adjacent offsets and their incoming weights, including the first offset stored as delta. The selected point follows the move. The return weight and period stay fixed. Removing weight redistributes the period proportionally among surviving legs. Selection changes from identical swaps need no history entry. Legacy Players reject the weights field. A parent translation applies after sampling the child. The editor shows a guide in the parent’s initial pose. The active destination is transient editor state. Nudging or centering the selected layer preserves the chosen index. It defaults to the last destination and resets on selection changes, undo, redo or ordinary preview. A right drag edits one offset in the parent’s initial pose. The closing segment is implicit and has no editable destination. The guide represents local motion and does not predict combined trajectories. Empty arrays are omitted to preserve existing files. Earlier builds reject the new field, so pair multi-point exports with an updated Player.

## Experimental Linux desktop host

The Linux host sends the shared wgpu stage to an X11 pixmap using x11rb, then copies the stage and a fixed-font status strip to the window. When a frame contains selection or motion guides, the Linux host paints them on a reusable copy. Dots are clipped along the dominant axis before iteration. The active handle is painted last. Player frames without guides borrow the unmodified stage. The stage is split at row boundaries to respect the server request limit. Only little-endian 32-bit BGRX with a depth of 24 and standard TrueColor masks is accepted. XKB detectable repeat and per-key state prevent repeated toggles. The host resolves the first keysym in the base keyboard group. It releases held state on focus loss. This approach reuses pixel checks and avoids changes to the runtime. The CPU readback and X11 transfer have a cost. An opt-in Linux test exercises the unmapped window and reads the backing pixmap before visible presentation. Studio maps base-group keysyms, modifiers and pointer gestures to shared inputs. Because a base symbol can differ from the character typed in an alternate group, Studio ignores shortcuts with Mod1, Mod3, Mod4 or Mod5. This assumes conventional Num Lock on Mod2. Custom layouts with Scroll Lock on Mod3 may need that lock turned off. Capture retains its stricter pointer-state check. Focus loss ends a drag. A window manager close request first applies queued edits. If the updated frame is dirty, Studio waits for Esc to return or Shift+F12 to discard. Unexpected destruction returns an error to preserve the recovery session. Native Wayland, menus, dialogs and native Linux execution tests remain open.

## Replay frame capture

V9 adds a portable static SVG path. Player runs the same bounded replay and passes the final ordered figures and background to the renderer. The SVG uses stage coordinates, including parent motion and the integer triangle apex. Stars and diamonds use the shared normalized contours. Ellipses remain analytic, so rasterized edges can differ from the GPU mesh. Fixed elements contain only numeric values and colors. No scene text, scripts or external resources are embedded. Exclusive creation protects existing files. A write failure may leave a partial new file. This path does not implement interactive browser playback.

Studio shares the Player SVG writer. Shift+V takes a paused or finished engine frame with resolved positions and visibility. Windows uses the destination dialog and Linux uses independent frame-N.svg numbering. This static export performs no offscreen rendering and contains no editor overlays or scripts.

The Tandem example exercises two independently scripted hierarchies with opposite motion. Studio preview and standalone replay check the same 13 positions, including the effect of clicking coincident panels.

The Windows layer ID dialog supplies a candidate string to Studio. Its UTF-16 read buffer includes a spare unit to detect overlength input. Studio applies the same exact-token rewrite as the rename recipe, validates the compiled scene and checks both source and export sizes before replacing the document. External replays are independent files.

Studio can cycle through hits with Shift+left click. The engine tests resolved sprites at the current pointer position, skipping collected objects. The current selection determines the next hit, so there is no cached hit list to invalidate after editing. Target assignment and playback keep ordinary click behavior.

Studio stacks a subtree by partitioning the global paint list into descendants (including the selection) and other layers. Both sets retain their internal order. A stable ID still identifies each script target and parent after rebuilding the engine. Reordering changes picking where shapes overlap.

Studio and Player use the same exclusive BMP writer in the render package. Studio permits capture only for a paused or finished preview. Windows asks for a destination. Experimental Linux skips occupied entries including dangling symlinks and chooses the first free frame-N.bmp in the working folder, from 1 through 9999. Exclusive creation still guards against concurrent writers. It renders an immutable engine snapshot through a separate offscreen wgpu instance on demand. This avoids editing overlays and keeps the window renderer independent. Capture can fail on a GDI-only system. Standalone Player owns the optional --capture output path. Replay text cannot select a filesystem destination. Successful replay and final offscreen rendering precede exclusive file creation. Every time or input command invalidates the same pixel cache used for assertions. The final image consumes one of the 64 rendered frames unless already cached. The encoder writes uncompressed 24-bit BMP in bottom-up BGR order from opaque top-down BGRA pixels. Stage width makes each row a multiple of four bytes. Failure during a write can leave a partial new file. Existing paths are never replaced. Logical replay without pixels remains independent of graphics.

## Desktop test targets

Focus on desktop first. Windows is the immediate implementation and test platform. The next native verification targets are macOS (Apple Silicon and Intel), Debian and Ubuntu. Defer mobile work until the maintainer reopens it. The local web exporter is described under W1. The Player accepts a bounded text replay using the same input and frame-update path as the desktop window. This keeps headless execution independent of window availability and adds no internal dependencies. Replay checks gameplay and stage positions by object ID. On Windows, experimental Linux Vulkan and macOS Metal builds an optional pixel assertion renders the current frame through wgpu. Color checks share the readback until the next input or time command. The opt-in graphics runner checks required test names and adapter diagnostics. Visible window presentation requires separate testing. See the [native test matrix](platforms.md).

## Open questions

| Area | Remaining decision |
| --- | --- |
| Workspace | Minimum Rust version and target matrix beyond Windows x64 MSVC. |
| Scene and time | Nested identity, synchronization, propagation and script scheduling. |
| Rendering | Mesh interface, caching and reuse across frames. |
| Scripts | Language, values, execution limits and host APIs. |
| Persistence | Long-term versioning of projects, distribution files and bytecode. |
| Platforms | Native graphics integration, minimum supported OS versions and browser host responsibilities. |

Keep historical decision IDs when proposing replacements. Record the date, rationale, consequences and superseded decision. Keep planned work distinct from verified behavior.

## VS1 | External scene controllers

Under V04 and V05 the CLI supplies the compiler with instance IDs and motion availability. The compiler resolves a typed class into a table of bytecode programs. The CLI attaches them to the visual scene in drawing order and validates the complete export before writing. A script cannot silently replace an inline action. This keeps the compiler independent of document parsing and the Player independent of compilation. It also preserves existing exports and the package graph. The current cost is explicit relinking on every script change. See the [language contract](vetorim-script.md) for the proposed UI and media model.

## W1 | Browser applications

The maintainer requested HTML, CSS and JavaScript as a compilation target. This extends V06 beyond the original WebAssembly plan. The CLI validates the same scene and instructions for each target, serializes the scene as data into a classic external script and supplies the shared star and diamond contours from the core type. This makes the page portable without a web server or dependency installation. The browser host interprets the six bounded operations using Canvas 2D, requestAnimationFrame, DOM events and a monotonic clock. It has no dependency on the native Player or a remote service.

The tradeoff is a second implementation of sampling, hit testing and dispatch. Use the same replay fixtures to catch drift. Canvas path edges, cosine rounding, event timing and background throttling may differ across hosts. W1 does not implement WebAssembly, browser editing or native GPU rendering in the browser. The web exporter creates a fresh directory, writes exclusive files and writes index.html last. A failed write can leave a partial directory. Keep the visual and script sources for future edits.

## VS2 | Controller preview in Studio

Studio keeps a bounded controller snapshot outside the editable Scene. The editor engine continues to load independently valid visual documents. On preview entry and export, Studio and the CLI both use Scene::link_controller with a compiler callback. The format package validates the resulting instruction bindings without importing the compiler. Destination inspection uses the linked engine. Leaving preview reconstructs the visual engine. This isolates runtime state and preserves the existing recovery and undo contracts. VS5 adds explicit reload. The visual editor cannot yet load projects whose validation already depends on a linked action.

## VS3 | Typed branch encoding

The v1 program object gains an optional branch with a playing target and an otherwise array of typed instructions. The existing op, target and then fields form the primary block. Omission preserves old serialization. Older native readers deny unknown fields and reject this extension. VS3 validates both arms and the condition before loading a scene. Combined storage is bounded to 16 calls with at least one in each arm. Collection stays unconditional so the engine can compute game goals statically. The VM reads the host running flag once and dispatches one block. The JavaScript host uses the same test. No branch recursion or new package edges are required. CLI inspect lists primary actions in actions, the condition and alternate calls in branch, and counts both arms.

## VS4 | Private Boolean state

Each compiled listener carries a sorted flags array of name and initial Boolean declarations when state is present. This repeats a bounded declaration table to keep programs independently verifiable without changing the visual scene schema or package graph. Program decoding rejects duplicate declarations, unknown assignments and predicates, malformed records and more than 32 flags. A branch selects exactly one of playing or flag. Both arms are validated. Scene validation merges declarations and rejects conflicting initializers and unions over 32. The compiler emits settrue, setfalse and flip only for typed assignments. The legacy action parser does not accept them.

Each engine allocates its own Boolean map. The host exposes reads and writes to the VM. The web runtime uses a Map to keep script names separate from JavaScript object properties. Restart reloads the initial values and no live state enters scene serialization. CLI inspect exposes a flags object with initial values when present. Older native readers reject the added fields. A VS4 Player still reads earlier documented programs. Export size includes repeated declarations and remains subject to the 2 MB .vplay limit.

## VS5 | Explicit controller reload

The Studio session retains the absolute controller path and last accepted text. F5 reads a bounded regular file, links it against the current drawing and constructs a replacement engine before changing either the text or preview. Failed reads and links keep the previous engine. A successful load ends any drag, clears pending tools and starts at zero. Both outcomes discard later input in the same batch to avoid editing or running the wrong revision. Linux opens files without following a final symbolic link and with nonblocking flags. Document replacement drops the attachment. No watcher, background reload, script write or new dependency is needed.

## VS6 | Compound conditions

A branch has exactly one predicate representation. Simple flags and motion checks retain their original wire format. Compound tests use expression, a prefix array of at most 31 typed terms. The binary operators `and` and `or` each consume two subexpressions. The unary operator `not` consumes one. The operands `flag:name` and `playing:id` consume none. The decoder counts open operands, rejects missing and trailing terms and validates every field. Scene validation checks every referenced motion. CLI inspect exposes the same array. Short-circuit execution walks over skipped terms without querying their host values. Recursion is bounded by the validated term count and the source parser limits explicit grouping and negation to 12 levels. Conditions have their own budget independent of the 16 handler statements.

## VS7 | Windows controller selection

The Windows File menu uses the existing open dialog with a .vts filter. Studio checks the extension, reads a bounded file and links against the current scene before committing the path and text together. This reuses the launch path and leaves visual undo and recovery independent. Selection and detachment consume the rest of the input batch. Both require edit mode with no active drag or pending targeting tool. The session binding can be restored explicitly after reopening a drawing.

## VS8 | Signed counter state

Each participating program carries a sorted counters list of name and initial i32 pairs. Empty lists are omitted to preserve older output. The decoder validates declaration shape, unique types, references and a 32-counter budget. Scene validation merges matching initializers across handlers and rejects conflicts. The CLI inspect report includes initial counters. The engine owns per-instance values. The VM uses wrapping increment and decrement and supports zero assignment. The browser uses a separate Map and signed 32-bit conversion after each update. Prefix terms eq:name:value and ge:name:value contain a canonical signed decimal literal. Treat each comparison as one typed leaf to keep the existing evaluation budget. Older Players reject the extension. The compiler and VM continue to communicate through bytecode only.

## VS9 | Read-only preview inspection

The engine provides a borrowed iterator over script field names and typed copies of their current values. Boolean fields precede integer fields. Ordered maps keep lookup order stable across restarts. Only Studio tracks a watch index. It reads the selected value after input and time updates. Diagnostics take precedence. No debug instruction, extra file or exported state is required.

## VS10 | Typed replay assertions

Player reads the engine's existing field iterator. The JS verification harness reads the corresponding runtime maps. Both compare the expected token to the canonical text of the typed value, so alternative number spellings and implicit conversions fail. Preserve physical line numbers across comments. Assertions do not enter bytecode, the exported web application or the scene format.

## W2 | Shared web export

The CLI and Studio both pass a compiled Scene to vetorim-format::web::export. The format package owns the embedded output templates and writes a new directory with player.js, style.css and finally index.html. The CLI retains explicit destinations. Studio numbers directories relative to the original launch folder and keeps its save point unchanged. Validation and serialization precede directory creation. A failed write can leave a partial folder, which a later Studio export skips. V07 remains at 15 packages and 28 internal edges. Neither the CLI nor the format package depends on a native runtime to generate browser output.

## VS11 | Scripted visibility

The compiler lowers visible assignments to show, hide and togglevisible instructions. Validation accepts existing targets with or without motion. Toggle reads the local flag. The native engine tracks locally hidden IDs per instance and refreshes an effective mask in parent-first order on change. The browser computes the same flag alongside world transforms. Both keep paint order, advance hidden tracks and skip hidden nodes for drawing, pointer targeting and arrow input. Collection also suppresses drawing and input until restart. Visibility does not change score or alter the project. The visible replay assertion reads effective visibility, including ancestor suppression and collection. This extension requires a current Player.

## VS12 | Local visibility predicates

A visible:id expression term reads the same local Boolean used by togglevisible. The compiler requires a scene field, and scene validation resolves every term before execution even in skipped branches. The VM and JS evaluator consume the prefix term without reading state when the operand is skipped. The effective display mask remains distinct so controllers can inspect a hidden subtree before restoring its parent. Visibility terms count against the existing condition budget.

## VS13 | Portable source directories under V02 and V05

A .vproj directory pairs scene.json and controller.vts without embedding behavior in the drawing. Fixed names allow moving the project without rewriting paths. Studio and CLI resolve the same entries through vetorim-format and pass source text to the existing compiler. Player still reads compiled scenes. The drawing path remains the recovery identity. Folder startup rejects linked members to keep editing local to a copy. On Windows, the existing windows-sys library provides the link count through a file handle. These entry checks assume a trusted local filesystem without concurrent path replacement. No internal dependency edges change.

VS14 adds a Studio copy operation for this directory contract. F7 validates the bindings against the current drawing before creating a fresh directory. It writes the loaded script and source drawing with exclusive file creation. A filesystem failure can leave an incomplete directory, which subsequent copies skip. This operation keeps the current recovery key and dirty state because the copy does not replace the active document.

VS15 gives Windows Studio an explicit project command using the existing JSON picker. The selected scene.json identifies its .vproj parent. Studio validates the pair and creates the replacement editor state before switching recovery to the drawing path. Ordinary source opening remains drawing-only so selecting a JSON file never implicitly attaches a sibling controller.

VS16 uses Studio as a source generator. F8 and --starter share the same selected-layer template, compiler validation and exclusive project writer with F7. A moving layer receives a MovieClip field and toggle call. A static layer receives a Sprite field. Both handlers increment an int counter. Studio attaches the generated script after both files have been written. The original document and recovery identity stay active. No new VM instructions or implicit scene actions are needed.

VS17 extends the grammar without changing the wire format. Both equality spellings require an int field and literal. Inequality and less-than negate the existing equality and lower-bound tests. Greater-than tests the successor bound and less-than-or-equal negates that result. At the maximum signed int, use the always-true minimum bound and invert the choice of negation. This preserves field validation and short-circuit reads even at the boundary. The existing 31-term limit applies to the compiled expression.

VS18 allows a guard as the entire handler body. Omitted else compiles to an explicit guard set to true and an empty otherwise array. Normal branches omit the marker and still require a nonempty alternative. Missing alternatives and unmarked empty arrays remain invalid. This lets the VM and generated JavaScript execute zero instructions on the false path using their existing branch loops. Older Players reject the new marker. Existing two-way programs retain their original encoding.

VS19 introduces constructor shortcuts. compile_controller returns ScriptBindings with a program map and per-instance arrow names. The existing compile_script entry point rejects keyboard declarations to avoid silently dropping them. The scene linker applies keys to a compiled copy, rejects drawing conflicts and validates global uniqueness. A shortcut requires a listener on the target itself. The existing Player and JS dispatch reuse that listener and respect effective visibility. Keys are already part of the scene format, so the VM and dependency graph stay unchanged.

VS20 adds bounded moveBy calls to Sprite and MovieClip. Zero-argument opcodes retain their string encoding. The new op value is a named object such as `{"moveby":{"dx":40,"dy":0}}`. Both components are required signed integers in the range -10000 through 10000. Older Players reject the object. Both branches validate targets and operands before execution. The VM delegates movement to its host. Each host keeps per-instance offsets, clamps each axis after every call, and adds the result to the sampled local position before resolving ancestors. Rendering and hit testing share this transform. Track reset retains offsets. Restart and fresh playback clear them. No authored coordinates are mutated.

VS21 adds the prefix term overlap:first:second to condition bytecode. The compiler requires two declared scene fields. Validation checks both IDs even if evaluation will short-circuit. Each host tests strict positive intersection of the two objects' own world-space bounding rectangles with effective visibility. The native engine samples the current transformed sprites and JavaScript uses world positions refreshed before input. This is an event-time predicate, independent of pixel coverage and drawing order. Earlier Players reject the new term.

## P38 portable exports

The authoring kit uses its own CLI to export each saved project into a temporary distribution. The test requires exact agreement with the individual bytecode and web builds and checks that repeat creation fails. Two additional projects compile the named integer and Boolean variants. Their output must match the corresponding shipped examples. Only the example scripts are added to the inventory.

## VS45 combined Studio export

F11 uses the shared format writer with Studio's in-memory compilation. Unsaved drawing edits and the last accepted script travel together. Preview runtime changes stay out of both artifacts. Numbered release folders are independent of web-only exports and editable project copies. The command skips occupied names, preserves undo and preview state and reports failures alongside recovery guidance.

## VS44 combined project export

The CLI resolves the two validated project members and links one scene. The format library prepares both serialized forms from that scene before exclusively creating the output directory. The layout is project.vplay alongside Web/index.html, Web/style.css and Web/player.js. The CLI resolves the existing destination parent and source directory before checking containment. Windows rejects ambiguous final names before joining them to the verbatim canonical parent. The operation preserves existing destinations. A write failure may leave a partial directory, which is never reused. This command adds no package dependencies and requires no runtime or GPU.

## VS43 Boolean constants

One typed constant table covers integers and Booleans. Binding checks resolve names before bytecode emission. Boolean comparisons, flag initialization, flag updates and UI properties use compile-time values. Mutable fields retain their existing operators. The visibility parser distinguishes a Boolean constant from the mutable integer on the left of a threshold. No new runtime state or opcode is required.

## VS42 private integer constants

The compiler keeps integer constants separate from the ordered mutable counter map. Each use resolves to an i32 before bytecode generation, preserving counter slots, operation limits and native and web formats. The parser distinguishes fixed operands from live counter references. Initializers see earlier declarations only. The contextual keyword const keeps existing identifier bindings valid.

## P37 portable project assembly

The kit generator calls the packaged Studio executable to construct each scripted project. It checks the drawing as parsed JSON, the controller as bytes and the two exports against the independent source pair. Every second creation must fail without changing the first copy. This exercises the same command that creators use from the portable folder.

## R9 portable authoring records

The four scripted workflows expose fixed Studio and CLI commands for an editable project and both exports. The verifier checks the command sequence against an allowlist. It runs fixed argument vectors, moves each new project away from its temporary input pair and checks it after those input copies are gone. The bytecode and web files must match the direct route. Replaying identical scenarios through both paths does not increase the unique assertion count.

## VS41 project assembly

Studio can save a validated scene and controller pair from the command line. The --project command uses the same linker and exclusive directory writer as the interactive project copy. The CLI can reopen the resulting .vproj without access to either input path. The drawing is serialized from the parsed model and may have different formatting. The controller retains its UTF-8 text. The native harness compares both export targets with independent source inputs. It requires an untouched destination on binding failure and refuses to populate any existing folder.

## VS40 Studio preview verification

Studio consumes the same Controls, ControlsInput and Scoreboard replay instructions through its own input adapter. Each assertion compares the preview frame with the live engine frame. Leaving preview must restore authoring state including selection, undo history and controller binding. The native report requires both scripted preview tests to pass. It counts these tests separately from Player replay assertions.

## N8 native scripted coverage

Native evidence includes one project with game rules and one with timeline controls. The test uses Studio recipes and pairs the outputs with typed controllers in temporary project folders. Separate CLI processes reopen and export each folder. The report counts the motion and input runs independently. A matching web export verifies file generation only. Native graphics evidence still requires the explicit graphics run.

## P36 desktop source snapshot

The source ZIP carries the Cargo workspace, explicit example inventory, retrieval corpus and offline checks. Its root FlightStudio.cmd starts Cargo against the source checkout. The compiled Windows kit uses a different launcher resolved beside the packaged Studio executable. Keeping packaging templates under tests prevents them from replacing the workspace entry point. Status resolves numeric kit identifiers and the approved P35b correction explicitly. An extracted build validates the selected inputs before the ZIP is written.

## R8 scripted workflows from Flight

The authoring corpus includes two typed controllers for separate extensions of Flight. Controls and Scoreboard share a base drawing and add different child layers. A controller belongs to the drawing produced by its recipe. The offline retrieval test checks both incorrect pairings, recreates each scene, validates its script and exports bytecode and a web site. Controls includes a restart between its behavior and input checks.

## W7 browser diagnostics

The Vetorim web W7 report covers 27 projects and 670 assertions. Scoreboard contributes 139, Bonus 21 and Controls 46. The Controls run starts fresh for each of its behavior, inherited input and graphics segments so that one replay cannot carry disabled layers into the next. Each of the thirteen editable projects uses its native graphics replay. The dashboard combines 507 base checks, 18 input checks and 145 graphics replay checks, including 119 color samples. W4 and W6 keep independent project orders and counts. Report validation establishes consistency only. Real Canvas verification requires browser execution.

## W6 browser diagnostics

The offline dashboard replays 24 projects and restarts all ten editable authoring examples before their graphics replay. The new Vetorim web W6 report identifies the expanded 464-assertion suite. The original Vetorim web report remains tied to its original order and 383 assertions. Validation checks internal consistency only. Node models opaque fills for fast logic checks. Browser Canvas and native GPU execution require separate evidence.

## VS34 Boolean literal comparisons

The compiler resolves equality or inequality with a Boolean literal to the original predicate or one prefix Not. It consumes one comparison per precedence level and requires parentheses to compare an integer test result. Negation counts toward the existing term limit. No host or serialized format change is required.

## VS35 score-driven visibility

A statement such as `cover1.visible = points < 5;` emits one operation such as `{"visibleif":{"slot":1,"test":"lt","value":5}}`. The slot indexes the program's validated counter table. The test is eq, ne, lt, le, gt or ge. The operand is a signed 32-bit literal. Static linking checks the source field, program validation checks the index and scene validation checks the destination in either branch. Both hosts sample the current value during execution and write the existing local visibility flag. Descendants inherit effective visibility and restart restores all flags. No frame polling or persistent binding is added. Older Players reject the new opcode.

## VS36 private action methods

The parser stores each nonempty helper's typed instruction list and declaration location after the constructor. Only handlers can call previously declared helpers. A handler receives a copy of the validated operations at each call site, preserving order and the existing program budget. Calls in a helper are limited to scene operations, so no call graph, stack or runtime dispatch is required. Event parameters stay local to listeners. Final program validation still checks both branches together and collection is checked for every receiver. The location table continues to report listener methods only. Scoreboard compiles to the same bytecode as the explicit VS35 version.

## VS37 typed Button input

Under V04 and V05 a public Button binds to a layer without its own motion and requires a click listener. The type is checked during linking. The executable representation uses existing layer identities and programs. The enable, disable and toggleenabled operations and enabled:id term require a static target with code, including in unselected branches. Both runtimes keep local disabled IDs outside the drawing. The native dispatcher checks ancestry after picking the frontmost layer and before resolving the listener. JavaScript caches inherited input state with world visibility. Arrow dispatch enforces the same ancestry rule. A disabled hit consumes the input. Disabled state does not change painting, motion, geometric overlap, listener inspection or descendant flags. Restart clears it. Controls own their artwork. This release does not implement focus or native accessibility widgets.

## VS38 playback panel authoring

Studio applies the embedded controls recipe to a separate copy. It verifies the expected static hierarchy, generates a controller and links it before committing one drawing snapshot. The separate binding command uses the existing numbered project writer, preserving the drawing's undo and dirty state. The headless command reuses both steps and an explicit fresh destination. Generated scripts control every existing motion track. Budget two instructions per handler for enabled state and amber visibility. Each motion adds one operation and up to thirteen tracks leave room for a counter. The resume guard uses up to 29 terms and starts initially paused tracks. No engine dependency on panel names is introduced.

## P35 playback panel distribution

The desktop kit ships the handwritten Controls controller next to its drawing in Controls.vproj. The generated Playback controller has a different class name and guard. Compare drawings byte for byte and require both scripts to pass the same input and motion replays. Keep Studio launchers at the kit root so they can resolve editable projects independently of the current directory.

## VS39 input inspection

The engine resolves the nearest disabled layer in the same target-to-root traversal used for pointer and arrow dispatch. Studio and native replay inspect a read-only view of that result, the local flag and effective visibility. The JavaScript replay harness observes the local disabled set and the existing inherited world flag. Visibility is checked separately. The inspection adds no persisted data and does not change the event target.

## P39 offline gallery

The kit builder renders one deterministic SVG per scripted export through Player and checks its digest against P38 reference frames. The static index links to the 13 sibling web pages and lists their editable projects. The gallery needs no JavaScript. Individual players use local JavaScript. Desktop commands appear as text. Browser rendering and keyboard interaction still need native verification.

## VS46 workspace launchers

StarlockStudio.cmd and TidepostStudio.cmd resolve the workspace from the launcher directory and pass an explicit drawing and controller pair to Studio. The launcher selects the sources without generating a project. F7 creates a new editable copy. The portable kit instead loads existing project directories directly. No Player, format or script semantics change.

## VS47 built-in Studio templates

Studio embeds the Starlock and Tidepost drawing and script pairs at compile time so an author can create a project without the repository. Rebuild Studio to pick up changes to these examples. The fixed template names select embedded data and never resolve arbitrary input paths. The existing project writer validates the linked scene before creating the output folder. A failed write may leave an incomplete folder. Preserve it and retry with a fresh name. Player and CLI receive ordinary projects or exports with no template dependency.

Run `python -B tests/templates.py` on a Windows debug workspace with Node and GPU access. It compares separate source builds with template exports, exercises both native and JavaScript replays, then changes behavior in each copy.

## VS48 Windows template menu

File menu selections carry a static template name through the render input queue. Studio resolves only its known embedded pairs. In design mode the existing document guard protects dirty or recovered drawings. Studio writes a new numbered project with the F7 writer and reopens the drawing with its controller before switching the recovery key and replacing the document. Remaining queued edits are discarded. A failed open leaves the generated folder in place and the previous document active. Existing projects are never reused.

## P40 portable templates

The kit builder creates both embedded templates in temporary storage with the copied Studio executable and rejects duplicate creation. It compares the two editable files with the explicit project workflow and verifies bytecode, HTML, CSS and JavaScript from combined export. Windows also exposes both templates through File. The generated gallery points to the desktop workflow in plain text.

## VS49 Windows menu verification

The Windows Studio dev dependency enables the renderer menu-test feature. A hidden window with the real Studio menu receives WM_COMMAND for each matching native File label. Its regular message queue yields inputs for the Studio document handler. All edits use temporary project directories. The test drives reload, preview, saving and export through Studio inputs. It does not automate a user's desktop or an external editor. The feature is absent from ordinary builds.

## VS50 signed constant operands

The compiler reads an optional minus before resolving integer operands. A named constant uses checked negation, so negating the minimum signed value cannot silently flip the intended direction. Signed literal parsing still applies the sign before checking the 32-bit range. The result is an ordinary immediate. Compound updates retain wrapping runtime arithmetic. VM, Player and JavaScript formats are unchanged. Keep the literal Starlock template as an independent reference for the grid-step variant.

## P41 desktop source verification

The source builder assembles an explicit inventory and validates the extracted workspace with a separate Cargo target directory. The optional --templates check runs template exports, signed movement, Node simulations and desktop replays before writing any ZIP. It needs Node, graphics access and an offline Cargo cache. The default validation remains independent of Node and GPU access. The ZIP contains source and documentation only. Build reports, recovery files and the checksum of the completed archive stay outside it.

## VS51 source comments

The controller scanner consumes block comments from the original source slice between tokens. It finds the first closing delimiter after the opener and reports missing delimiters at the opening slash. Source positions remain relative to the original UTF-8 text, with an optional leading BOM excluded from the first column. Compiled programs and the VM contract are unchanged.

## VS52 script editor caret

Studio passes the one-based compiler line and Unicode scalar column to the Windows editor after a rejected save. The existing line-only renderer entry point delegates to column one. Windows normalizes newlines to CRLF and computes the offset in UTF-16 code units, skipping the optional BOM when counting source columns. Columns beyond a line stop at its end. Out-of-range rows fall back to the start. The editor writes only through the existing project copy workflow.

## VS53 script validation in the Windows dialog

Studio supplies an owned validation callback over a snapshot of the current drawing. The modal dialog passes the same normalized text used for saving. The callback runs the existing link path without retaining the compiled result. The renderer only displays validation feedback and positions the caret. A subsequent edit clears the result. Saving independently validates and writes an exclusive project copy. The callback is scoped to the dialog thread and cleared on exit. Line-only and column-aware editor callers without a validator keep the original workflow.

## P42 portable draft validation

Package the commented grid controller beside the original script. The copied Studio must preserve its bytes in a new project and reject an unfinished comment without creating output. Compare the combined export with Starlock across bytecode and all three web files. Windows exposes the modal draft checker. The CLI and project export checks also apply to the experimental non-Windows kits.

## VS54 Windows draft correction verification

The menu-test development feature can supply one temporary draft on the current test thread. The F4 handler runs Studio validation inside the native edit dialog, inserts a missing semicolon at the diagnostic caret, checks the corrected script and cancels or saves. The probe supplies no external window handle. A second dialog request fails closed. The normal build does not enable the probe. The test compares F11 output from a running preview to the saved project reopened from disk.

## VS55 Windows preview timeline

Studio derives the inspection range from the deadline, selected motion or longest motion. The native Windows strip below the stage uses thousandths of that range. The normal renderer entry point supplies no strip. A press on the strip captures the mouse until release. Consecutive drag events are coalesced and edge positions clamp. Studio restarts the engine, advances once and pauses. The position describes elapsed preview time, independent of an individual object's play or pause state. The range ends at the deadline or one millisecond before a loop wraps. Seeking discards transient game input. Drawing data, undo history, exported frames and Player controls remain independent of this overlay.

## VS56 destination markers

Studio computes the first traversal's arrival times with the same weighted, millisecond-rounded calculation used by Shift+B. The return leg contributes to the duration. Only a selected autoplay track contributes markers. The timeline reports each destination's original index and normalized position. The Windows renderer uses the same pixel centers for painting and hit testing, reserving both endpoints for free inspection. A hit returns the index so Studio can use the exact arrival time without converting pixels back to milliseconds. Closely spaced destinations can share a pixel. J and L remain available for adjacent stops.

P43 distributes the Windows preview timeline with Studio. Orbit uses an existing scene. Seeking and destination selection live in the editor and require no changes to packaged Player or web formats.

## VS57 fine preview navigation

Windows Studio maps comma and period to relative seeks of one millisecond and Shift to ten. Both directions reuse the scrub restart path to make the inspected frame independent of earlier clicks. The starting time is the exact phase used to position the handle before pixel rounding. A timed game includes its deadline. A looping timeline stops one millisecond before the next cycle. N still advances live state. Neither the project format nor Player changes.

## VS58 integer constant expressions

Under V05 the compiler folds multiplication, addition and subtraction in private int constant declarations before installing each name. References therefore resolve only to earlier constants. A checked i32 operation reports overflow at its operator even if a later operation would bring the value back into range. The parser limits each initializer to 64 operands and 16 nested groups. This preserves the bytecode and browser instruction sets and leaves runtime counter arithmetic unchanged.

## VS59 movement formulas

Each moveBy argument uses the VS58 evaluator with a fresh budget. The compiler passes the folded coordinates through the existing bytecode constructor, preserving the movement bound on each axis and a single movement instruction. No runtime expression evaluator or counter access is introduced.

## VS60 editable Starlock grid

The optional grid-formulas.vts controller reuses the Starlock drawing and its six listeners. SCALE changes the movement offsets only. Cell counters and collision guards continue to describe the original board, so 4 is the playable scale. F7 retains the accepted source formulas for further editing. F11 emits the compiled offsets without storing the current play position. The built-in template remains a separate literal reference.

## P44 portable grid controller

The Windows launcher pairs the existing Starlock drawing with grid-formulas.vts. F7 creates an editable copy. The original game remains the comparison for bytecode and web exports. The package validates the scaled controller separately and rejects overflow before creating a project.

## VS61 Studio command bar

Studio provides the Windows renderer with a mode label and eight command labels paired with existing inputs. The renderer draws a 48-pixel strip above the 900 by 540 stage. It maps pointer coordinates back into stage space for drawing and scrubbing. The strip has its own area of the presentation buffer, outside the offscreen GPU texture. Capture begins on a button and release must match both the original button and the current bar. Other renderer entry points keep their original dimensions. Non-Windows hosts retain their existing interfaces. No toolbar state is serialized.

## VS62 Studio properties

The right panel adds 252 client pixels in Windows Studio. The stage retains its original size and origin relative to the toolbar. Studio supplies the selected source object's local position, size, parent, shape, RGB value and ten commands. The renderer checks the selection index and ID again before accepting a property click. The same edit handlers perform validation, history updates and persistence for shortcuts and panel commands. Preview and empty selection expose no property actions. Player and exported scenes contain no panel.

## VS63 Studio hierarchy

Studio resolves parent IDs and traverses the hierarchy iteratively with frontmost siblings first. The six-row window follows the selected source index. Page buttons move the selection to the first row of the neighboring page without creating history. Rendering uses the source array for paint order. The tree is a separate view. Windows checks the page snapshot before dispatching a row command. Preview provides no layer page.

## VS64 Design keyframe timing

Windows Design mode presents one cycle of the selected motion, including a closing leg. Preview continues to show elapsed playback and any deadline. A Design drag holds a temporary marker position until release. Capture loss, keyboard interruption or track replacement cancels it. The renderer and Studio share the same integer calculation for the proposed and committed positions. It combines the adjacent leg weights, reduces the unchanged ratios by their greatest common divisor and searches legal integer scales for the closest split. Each leg remains in 1 through 100. All other normalized boundaries stay exact and the period is unchanged. The existing editing transaction stores a single history entry. No new scene or runtime encoding is needed.

## VS65 script editor overlay

The Windows editor uses a native EDIT control with a per-window subclass for painting. The existing windows-sys dependency enables the Shell bindings for the common controls subclass functions. A display-only scanner identifies tokens using UTF-16 offsets and keeps block comment context across lines. It draws visible ASCII runs outside the native selection. The existing Studio validation callback supplies the diagnostic position. Editing clears stale marks. The overlay never changes the source buffer, undo stack or compiler and is skipped for very large drafts.

## VS66 reusable component library

A .vcomp file is a version 1 source scene constrained to one self-contained hierarchy. Validate it independently before merging to reject accidental links to similarly named external objects. The root is detached at its design position and descendants retain local transforms. The destination retains its game settings and background. Global keys and external controllers stay in their owning project. Each insertion reserves a free prefix, includes the source index in generated IDs and remaps parent IDs and click targets. Names may be shortened to fit the 64-character ID limit. The root receives a staggered offset, constrained to the stage. Instances are independent source copies. A successful insertion is one Studio transaction. Source file creation is exclusive and there is no runtime dependency on the library folder.

### VS67 browser evidence for V06

VS146 adds a standard macos-15 job alongside Ubuntu after the Windows pair. Require a native Apple Silicon Python process and arm64 Rust and Cargo hosts. Run the existing native headless tests and replays. Compare the Windows pair with an independent Mac export set, then use a fresh pass for Google Chrome. Invoke the version checks, platform probe and six cases through /usr/bin/arch -arm64. The MacIntel browser compatibility token does not establish the CPU architecture. Metal-dependent Player pixel replays remain separate from this hosted Mac job. All Canvas samples and all default desktop replay paths are preserved.

VS147 adds system Safari via the ARM64 Safari WebDriver on that same temporary Mac. A fresh loopback URL serves only the test page, CSS, player and replay script for each case. Use the session capabilities for product and platform, verify the URL and desktop agent on every navigation and compare all 24 digests with the independent export set. The Safari version and agent checks apply only to Safari records. Keep Chromium validation and the Windows pair transfer unchanged.

After two cancellations in the macos-15 queue, VS147 uses the standard macos-26 Apple Silicon image. Keep the native architecture checks and all browser requirements. A passing run covers the image actually used.

The VS67 test page probes a separate Canvas before deferred playback. If that surface raises InvalidStateError, request a readback-oriented context on the stage with willReadFrequently. The exported files and replay script remain unchanged. Report the probe outcome in Safari and diagnose failed stage reads independently. Only the original replay and its actual pixel samples determine success.

VS148 opens a second Safari session for original exports. A separate allowlist serves only index.html, style.css and player.js under fresh URLs after comparing each byte sequence with the Mac baseline. WebDriver reads DOM state and clicks the exported controls without setting the clock or acquiring a Canvas context. Viewport screenshots provide independent visual evidence in two scenes. Map stage coordinates through the CSS bounds and viewport scale. Allow up to eight levels of compositor color conversion per channel in these screenshots only. Retain the exact VS147 pixel checks separately.

The hosted Safari element click command returned success while all six pages stayed in Playing. Use WebDriver to activate the existing HTML button once through its DOM click method. This checks the exported listener and leaves pointer delivery unverified. Allow up to three seconds for the previous control state to change. Reject wrong pages and unexpected states immediately. Collect failures across pages and fail the job if any case fails.

Bound the compositor wait to three viewport attempts while paused. Preserve all color checks and complete the control sequence even if the viewport stays blank. Diagnose a failing session on a separate blank document with a default 32 by 32 Canvas. This diagnostic has no role in acceptance.

VS145 adds a second, independent Linux export pass to the Ubuntu job after the VS144 comparison. The preinstalled snapshot failed to start its sandbox on Ubuntu 24.04. Use the stable Chromium snap on the temporary runner. Inspect the native x86-64 payload and run only through the confined launcher. Check the resolved path, file metadata and version before and after the suite. The existing VS67 harness uses temporary profiles. Require a Linux user agent and exact agreement with the baseline before logging the Chromium JSON. The stable channel adds a download and can change between runs, so each run records the observed version. These checks provide local consistency evidence, not executable authentication.

VS144 passes the two Windows reports as a bounded JSON job output to a dependent Ubuntu job. The envelope carries the workflow run ID and commit, checked against the local checkout on both hosts. Reports travel as data through an environment variable, never as shell code. Only the paths from the successful Windows invocation are sent. Both jobs use the same read-only checkout pin. The Linux job builds the locked native target and compares six freshly exported cases against each Windows record. Exact SHA-256 comparisons cover index.html, style.css, player.js and check.js. No hashes are normalized. This adds a sequential build and avoids persistent artifact storage. The envelope provides consistency checks within the workflow, not independent authentication.

VS143 pins [actions/checkout v7.0.1](https://github.com/actions/checkout/releases/tag/v7.0.1) by full commit ID. Its action manifest declares Node 24 for checkout and cleanup. This removes reliance on the runner overriding the Node 20 runtime requested by v4. Updating the action now requires reviewing a new pin. The runner's Node executable for export tests is independent of the action runtime. Repository access remains read-only and checkout does not persist credentials.

VS142 shares one binary UTF-8 writer for generated check.js and test.html across the VS67 suite and the offline dashboard. Python source literals and the VS141 export templates supply LF. Writing bytes avoids host newline translation without rewriting escaped values. VS67 rejects CRLF in all four hashed files. Older Windows reports with CRLF scripts remain historical evidence and will fail comparison with a fresh LF script. No report format or runtime behavior changes.

The pair explicitly builds for x86_64-pc-windows-msvc under the workspace target directory. Both collections and the comparison copy the tools from that target's debug directory. This prevents inherited Cargo output settings from silently selecting an older build.

VS141 makes V06 web assets reproducible when Git changes template line endings. Both export paths convert CRLF to LF only in the embedded HTML, CSS and JavaScript templates. The exporter preserves final newline presence, serialized scene data and native output. This adds a temporary string per template but works for source archives and existing workspaces without Git configuration. Previously generated files are left alone. VS67 still compares exact bytes, so older reports with CRLF assets require a fresh browser run for this revision.

VS140 runs a locked offline Windows build, then independently attempts Chrome and Edge using the existing VS67 harness. The local activity lock prevents overlapping pair runs. Only paths returned by this invocation enter comparison. A successful single run is retained when its peer fails, but the pair fails. The public main workflow uses the standard Windows runner and a read-only repository token. It fetches locked dependencies before the offline build. Job logs retain evidence without a separate artifact upload. VS67 passed on hosted Windows with Chrome and Edge at revision 14544b9.

VS139 allows several explicit VS67 reports to share one freshly generated export set. Each report retains its own version and browser identity. A mismatch in any file prevents a batch verdict. Comparison reads saved evidence without launching browsers or counting distinct engines.

The opt-in template check loads fresh exports with the project headless Chromium harness. The test page adds a deferred replay after the original player script. The exported index and player remain unchanged. Keep this check separate from the 27-project dashboard and from Node simulation. Only a complete browser run can produce the VS67 result file. An absent result leaves rendering unverified.

## VS68 typed integer arrays

The compiler maps each private Array<int> element to a distinct private integer counter. Generated names avoid scene IDs and all source tokens other than comments. An index resolves before lowering, so the VM and web runtime use their existing slot and overflow rules. The element and scalar budget remains 32. Length is an integer constant. This preserves v1 files and requires no new runtime allocation. It cannot provide dynamic indexing, resizing or array identity. Those operations need separate runtime semantics. VS67 remains independent.

## VS69 constant floating-point arithmetic

Compile finite Number expressions in binary64 and require explicit conversion at the integer boundary. Round only once per requested conversion. The existing integer stage and v1 programs keep identical representations across both targets. The compiler rejects nonfinite results and narrowing overflow. Runtime Number state and fractional transforms require separate storage and validation decisions.

## VS70 indexed updates

The indexed opcode encodes a write mask and a read mask over the ordered counter table. Nonzero masks select private elements in ascending slot order. The compiler sorts its private aliases before allocation. For a masked write the named target holds the live index. For a masked read the operand identifies the slot containing the live index. A zero mask uses the ordinary target or source directly. The field bit distinguishes a slot from an i32 literal. At least one mask must be nonzero. Addition and subtraction are mutually exclusive. Validation rejects missing slots and masks reaching public fields in either branch.

VM and JavaScript resolve both operands before mutation and skip just the current instruction for an invalid runtime index. Updates wrap as signed 32-bit integers. No change to the fixed capacity or scene version. Older Players reject the new opcode. Programs using only constant indices still use existing operations.

## VS71 binary64 state

Programs may declare up to 32 private Number fields, distinct from int and Boolean storage. Omit the numbers table in legacy programs. Encode each finite binary64 initializer and numeric literal as two unsigned 32-bit words, high first. JavaScript reconstructs the bits with DataView. This preserves signed zero and values next to rounding boundaries without relying on JSON decimal parsing. Declarations with the same name must agree bit for bit across a scene. Restart restores those bits.

The numeric opcode has a kind, a slot and a literal. Slot 255 selects a finite constant and all other slots must resolve in the current program's Number table with an all-zero literal. Arithmetic targets Number fields. Only round, floor and ceil target int fields and require a live source. Validate both branches. At runtime ignore nonfinite results and conversions outside i32 without aborting the event. Native and web execution use the same finite-state rules. The stage remains integer-based. Old readers reject the new fields or operations.

## VS72 runtime movement axes

Two constant distances retain the moveby representation. For dynamic arguments the shift instruction has x and y axis objects tagged pixels, counter or rounded. A counter slot with a nonzero mask supplies a live array index. Rounded axes require a Number slot and a conversion method. Both branches check operand types and table bounds. Validate the movement target against the drawing. Compute both distances before changing any position. An invalid index or live distance outside the permitted range cancels only this movement. The existing offset clamp and timeline remain unchanged. Older Players reject shift.

## VS73 fixed fractional arrays

Array<Number> uses the existing Number field representation with separate private aliases. Reserve disjoint identifier ranges for integer and floating-point elements. Sort each range independently to preserve ordering for previously compiled int arrays. A constant index resolves before lowering and requires no new instruction. The compiler checks element type even when both arrays use the same index. State resets with the existing Number table.

## VS74 variable Number indices

Nonzero read and write masks on numeric instructions select elements from the Number table. The source slot or destination name then identifies the int cursor. A rounded axis can carry the same source mask. Zero masks are omitted, preserving earlier static representations. Validate the mask against the Number table and the cursor against the int table. A masked literal source and a masked conversion destination are invalid. Both runtimes read the original operands before updating. Out-of-range indices skip the operation. No allocation depends on the cursor value.

## VS75 fixed array operations

Lower reverse and fill to a single array opcode with a typed action. A nonempty operation names the first selected slot and selects the remaining elements by mask in the same table. The validator checks the destination name, mask bounds, privacy and source operand in both branches. A typed empty collection emits a no-op after argument validation. No changes to the encoding of older actions. Read the fill source once, then write all elements. Reverse uses symmetric swaps in the VM and a bounded snapshot in the web runtime. An invalid source index causes no writes.

## VS76 bounded arrays

Allocate storage statically for predictable event costs. Programs using variable lengths share identical counter, Number and bounds tables across listeners. Each bound identifies a nonempty private slot mask, element type and distinct zero-initialized private length counter. Reject overlaps, direct cell access and scalar writes to lengths in both branches. Validate sources including predicates and movement axes. Older fixed programs omit the bounds table and push flags.

Both runtimes select the lowest length bits of the declared mask in slot order. Push uses the first free bit and advances only after a valid write. Pop and clear shorten the accessible prefix. Cells outside it are inaccessible until overwritten. Restart restores initial storage. No heap allocation is requested by an index or by a script-supplied runtime size.

## VS77 constant indices and typed removal

Scan bounded index tokens after declarations and before compiling any listener. Allocate one hidden int cursor per distinct in-range constant across both element types. This costs one int slot per index but reuses the existing mask encoding and live-length checks without renumbering slots in earlier listeners.

Array Take targets a matching scalar field and requires an exact bound in the selected table. Validate both branches and reject length and bounded backing slots as destinations. The compiler additionally excludes fixed array destinations. Each host reads the last active cell before shortening the prefix. Empty sources leave the destination unchanged. Standalone pop retains its existing shrink encoding.

## VS78 live formulas

Fold constant subexpressions and preserve the single-field encoding. Reserve Number source slot 254 for a zero-based formula index carried by read or an axis mask. The optional table uses postfix steps, finite binary64 literals and checked field or array references. Formula steps cannot reference another formula. Validate every entry, including stack depth, exact final arity, masks, bounded storage and referenced formula indices. Cap programs at 64 formulas, each with at most 255 steps and 64 stack slots. Helpers share their formulas with listeners.

Evaluate before committing any operation. Missing elements and nonfinite intermediates abort that instruction. Use binary64 arithmetic at each step on both hosts. The native evaluator uses a fixed local stack. Exported JavaScript interprets the same checked data without evaluating source text.

## Structured collections proposal under V05 and V06

This section is a design proposal. VS78 accepts one-dimensional arrays of int or Number. None of the declarations below compile yet.

```actionscript
struct Body {
    var x:Number;
    var y:Number;
    var vx:Number;
    var vy:Number;
    var mass:Number;
    var active:Boolean;
}

// Proposed controller fields
private var bodies:Array<Body> = Array.withSize(256);
private var density:Array<Number, 3> = Array.withShape(16, 12, 8);
private var samples:Array<Number, 4> = Array.withShape(2, 3, 4, 5);

// Proposed handler statements
bodies[i].x += bodies[i].vx * dt;
density[x][y][z] = bodies[i].mass;
samples[t][x][y][z] = density[x][y][z];
```

A Body represents data. A displayed sprite can use it without becoming the owner of its physics state. Start with named value records and distinct int, Number and Boolean fields. Require unique fields, resolve names statically and reject implicit conversions. Each element starts with its own zero or false values. Whole-record assignment copies the values of the same declared type. Evaluate the source before modifying any destination. Defer recursive records, references, methods and dynamically sized members. Use explicit simulation steps with scalar dt. No physics engine or frame clock is implied.

### Shape and bounds

Array.withSize creates a fixed length. Array.withShape creates a fixed rectangular collection. Rank is part of the type and must match the number of positive compile-time extents. Require all indices in one access. Use zero-based int indices with the last dimension contiguous. Compute the flat index from left to right, multiplying by each next extent before adding its index. For shape (16, 12, 8), (2, 3, 4) maps to 220 and (15, 11, 7) to 1535. Validate each coordinate separately before flattening. A bad constant is a compile error. A bad live coordinate skips the whole instruction including any destination mutation. No partial views or implicit growth. A jagged array such as Array<Array<Number>> would need separate ownership, size and lifetime rules and is deferred.

### Storage and compatibility

The current mask selects a subset of 32 scalar slots. Widening it to 64 would still leave no room for other Number fields in a 4 by 4 by 4 grid. Keep existing masks, variable lengths and scalar tables compatible. Add a separate typed collection table with one validated schema shared by all listeners. Encode field types, extents and offsets once per definition. Use compact load and store operands referencing a collection, field and validated index sources. Preserve the compiler, bytecode and VM boundary. Validate compiled inputs independently, including both branches, before allocating runtime storage. Older Players must reject unknown instructions.

Compare a contiguous array of records with one contiguous column per field at implementation time. Columns map directly to typed arrays on the web, avoid per-object allocation and enable processing a single property across many bodies. Whole-record copies touch multiple columns. Prefer columns for the initial prototype. Use binary64, signed 32-bit integers and one byte per Boolean. The example needs 10,496 bytes for bodies, 12,288 for density and 960 for samples, excluding metadata. Enforce matching limits for rank, fields, total elements, buffer bytes and descriptor count across all collections on both hosts. Select exact limits with measurements before freezing the format. Check every product and sum against the limit before allocating. Web offsets must also be exact safe integers. Allocate once per controller instance. Share values across listeners inside the instance. Restore defaults on restart.

### Acceptance cases for implementation

- Verify distinct bodies, value copies, self-copy, wrong field types, invalid member names and duplicate fields.
- Verify a 4 by 4 by 4 grid alongside a live Number scalar and a rank-four fixture. Check the first and last cells, adjacent rows, each negative coordinate and each coordinate equal to its extent. A bad inner coordinate must never select the next row.
- Reject inconsistent listener schemas, invalid field offsets, wrong rank, zero extents, overflow and aggregate budget violations before allocation. A bad source must leave the destination unchanged.
- Save and reopen in Studio, replay in Player and exported JavaScript, and verify restart, independent instances and legacy scenes. Track real browser evidence separately.

## VS80 finite Number math

Compile constant abs, min and max calls with the same finite arithmetic as runtime calculations. Preserve signed zero by comparing finite operands with total ordering in Rust. The minimum of opposite zeros is negative zero, the maximum positive zero. JavaScript uses Math.abs, Math.min and Math.max. Represent live calls as unary or binary postfix steps. Verify stack depth before each step. Both arguments must resolve before a binary result is available. Reuse the existing expression operand and nesting budgets.

## VS81 fixed simulation clock

A click program omits every_ms. A timed program carries a positive interval aligned to 20 ms and bounded by 60000 ms. Frame handlers use 20 ms. Check event parameter types in the compiler. Reject timed collect, assigned keys and timed button targets in compiled input. Retain the single program per layer. Timed listeners are skipped when resolving clicks and cannot receive keys.

Use the scene elapsed clock for both hosts. Advance tracks to each 20 ms boundary, then dispatch due programs in object order if the game is still live. Timed scenes settle elapsed time before newly delivered gameplay input in the Studio, Player and web hosts. The native engine shares immutable scene data while mutating playback state. The web player invalidates world positions between scheduled handlers and paints once after the advance. Limit work to eight timed listeners and the first 250 boundaries per advance. Larger deltas preserve motion time and timer phase but intentionally drop extra callbacks. This bounds recovery after a suspended session. Restart restores the original clock and field state. Track pause and object visibility do not suspend the scene clock.

## VS82 fractional comparisons

Use one validated prefix term for a comparison against a named Number or a finite literal. Encode literals as two canonical unsigned decimal words representing the binary64 bits. A field operand must resolve to an unprotected Number slot. Validate both names and reject direct access to bounded array slots. Compare only active terms using native floating-point relations and JavaScript numeric comparisons. Signed zeros compare equal. Avoid reducing a strict comparison to an inclusive one by adding a unit, which only works on integer operands.

## VS83 String state

Keep String fields separate from numeric slots. Deduplicate write literals per program and reference field or literal slots with a typed write instruction. Conditions carry either two field names or one name and a literal suffix. Preserve the full suffix including colons. Validate both branches and cross-listener declarations. The VM reads values before mutation. Bound each UTF-8 value to 1024 bytes, each scene to 32 String fields and each literal pool to 256 entries. The JavaScript player counts bytes explicitly and both hosts count length by Unicode scalar value. Studio represents watched values with escaped quotes and control characters. No String becomes executable code or HTML.

## VS84 Numeric block-local variables

Reserve private numeric slots by source position before lowering any listener. Index masks and operand slots therefore remain stable across helpers and listeners. Each syntactic declaration uses a distinct internal slot, reused when the block runs again. Exclude source tokens and scene IDs from internal names. Bind a local after its initializer and clear the source bindings at block exit. Lower to zero followed by an ordinary typed assignment. This preserves the existing bytecode and prevents a skipped initializer from reading an earlier invocation. Internal counter names may be visible in diagnostic tools. They are not lexical names or an API.

## VS85 Numeric parameters and return values

Resolve numeric helper signatures before their callers. Reserve distinct numeric slots by parameter position along with block locals. Each invocation resets each parameter, evaluates and copies arguments in order, then expands void actions or writes the typed result to the destination. A helper cannot invoke another helper. This avoids recursion, aliasing caller variables and an additional runtime stack. The compiler counts resets, assignments and expanded actions against the event budget. Existing bytecode and execution hosts are unchanged.

## VS86 Bounded for loops

Encode a repeat header and a contiguous count of following instructions. Verify both branches independently, including extent, private cursor, source slot, read-only cursor and absence of nested headers. A count is snapshotted once and must be in 0 through 32. No backward jump is exposed. Execution is bounded by 16 encoded instructions and at most 32 executions of any body instruction. The VM replays a validated iterator slice. Web playback uses a generator over object headers, explicitly skipping primitive string opcodes because strings also have a repeat method.

## VS87 Fractional display coordinates

V06 and V07 retain authored integer positions and separate timeline sampling from script offsets. The compiler lowers scalar Number reads to readposition and writes to position, with a checked Number source and axis. Scene validation resolves the display target. The VM delegates local sampling and offset changes to the host. Engine and JavaScript keep binary64 offsets and quantize once per object for integer display and picking. This preserves fractional motion without changing scene geometry. Arbitrary coordinate subexpressions and subpixel rasterization remain open.

## VS88 Display alpha

V06 and V07 carry optional script operations alpha and readalpha. Local binary64 opacity multiplies down the Stage hierarchy, independently of visibility. Each figure receives a rounded byte after composition. The mesh packs straight ARGB, so opacity changes reuse geometry and invalidate the cached frame. wgpu uses source-over blending on the opaque stage. Windows uses a software triangle compositor for translucent frames when the GPU is unavailable. SVG uses fill-opacity and Canvas uses globalAlpha with a reset before the next background. Each shape blends independently. This avoids allocating group surfaces and gives overlapping siblings their own contribution.

## VS89 Affine composition

Under V06, core owns checked binary64 geometry and Stage composes it in parent-first order without changing paint order. Use Canvas coefficients [a, b, c, d, tx, ty] mapping a point to (a*x + c*y + tx, b*x + d*y + ty). Scale about the top-left local origin, rotate clockwise in degrees on a downward y axis, then translate by the existing integer sample. Exact quarter turns avoid small edge shifts. Parent times child preserves shear. Map all four corners for axis-aligned overlap tests and invert the matrix for local picking. Touching edges have no overlap area.

Each local scale and each composed linear coefficient has magnitude at most 1024. Each origin component has magnitude at most 16777216, enough for 512 accumulated steps of 30000. Reject nonfinite or out-of-range matrices and propagate absence down that subtree on this evaluation. If the absolute determinant is at most 1e-12 times the square of the largest absolute linear coefficient or one, whichever coefficient scale is greater, treat the transform as collapsed. Retain its origin, suppress bounds and inverse picking, and exclude descendants. Recompose from local data on subsequent evaluations. This is a geometry foundation. Script, renderer and web integration follow separately.

## VS90 Native transform pipeline

Engine stores transient Transform values independently of authored tracks. The Rust API rejects a nonfinite rotation or scale and scales outside [-1024, 1024] before mutating any field. Restart restores identity. World queries evaluate the VS89 matrix chain. Integer stage position queries round the origin with half ties toward positive infinity. Figures use that position alone for integral translations. For other transforms, a complete matrix takes precedence over the rounded position. Invalid subtrees and zero-area figures are omitted from painting and picking. Visibility flags stay independent.

Local meshes retain the existing tessellation tolerance. Applying the transform during assembly reuses geometry across animation frames. Extreme magnification can reveal polygonal ellipse edges. The software fallback uses the transformed triangles, and SVG emits a matrix. Native pointer tests invert the matrix against the original contour. Object overlap uses strict intersection of transformed axis-aligned bounding boxes, so it can include empty corners. No authored scene fields change. Script and web access follow in VS91.

## VS91 Rotation and scale

V06 supports typed transform and readtransform operations. Programs identify a property with a closed field name and a checked Number operand or destination slot. Scene validation resolves each target before execution. The VM delegates to the VS90 API. The Canvas implementation composes the VS89 matrix chain, including exact quarter turns, bounded coefficients, determinant checks and invalid subtree suppression. It uses the full matrix for drawing and inverse clicks. Restart rebuilds all local transform values. Existing scenes have identity transforms. The exported runtime requires the current player. Native and Canvas curve tessellation and trigonometric rounding can differ near boundaries.

## VS92 Typed class instances and field inheritance

V05 resolves script-local data classes before the public controller. Earlier base definitions avoid cycles. The compiler assigns deterministic private storage for each instance in field-name order, sharing the existing limits with scalar, array, parameter and local slots. Slot allocation excludes source identifiers and scene IDs. Source slices retain handler locations. Independent field storage requires no heap or new runtime opcodes. The type checker disallows reassignment, implicit conversion between live numeric types and inherited field replacement. This does not implement the structured collections proposal.

## VS93 Inherited instance methods

VS93 extends the VS92 compiler-only layout. Each data method is checked at declaration, including unused methods. An inherited method shares its immutable update list with derived definitions. Each call maps its symbolic field references to the selected instance after slot reservation. Static expansion keeps statement order and requires no dispatch table in the VM or the web runtime. Explicit this receivers and a bounded update grammar exclude recursion. Runtime behavior matches direct field updates.

## VS94 Closed contour geometry

V03 uses a bounded ClosedPath in core. Each of 3 through 32 knots has an anchor, an incoming control and an outgoing control. All six coordinates are integers in the inclusive local range 0 through 10000. The internal row order is [x, y, incomingX, incomingY, outgoingX, outgoingY]. Scaling to width and height leaves the original rows intact. Moving an anchor translates both controls. Editing a handle changes just that control. Rejected edits leave shared snapshots untouched.

The last knot connects back to the first. An edge is straight when the source outgoing and destination incoming controls coincide with their corresponding anchors. Otherwise the four points define a cubic Bezier sampled at 32 equal parameter intervals. Integer numerators with denominator 32768 keep topology tests exact on the sampled contour. Reject repeated anchors, collapsed edges, foldbacks, crossings and nonadjacent touches. Both windings are valid. A maximum of 1024 normalized points is cached per shape and shared across clones.

This first model supports one filled contour. Sampling can miss details between samples or show facets at high magnification. Validation applies to the sampled polygon. Control rows remain available for future refinement. Scene binding, rendering and Studio input follow separately.

## VS95 Path scenes and playback

A v1 shape can now use the single-key object `{"path":[[0,0,0,0,0,0],[10000,0,10000,0,10000,0],[0,10000,0,10000,0]]}`. Each row follows VS94. Primitive strings remain unchanged. Older readers reject this new form. Source, saved projects and Player preserve exact control rows. Reject duplicate or extra properties and scenes above 32768 total custom contour samples. Scene input size and object budgets still apply.

The shared normalized contour feeds lyon, inverse point tests, Windows polygons and static SVG polygons. The exporter includes the same samples by layer index for Canvas, alongside the original geometry. Cache keys include the control rows so edits invalidate earlier meshes while translation reuses them. Native and web use the same local rectangle for bounds. Tight path collisions remain outside this increment. Very small shapes, extreme magnification and edge coverage can differ across rasterizers. See [Harbor](../examples/harbor.json) and its [controller](../examples/harbor.vts).

## VS96 Studio pen

Studio handles the pen as an in-memory drawing transaction. The editable stage is 900 by 540 pixels. Clicks add corners. Dragging places the outgoing handle at the pointer and mirrors the incoming handle, clipping both to the stage. The draft derives its local box from anchors and controls, rounds coordinates to the VS94 grid, and caches the latest valid contour for a translucent overlay. Dotted guide lines connect the anchors. The last anchor is highlighted. A click within five pixels of the first anchor closes a contour with at least three points.

The source, controller and runtime stay unchanged until the candidate scene passes validation and encoding. One accepted layer creates one undo entry. The draft blocks switching, playback and export. A nonempty draft raises the close warning. Recovery saves only committed edits. An unfinished path does not survive a crash. Press Esc to abandon it without affecting history. Use the workspace build, since older kits lack path support.

## VS97 Control point editing

The design-mode Points tool holds an immutable original path and one candidate. It maps normalized controls to stage space using the selected layer's current world origin and dimensions. Movement uses the displacement from the beginning of the drag to avoid quantizing untouched coordinates. The box is fixed and each valid edit updates the preview. An invalid drag leaves the most recent valid candidate intact. Use Revert or Cancel to discard the entire draft. The arrow keys use the closest 10000-unit grid displacement to one pixel.

Click selection chooses the closest visible control within nine pixels, preferring the current part on ties. Only the selected anchor exposes handles. The 1, 2 and 3 keys distinguish coincident points. Apply replaces only the shape after scene validation. The change is one history entry. Uncommitted geometry stays out of the controller, autosave and export. Preview keeps Y for its variable watch.

## VS98 Authored opacity

An optional integer opacity on each scene object stores 0 through 100. Omission means 100 and serialization drops that default to preserve earlier opaque scenes. Whole percentages make recipes and keyboard changes reproducible at the cost of finer initial precision. Runtime alpha retains Number precision. Creation and restart seed local alpha from the source. The renderer multiplies the chain before quantization for each shape. Group overlaps can accumulate color. Visibility alone gates picking. The Studio history and project format keep authored percentages independent of live changes. Use matching workspace builds for nondefault opacity.

## VS99 Linear gradients in layer space

The optional gradient contains a horizontal or vertical axis and an end color. The layer color is the start. Both colors are strict six-digit RGB values with a leading hash. Omission preserves solid fills. The engine parses stops once and reuses local geometry across changes to color, transform and opacity. Native rendering computes RGB at local mesh vertices and interpolates over triangles. Software rendering uses the same vertex colors. SVG uses userSpaceOnUse and Canvas uses a gradient under the layer transform. The layer box defines both endpoints even for a path that only partially fills its box. Native vertex rounding and edge coverage can cause small color differences from browser rendering. Multiple stops, radial paint and independent stop opacity remain outside this increment.

## VS100 Editing layer paint

Shift+I edits the second stop of the selected layer, using a horizontal axis and white picker seed when absent. Shift+H toggles orientation. Shift+O removes the optional stop. The original fill remains the start and survives removal. Windows menus and the native picker, inline hex entry and recipes share the validated scene transaction. A cancelled picker leaves history untouched. Runtime scripts and links remain independent of the paint change. The inspector swatch represents the start color only.

## VS101 SVG shape import

Studio uses xml-rs 0.8.29 to translate flat artwork into the existing scene model. The Player and web exports consume ordinary layers with no XML dependency. Windows File > Import SVG and Studio --import-svg append in source order and select the last layer. A single transaction validates all objects and any attached controller before committing. Cancellation or failure leaves history and selection unchanged. The command writes a new file only.

Use a regular UTF-8 .svg file up to 512 KiB. The root accepts the SVG namespace or no namespace, optional version 1.1, width 900, height 540 and viewBox 0 0 900 540. Omitted dimensions use stage coordinates. Direct children may be rect, circle, ellipse or polygon. Use integer geometry within the scene limits. A polygon has 3 to 32 point pairs normalized to the nearest 1/10000 of its bounding box. Fill defaults to black and accepts #RRGGBB. Opacity and fill-opacity are fractions from 0 through 1 multiplied and rounded to whole percent. Each id must be unique in the combined scene and use 1 to 64 ASCII letters, digits or underscores. Missing names use svg1, svg2 and so on by source order. A collision rejects the import.

No styles, strokes, transforms, groups, references, entity escapes, text, paths or gradient definitions are imported in this subset. Vetorim frame SVGs use transforms and are outside the supported input profile. Edit the JSON scene for lossless round trips.

## VS102 Closed SVG paths

VS102 extends the VS101 input profile with a path element containing one closed contour. Its d attribute starts with M x y, continues with explicit L x y or C x1 y1 x2 y2 x y commands and ends with Z or z. Use integer coordinates separated by commas or whitespace. Relative coordinates, implicit repeated commands, open or compound paths and other commands are rejected. Existing knot validation applies, including 3 through 32 distinct anchors.

The local box includes control handles so a large curve can place the origin outside the visible fill. Normalize all points to the nearest ten-thousandth of the corresponding box dimension. Each cubic sets the outgoing handle of its start and the incoming handle of its endpoint. A final segment back to the initial anchor supplies its incoming handle without duplicating it. A bare close adds a straight edge. Studio retains editable knots in JSON, while playback uses the existing flattened contour.

## VS103 Nonpainting display groups

The group shape reuses the layer hierarchy and local transform. It carries a positive editor size and a valid color to preserve the object schema. Neither its box nor its paint clips, draws, intercepts clicks or participates in hitTestObject. It can be empty. A group occupies one of the 512 layer slots. Retaining its Figure in Design keeps layer and selection indices aligned. Mesh generation skips the group, SVG emits only descendants with their world transforms and the web runtime computes group state without allocating a path. Older readers reject the new shape name.

Select a group through Layers or Shift+P from a direct child. The top left of its box is the local origin. Descendants inherit motion, visibility, opacity, input blocking and transforms. Their existing source order controls painting. A child with no click handler routes input to the nearest listening ancestor. A group handler may also bind a key directly. A transparent child is still pickable. Use visible to hide the subtree.

## VS104 Group transactions in Studio

Grouping requires two or more distinct siblings and one free layer slot. The first selection sets the required parent. Marking and focus changes are ephemeral. Enter appends a neutral group with a unique ID and offsets each member relative to the upper left of the union of their authored local boxes. This preserves world positions and paint order, including intervening unselected layers. Grouping and ungrouping change local coordinates. Review scripts that read or assign absolute local x or y values after moving a layer into a different coordinate space. The group box is an initial guide and does not track later edits. Nested hierarchies stay intact. Both operations validate the candidate scene, serialized size and attached controller before recording one history entry. An unattached external script cannot be checked.

Ungrouping adds the local group translation to each immediate child and reconnects them to the former parent. Remove group animation, actions, bindings and gradient and restore full opacity first. A still-referenced group cannot be removed if doing so invalidates the linked script. Empty groups have no children to release. Use Delete for an empty unreferenced group.

## VS105 Authored layer transforms

V01 scenes may initialize local rotation with angle (integer degrees from -3600 to 3600) and scale_x_percent and scale_y_percent (signed integers with magnitudes 10 through 1000). Omitted identity values preserve existing drawings. Both hosts rebuild the VS89 transform from these fields on restart. Runtime writes remain transient and retain VS91 limits. Multiplying minimum and maximum axis magnitudes along each chain bounds its stretch to 0.001 through 1000. Limit accumulated translation amplification to 575 including motion. This conservative check may reject cancelling transforms but leaves headroom under the affine coefficient limits.

Studio uses a world bounding box for focus. Editing a child across a transformed parent boundary, moving that child in stage coordinates or extracting it as a component requires resetting ancestor transforms first. Point and motion target editing need translation-only coordinates. Ungrouping requires identity local transforms. These restrictions avoid rounding away geometry during edits.

## VS106 Interactive local transforms

Shift+F in Design opens a modal three-handle control. The control stays inside the stage near the layer origin regardless of the size or reflection of its ancestors. The pivot remains the real local origin. Screen-space mouse deltas edit local values. The upper handle measures the signed angular displacement from the initial press up to half a turn per gesture. Right and lower handles map horizontal and vertical pixels to percentage points. Keyboard commands also work on offstage layers.

A separate engine previews candidate values and descendants using VS105 validation. A rejected sample leaves the last valid preview intact. This trades additional work on pointer moves for matching playback and export validation. Enter commits a single history entry for changed values. Escape drops the preview. Recovery protects the committed document only.

## VS107 Static vector lettering

A shape object with a text string retains a single editable line in source and compiled data. The core Lettering type accepts 1 to 48 characters from A through Z, digits, spaces and . , ! ? : + - / with at least one visible glyph. The built-in display alphabet occupies five columns by seven rows plus one inter-glyph column. Bounding dimensions scale it independently on both axes. This deliberately limited alphabet avoids reliance on system fonts. Script String values are unchanged. Dynamic text and font selection are separate work.

Each horizontal run contributes four samples to the existing 32768-sample path budget. Normalized runs drive native picking, triangle meshes, software rendering, SVG path subpaths and exported Canvas rectangles. The exporter includes numeric geometry indexed by layer only for text layers. Gaps pass clicks through. Object overlap still uses bounds per VS91.

## VS108 Studio lettering editor

Windows Shape menu commands and portable recipe commands share a transaction. The native dialog returns text or cancellation. Studio checks the VS107 alphabet, scene budget, controller links and serialized size before changing the document. A new label uses a unique textN ID and a centered box with square cells. Editing retains the existing box so other layers and interactions stay aligned. Different string lengths stretch the glyphs to fit. Resize the box to restore square cells. Selection uses painted strokes or the Layers panel. Uppercase input is explicit. Recipes use a double-quoted literal with no escapes and preserve interior spaces.

## VS109 Opacity keyframes on motion tracks

Each motion may store 1 to 32 opacity_keys as ordered [cycle thousandth, percentage] pairs. Positions increase strictly from 1 through 999. Values are 0 through 100. Omit the field to preserve legacy behavior. The implicit endpoints [0,100] and [1000,100] make the loop continuous. Keys share the layer clock and remain independent of position stops, weights and easing. Period edits stretch both tracks together. Linear interpolation uses integer time products before the final division. At the maximum period of 3600000 ms all products remain exactly representable in JavaScript. A short period may skip fractional-millisecond keys.

At draw time multiply local base alpha by the sampled factor before inheriting parent alpha. Only the final product is quantized. Input and Script alpha readback keep VS88 semantics. A track reset pauses the clock at zero. Only scene restart restores every authored base. Use a zero position delta for a stationary fade.

## VS110 Studio opacity curve editor

Shift+A in Design opens a draft on the selected layer. The graph spans stage x coordinates 50 to 850 for one cycle and y coordinates 500 to 300 for zero through full strength. Fixed endpoints close the curve. Mouse movement resolves the nearest displayed step. Tab and arrows give access to adjacent keys that share screen pixels. An invalid move keeps the last valid state. The editor previews the selected layer clock in isolation via Engine::seek_track. Other layers stay at their initial poses and no script events run. Preview rounds to the nearest millisecond within the period. Dense keys can share a preview time.

Applying keys to a static layer creates a stationary two-second autoplay motion. Deleting all keys preserves an existing motion, including its timing and position controls. Cancel and an empty first edit leave a static layer unchanged. Enter validates controller links and saves a single history transaction. Recovery protects committed data. Recipes share the same validation.

## VS111 Local rotation keyframes

Motion accepts an optional rotation_keys list of 1 to 32 pairs. Strictly increasing integer positions from 1 to 999 measure thousandths of a cycle. The second integer is a clockwise angular offset from -3600 to 3600 degrees. Interpolate signed degrees linearly between keys and implicit zero offsets at both loop boundaries. A 720 degree offset represents two complete turns. The transition to -90 then runs 810 degrees in the opposite direction. Unlike a shortest-arc tween this preserves the author's turn count.

The same sampler handles VS109 opacity and rotation. For validated bounds, products stay integral and exactly representable before division. The world transform combines the base modulo 360 with the offset before rotation to retain small animations on very large Script bases. Script readback keeps its original unwrapped value. Position, opacity and rotation share the motion clock but have separate keys. Rendering, SVG, picking and child positions consume the resulting world matrix.

## VS112 Studio rotation curve editing

Shift+R in Design opens the property graph for signed offsets. It shares VS110 sampling, history, capacity checks, pointer handling and controller validation with opacity. Time uses the same horizontal scale. The horizontal center line at y=400 represents zero. Each vertical pixel changes the angle by 36 degrees across the ten-turn range in either direction. Keyboard changes preserve precision between pixels. Tab cycles keys even when they overlap on screen. Page Up and Page Down change the selected offset by 90 degrees. A new static track starts with the VS110 stationary cycle. Assigning either property preserves the other and all motion settings.

## VS113 Path shape tweens

Motion may contain shape_target, the knot rows of a second closed path. The source must be a path with the same knot count. Index order defines correspondence. Authors choose the start knot and winding. For each of 65 poses, blend corresponding anchors and both absolute control points linearly on the local 10000-unit grid, rounding halves upward. Apply the existing closed path validation at each sampled pose. Reject the entire scene on a bad pose. This guarantee covers only the discrete geometry that is actually displayed. Count every sampled contour toward the existing 32768-sample scene budget, counting the source once.

The layer clock drives a linear round trip regardless of position easing. The nearest of 64 steps reaches the target halfway through the cycle. Short cycles may skip steps and long cycles may show visible stepping. Source and compiled scenes retain the endpoints. The native engine caches validated paths. Web export includes their normalized contours and builds Canvas paths at load time. The extra memory and export size avoid independent curve evaluation in JavaScript. Rendering, inverse picking and SVG use the selected pose. Overlap tests retain their existing box semantics.

## VS114 Studio shape target authoring

Shift+Z edits the destination contour at the layer's design pose. Y edits the source. Both display handles through the full design matrix and inverse-map stage deltas into the local knot grid, superseding the VS105 point editing restriction. Motion target and reparenting restrictions remain unchanged. Rotation and reflection therefore affect the direction of a drag. Very large scales may need a longer drag to move by one local grid unit. The renderer clips guide work to visible steps.

A new target starts from the source and creates a stationary two-second motion only on a changed commit. Removal preserves the motion clock, position and other curves. Apply validates controller links, all 65 poses and scene size before one undo entry. A rejected change leaves the draft open. Esc cancels. Recipe changes validate each point independently.

## VS115 Local track overview

Studio opens a read-only design panel with Shift+X. Its separate engine samples one local clock without running the controller, advancing other layers or modifying the undo stack. Four rows show weighted position destinations including the closing leg in the denominator, opacity and rotation key times, and the shape target at half cycle. A stationary motion without waypoints shows no position keys. Markers use the same normalized width and may overlap at high density. The playhead clamps to the final whole millisecond before the loop. Display figures are temporary and never serialized. Player and web semantics are unchanged.

## VS116 Track key navigation

Studio derives the panel markers and keyboard stops from the same rational times. The time list includes zero, weighted destinations, local property keys and the shape midpoint. Round half up in milliseconds and clamp to the last available sample before the cycle restarts. Merge coincident times across tracks. The design inspector alone uses this ordering. The scene, Player and web formats are unchanged.

## VS117 Group playback in Vetorim Script

V07 adds playTree(), pauseTree() and resetTree() with group validation during scene linking, including alternate branches and loaded bytecode. Lowercase playtree, pausetree and resettree are dedicated bytecode instructions. Older readers reject them. The VM delegates transport to the host. After hierarchy validation the engine and web player index motion tracks by all enclosing groups, including a moving root itself. Each command visits only its group members and retains their independent periods. Empty groups are valid and have no effect. This provides local playback for copied component hierarchies without linking external files or introducing shared timelines. Ordinary MovieClip operations remain local to one track.

## VS118 One-shot scene frame handlers

V07 stores an optional positive at_frame on a program, mutually exclusive with every_ms. Both are timed listeners, excluded from click dispatch and key bindings. Validation caps the scene at eight total and frame numbers at 180000. Existing scenes omit the field. A frame corresponds to 20 ms elapsed. The engine and JavaScript dispatch in object order after moving the tracks. After 250 periodic ticks in a single advance, jump only to remaining one-shot boundaries within that advance. This costs at most eight extra iterations and preserves each crossing time. Restart reconstructs scene time without an additional fired flag. This is a scene clock independent of per-layer playback.

## VS119 Named frame inspection

An optional frame_label string identifies an at_frame program. Validation rejects duplicate labels across the scene, labels on ordinary listeners and malformed identifiers. The engine exposes labeled absolute times in paint order. Studio sorts by time with a separate stop per label in drawing order and wraps navigation in both directions before the deadline. A jump uses the existing restart and advance semantics including the catch-up cap. Page Up and Page Down keep their design behavior. Dedicated menu actions avoid layer edits outside preview. Both exports preserve labels. No new runtime branch is required.

## VS120 Named scene groups

V06 keeps a single drawing and a shared controller. The linker records ordered SceneGroup fields in optional compiled scene_groups metadata. Each must name a distinct top-level group. Source compilation rejects this metadata so inactive layers cannot change design indices. ActivateScene targets a declared group. Native and web playback cache ownership from the parent chain and gate effective visibility, input and track advancement. Activation preserves local flags, transforms and clocks. Restart selects the first declaration. Shared layers, timers, cues and variables remain global. This model keeps all scenes resident and preserves source paint order.

## VS121 Scripted vector labels

Keep the V06 drawing immutable. Label bindings require text shapes even if unused. The bytecode Label operation indexes a validated literal pool. Linking and playback validate both branches and include distinct target and replacement pairs in the geometry budget. The engine substitutes lettering through the shared shape resolver for rendering and hit testing. Web export stores reusable normalized spans per literal and rebuilds the target path on assignment. Restart restores original shapes. This bounds geometry without requiring a font or allowing arbitrary runtime strings.

## VS122 Reusable CheckBox controls

CheckBox binds a static button shape to a distinct passive mark using bindMark. The linker verifies that the mark is a later direct child and a leaf. The compiler maps checked conditions and writes to local mark visibility. Click handlers control state transitions, including through currentTarget. A checked initial state follows the V06 default for all visible shapes. This representation reuses event routing, restart and enabled state across hosts without adding another runtime state variable or changing the file format.

## VS123 RadioButton groups

The controller uses a self-referencing initial button to name each group. The linker records ordered mark IDs in optional compiled radio_groups metadata with the default first. The scene validator requires disjoint static controls with distinct passive children and rejects direct visibility writes to their marks. SelectChoice updates a whole group before refreshing inherited visibility. Reads use local visibility for consistency with CheckBox. Restart selects the first mark in each group. Source drawings keep all marks editable. Existing V06 scenes omit empty groups.

## VS124 ComboBox selection

Each typed ComboBox pairs a passive child caption with a child list group. The linker verifies ownership and requires both children to paint after the header. It records only the list IDs in optional compiled combo_lists. Both runtimes hide these groups on initialization and restart. Expanded reads and writes use local visibility. A choose call compiles to a validated constant Label assignment followed by hiding the list. Existing visibility inheritance suppresses hit testing and key activation on collapsed rows. V06 preserves authored paint order and permits independently open lists. The controller owns option values and application state.

## VS125 Horizontal sliders

V06 records optional pairs of static track and passive thumb IDs. Validation reserves thumb placement for Slider operations. ReadSlider targets a checked integer destination and SetSlider accepts 0 through 100. Pointer coordinates are mapped back to track space, centered on the thumb and rounded to a percentage of travel. Both hosts update the thumb before dispatching the click program. Native input follows the captured track until release. Web pointer events suppress the subsequent duplicate click. Programmatic writes never dispatch another handler. Restart clears capture, values and offsets.

## VS126 Single-line TextInput

TextInput binds a static rectangle to a passive child caption. Optional compiled text_inputs pairs route focus and Event.SUBMIT. A focused field consumes stage keys, stores up to 12 uppercase ASCII letters, digits or spaces, and supplies a String through ReadInput. Enter dispatches the program after focus release. The web exporter supplies normalized vector glyphs from the native font. The scene budget reserves worst-case drawing samples for twelve glyphs and one focus marker. Empty and focus markers remain separate from the input data. This small keyboard subset keeps V06 deterministic without a system font.

## VS127 Editable Image groups

Studio reads up to 12,342 bytes of 24-bit BMP and normalizes BGR, row padding and vertical orientation. It fits integer cells inside a centered 252-pixel square and coalesces adjacent equal colors horizontally. A single history entry owns the generated group and runs. The linker checks Image structure and leaves the existing scene, input routing, bytecode and V06 renderer unchanged. The trade-off is a shared 512-object limit and possible edge sampling artifacts on transformed rectangles. This path targets small opaque icons.

## VS128 Embedded Audio cues

The optional pcm8 array belongs to a display object and travels with copies, renames and exports. A static group can serve as an invisible sound source. Studio imports canonical 8 kHz mono unsigned 8-bit WAVE files. One second per cue and four seconds per scene cap JSON growth. Audio annotations are checked at link time and start/stop targets are validated again when loading compiled scenes. The VM emits host calls. The engine holds only the last command until drained. The Windows host constructs an in-memory WAVE, retains the allocation through asynchronous playback and stops before replacement or drop. V06 sends equivalent samples to a single Web Audio channel during drawing. Blocking and headless hosts can discard commands without affecting script state. There is no mixer or audio clock in the simulation. One-shot cues can finish during pause.

## VS129 Video frame sequences

An optional video_frame_ms field makes a group a looping, initially stopped video. Studio imports equal-sized BMP frames in argument order. It validates the complete scene before exclusive creation. Frames use the Image rectangle representation. Keeping the 512-object limit bounds data and makes this suitable for small icons. The compiler links Video controls separately from motion tracks. The VM forwards play, pause and reset to the host. Native and V06 hosts keep a local time modulo the clip period and mask other frame groups before inheriting visibility. The active frame changes at the exact boundary. Reset stops at zero. Inactive scenes freeze the video clock. These silent sequences require no codec or external files.

## VS130 Workflow acceptance

The [workflow guide](workflows.md) connects drawing and controller pairs to the same standalone and V06 exports. Run python -B tests/workflows.py for a fresh offline build and replay comparison in a temporary directory. The test uses the explicit source inventory and verifies input preservation. It complements Studio preview tests and Windows pixel sampling. No language or serialization changes are introduced by this check. Node simulates the browser host. VS67 tracks real-browser evidence independently.

## VS131 Ubuntu host verification

A Windows launcher streams the allowlisted source archive through an existing, host-verified SSH connection. The guest runs the native contract in a fresh private directory. The launcher validates the report against the local input fingerprint and replay inventory. Test results remain independent from optional Codex CLI commentary. The CLI operates in a separate empty working directory with a read-only sandbox. No application runtime dependency or new scene field is introduced. See [Ubuntu host instructions](platforms.md#ubuntu-vm-from-windows).

## VS138 Controls input replay

The portable check runs the same 21 mixed input assertions against a freshly generated starter, the saved program and its bundled launcher. It checks global pause isolation separately from script-controlled track pauses. This kit-only scenario leaves the native replay contract unchanged. It checks Player behavior below the window event layer.

## VS137 Portable kit handoff

The read-only Windows panel resolves one explicit approved kit marker in the development summary. It accepts legacy preview names and numbered VS directories with a 32-digit lowercase hexadecimal suffix. The suffix distinguishes builds and does not authenticate their contents. The panel never selects a newer directory by timestamp. The [Mac Controls checklist](author-kit-macos.md#visible-native-input) records visible input separately from offscreen and hidden window checks.

## VS132 Parallel native checks

An optional Apple Silicon SSH target shares the in-memory source snapshot with Ubuntu. Independent sessions verify each native host triple and fingerprint. Verified reports persist independently. The dashboard reports success only when every requested test host passes. Optional Codex analysis remains isolated on Ubuntu.
