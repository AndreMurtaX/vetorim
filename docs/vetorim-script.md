# Vetorim Script | Language and Studio preview

See [five current workflows](workflows.md) for runnable examples through VS129. Version headings identify when each feature was introduced.

## VS99 local gradients

[Prism](../examples/prism.json) uses `"color":"#0028F0"` and `"gradient":{"axis":"horizontal","end":"#A028F0"}` on the tile. The first stop is at the left edge of the local box and the last at the right. Use `vertical` for top to bottom. Both stops use the layer opacity. Omit gradient for solid color. The [controller](../examples/prism.vts) rotates the local coordinates with the object. A quarter turn puts the last stop at the bottom. See [input checks](../examples/prism.replay) and [color checks](../examples/prism-pixels.replay).

## VS98 layer opacity

In [Glass](../examples/glass.json), pane starts at 60% and glint at 50%. Their local alpha values are 0.6 and 0.5. The renderer multiplies them for a glint opacity of 30%. The [controller](../examples/glass.vts) reads both before hiding the pair with zero alpha. A second click on the pane still counts. Use R to restart. See the [behavior replay](../examples/glass.replay) and [color samples](../examples/glass-pixels.replay).

## The designer and the programmer

A designer owns [Flight's visual scene](../examples/flight.json). Open it in Studio and change the drawing, palette, hierarchy or tracks. Keep the instance IDs used in the [controller](../examples/flight.vts). A programmer can change the controller in a text editor without rewriting the scene. The class is inspired by ActionScript 3.0. It has its own grammar, bytecode and standard API. It cannot import AS3, SWF or Flash libraries.

Run from a workspace build with target/debug on PATH. Pick a new export name on each build.

```text
vetorim-studio examples/flight.json --script examples/flight.vts
vetorim-cli check examples/flight.json --script examples/flight.vts
vetorim-cli build examples/flight.json --script examples/flight.vts target/flight.vplay
vetorim-player --replay target/flight.vplay examples/flight.replay
vetorim-player target/flight.vplay
```

Click the envelope or basket to pause that track. Click the sun to bring both parts home and start them again. To experiment, change envelope.toggle() to basket.reverse() in the first handler, rebuild and click the envelope. The basket now reverses. The original replay describes the original behavior.

## Preview a controller in Studio

Launch with the two paths above. The VTS status prefix indicates a controller snapshot. Space enters preview. Click the sun or the balloon and use F to pause, N to step or R to restart. Space returns to editing. Select an animated object and press Shift+B to inspect a destination with the same linked controller. E exports compiled behavior. S saves only the visual JSON. Saving never modifies the script file.

On Windows, open the JSON via File → Open source... and use File → Attach or replace controller... to select a .vts file. Finish any drag or pending tool and leave preview first. Try switching from flight.vts to clearance.vts without reopening flight.json. Cancel or choose an incompatible script to retain the previous binding. File → Detach controller clears the session binding. Neither command changes the drawing or its undo history.

Studio reads the script on attachment, on launch with --script and on explicit reload. Save the script in your text editor, then press F5 from design or preview mode. On Windows use Playback → Reload controller and play. A successful reload starts at zero with the current drawing, including unsaved visual edits. The previous run and its variables are discarded. On failure the status shows a diagnostic and the old snapshot remains in use. Space and E use that accepted snapshot. They never reread the script automatically. Fix the file and retry F5. Use a regular file at the same path. Opening another document or starting a new project clears the attachment. Use `vetorim-studio --recover scene.json --script behavior.vts` to supply the controller again during recovery. The script is absent from undo, redo and recovery data.

In a linked session, A adds a track without an inline toggle. Define click actions in the controller. A visual rename or deletion may invalidate the next preview and export. Undo the edit or update references in the external script and press F5. Preview errors leave the drawing editable. In this version the visual document must validate by itself before Studio can edit it. Use bindKey in the script for keyboard shortcuts. Use the CLI for drawings with preassigned keys, collection goals or deadlines that require the external program for validation.

## Scores and lives in Airmail

Launch `vetorim-studio examples/flight.json --script examples/airmail.vts` with VS24 or newer. Press Space to see lives and points in the preview status. The sun earns 25 points. The balloon costs 10 points and one life while lives remain. At zero lives the next sun click pauses both tracks. Click the basket to set lives to three, clear points and resume. R restores the original scene. The script fields are independent of the built-in collection score.

Build the [controller](../examples/airmail.vts) with `vetorim-cli build examples/flight.json --script examples/airmail.vts target/airmail.vplay`. Run `vetorim-player --replay target/airmail.vplay examples/airmail.replay` for [16 checks](../examples/airmail.replay). Export with `vetorim-cli web target/airmail.vplay target/airmail-site`. Use fresh output paths. P27 predates these new instructions.

## Share one handler between objects

With a VS25 compiler run `vetorim-studio examples/flight.json --script examples/dispatch.vts`. Press Space. Click the balloon panel or press Right to toggle the envelope. Click the small badge or press Left to toggle the basket. The badge belongs to the basket and has no listener of its own. The sun resets the motion and moves left. Press R to restore the whole scene.

The [Dispatch controller](../examples/dispatch.vts) registers both MovieClips with one method.

```actionscript
private function toggleTrack(event:MouseEvent):void {
    event.currentTarget.toggle();
    clicks++;
}
```

Use the actual parameter name, for example `e.currentTarget` for `e:MouseEvent`. It denotes the object whose listener runs. An arrow uses the object with the key binding. The compiler checks every registration, including both sides of a conditional. A Sprite cannot share a method that calls toggle, even if a guard would skip the call. Visibility, moveBy and hitTestObject work on both types. A lone `event.currentTarget.collect();` collects the listener owner. The parameter itself cannot be assigned. There is no event.target or pointer coordinate API yet.

Run `vetorim-cli build examples/flight.json --script examples/dispatch.vts target/dispatch.vplay` and `vetorim-player --replay target/dispatch.vplay examples/dispatch.replay` for [15 checks](../examples/dispatch.replay). The P28 kit predates this source syntax.

## Explicit controller references

With the VS22 compiler, `this` names the current controller. Both `sun.addEventListener(MouseEvent.CLICK, this.returnHome);` and `this.sun.addEventListener(MouseEvent.CLICK, returnHome);` register the same method. In a handler, `this.ship.hitTestObject(this.goal)` resolves the two scene fields at compile time. The qualification is optional on each member separately. The compiler still requires the same field on both sides of a negation assignment. There is no general object expression, dynamic property lookup or implicit event target. Keep declarations and built-in constants unqualified. The P27 kit uses the older compiler, so omit the prefix when editing in that kit.

## Lexical and syntactic contract

UTF-8, at most 65,536 bytes including an optional initial BOM. Case matters. ASCII whitespace, line comments and block comments separate tokens. A // comment ends at CR, LF or EOF. Scan the longest alphanumeric or underscore word. An identifier matches [A-Za-z_][A-Za-z_0-9]{0,63}. Reserve public, private, class, var, function, void, MouseEvent, Sprite, MovieClip, this, if, else, return, true, false, null and new. Numeric-leading or reserved scene IDs may remain decorative. Rename them before binding. Syntax diagnostics use one-based lines and columns, counting CRLF, CR and LF as one break each from VS32.

In VS51, write `/* movement in cells */` between tokens or across lines. The first `*/` closes the comment. Blocks do not nest. A comment separates tokens, so `pub/**/lic` is invalid. The compiler reports an unterminated block at its opening slash. Comments count toward the 65,536-byte source limit. They add no instructions. Use `//` for a single line. P41 and P40 predate block comments.

In the grammar, braces outside quotes mean repetition. A plus means one or more. All punctuation in quotes is required.

```ebnf
controller  = { dataClass } "public" "class" id "{" { field } constructor (helper | handler)+ "}" EOF
dataClass   = "class" id [ "extends" id ] "{" { dataField } { dataMethod } "}"
dataMethod  = "public" "function" id "(" ")" ":" "void" "{" dataUpdate+ "}"
ownField    = "this" "." id
dataUpdate  = ownField ("++" | "--" | ("=" | "+=" | "-=") (sum | ownField)) ";"
            | ownField ("=" | "+=" | "-=" | "*=" | "/=") (numberSum | ownField) ";"
methodCall  = [ "this" "." ] id "." id "(" ")" ";"
dataField   = "public" "var" id ":" ( "int" "=" sum | "Number" "=" numberSum ) ";"
field       = "private" "var" id ":" id "=" "new" id "(" ")" ";"
            | "private" "var" id ":" "Array" "<" "int" ">" "=" ( "[" [ sum { "," sum } ] "]" | bounded ) ";"
            | "private" "var" id ":" "Array" "<" "Number" ">" "=" ( "[" [ numberSum { "," numberSum } ] "]" | bounded ) ";"
            | "public" "var" id ":" ("Sprite" | "MovieClip" | "Button") ";"
            | "private" "var" id ":" "Boolean" "=" fixedBool ";"
            | "private" ("var" | "const") id ":" "String" "=" ( quoted | member ) ";"
            | "private" "const" id ":" "Boolean" "=" literal ";"
            | ("private" | "public") "var" id ":" "int" "=" fixed ";"
            | "private" "const" id ":" "int" "=" sum ";"
            | "private" "const" id ":" "Number" "=" numberSum ";"
            | "private" "var" id ":" "Number" "=" numberSum ";"
bounded     = "Array" "." "withCapacity" "(" sum ")"
liveLength  = member "." "length"
numberField = member [ "[" ( index | intConstant | intField ) "]" ]
numberValue = liveTerm { ("+" | "-") liveTerm }
liveTerm    = liveAtom { ("*" | "/") liveAtom }
liveAtom    = [ "+" | "-" ] ( index [ "." digit+ ] | member | numberField | liveMath | "(" numberValue ")" )
liveMath    = "Math" "." ( "abs" "(" numberValue ")" | ("min" | "max") "(" numberValue "," numberValue ")" )
liveConvert = "Math" "." ("floor" | "ceil" | "round") "(" numberValue ")"
numberSum   = numberTerm { ("+" | "-") numberTerm }
numberTerm  = numberAtom { ("*" | "/") numberAtom }
numberAtom  = [ "+" | "-" ] ( index [ "." digit+ ] | member | constMath | "(" numberSum ")" )
constMath   = "Math" "." ( "abs" "(" numberSum ")" | ("min" | "max") "(" numberSum "," numberSum ")" )
conversion  = "Math" "." ("floor" | "ceil" | "round") "(" numberSum ")"
sum         = product { ("+" | "-") product }
product     = atom { "*" atom }
atom        = fixed | "(" sum ")"
fixed       = integer | [ "-" ] ( intConstant | member "." ( "length" | "capacity" ) | conversion )
intConstant = member
intRef      = member [ "[" ( index | intConstant ) "]" ]
index       = "0" | nonzero { digit }
intOperand  = fixed | intRef | liveLength
updateRef   = intRef | member "[" intField "]"
intField    = member
updateValue = fixed | updateRef | liveLength
integer     = [ "-" ] ("0" | nonzero { digit })
nonzero     = "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9"
digit       = "0" | nonzero
literal     = "true" | "false"
fixedBool   = literal | member
constructor = "public" "function" id "(" ")" "{" (listener | shortcut)+ "}"
member      = [ "this" "." ] id [ "." dataFieldName ]
dataFieldName = id
shortcut    = member "." "bindKey" "(" "Keyboard" "." ("LEFT" | "UP" | "RIGHT" | "DOWN") ")" ";"
listener    = member "." "addEventListener" "(" registration ")" ";"
registration = "MouseEvent" "." "CLICK" "," member
             | "Event" "." "ENTER_FRAME" "," member
             | "TimerEvent" "." "TIMER" "," member "," sum
helper      = "private" "function" id "(" [ formal { "," formal } ] ")" ":"
              ( "void" "{" action+ "}" | numericType "{" "return" argument ";" "}" )
numericType = "int" | "Number"
formal      = id ":" numericType
argument    = updateValue | liveConvert | numberValue
invoke      = member "(" [ argument { "," argument } ] ")"
handler     = "private" "function" id "(" id ":" ("MouseEvent" | "Event" | "TimerEvent") ")" ":" "void" "{" ({ exitGuard } statement+ | conditional) "}"
exitGuard   = "if" "(" predicate ")" "{" "return" ";" "}"
receiver    = member | parameter "." "currentTarget"
parameter   = id
conditional = "if" "(" predicate ")" "{" statement+ "}" [ "else" "{" statement+ "}" ]
predicate   = conjunction { "||" conjunction }
conjunction = comparison { "&&" comparison }
numberRef   = member [ "[" ( index | intConstant ) "]" ]
textValue   = quoted | member
comparison  = member ("==" | "===" | "!=" | "!==") textValue
            | numberRef ("==" | "===" | "!=" | "!==" | "<" | "<=" | ">" | ">=") ( numberRef | numberSum )
            | unary [ ("==" | "===" | "!=" | "!==") fixedBool ]
            | ( intRef | liveLength ) ("==" | "===" | "!=" | "!==" | "<" | "<=" | ">" | ">=") intOperand
unary       = "!" unary | "(" predicate ")" | receiver "." ("playing" | "visible" | "enabled") | member
            | receiver "." "hitTestObject" "(" receiver ")"
loop        = "for" "(" "var" id ":" "int" "=" "0" ";" id "<" intOperand ";" id "++" ")" "{" statement+ "}"
statement   = action | invoke ";" | ( member | "var" id ":" numericType ) "=" invoke ";"
arrayMethod = member "." "reverse" "(" ")" ";"
            | member "." ("pop" | "clear") "(" ")" ";"
            | member "." ("fill" | "push") "(" ( updateValue | numberValue ) ")" ";"
action      = call | assignment | updateRef ("++" | "--" | ("=" | "+=" | "-=") updateValue) ";"
            | arrayMethod | local | loop | methodCall
local       = "var" id ":" "int" "=" (updateValue | liveConvert | popResult) ";"
            | "var" id ":" "Number" "=" (numberValue | popResult | displayNumber) ";"
popResult   = member "." "pop" "(" ")"
assignment  = member ("=" | "+=") textValue ";"
            | intRef "=" member "." "length" ";"
            | member "=" member "." "pop" "(" ")" ";"
            | member "=" (fixedBool | "!" member) ";"
            | numberField ("=" | "+=" | "-=" | "*=" | "/=") numberValue ";"
            | intRef "=" liveConvert ";"
            | receiver "." "enabled" "=" (fixedBool | "!" receiver "." "enabled") ";"
            | receiver "." "visible" "=" (fixedBool | "!" receiver "." "visible" | threshold) ";"
            | member "=" displayNumber ";"
            | displayNumber ("=" | "+=" | "-=" | "*=" | "/=") numberValue ";"
displayNumber = receiver "." ("x" | "y" | "alpha" | "rotation" | "scaleX" | "scaleY")
threshold   = intRef ("==" | "===" | "!=" | "!==" | "<" | "<=" | ">" | ">=") fixed
call        = receiver "." operation "(" ")" ";"
            | receiver "." "moveBy" "(" axis "," axis ")" ";"
axis        = sum | updateRef | liveConvert
operation   = "play" | "pause" | "toggle" | "reset" | "reverse" | "collect"
```

## VS93 | Inherited instance methods

In [FlightCrew](../examples/flight-crew.vts), Rocket inherits step from Mover. Right calls `this.leader.step();` and then `leader.accelerate();`. Left calls `partner.step();`. Both instances start at speed 1.5. Only the leader accelerates. See [20 replay checks](../examples/flight-crew.replay).

Declare fields first. A public method takes no arguments and returns void. Write explicit receivers such as `this.distance += this.speed;`. Each update runs in order. For int use ++, --, =, += or -=. For Number use =, +=, -=, *= or /=. A right-hand side is a constant expression or one matching field of this. Methods cannot call other methods, access controller state, override names, branch or return values. Up to 32 methods including inherited ones are allowed per class. Each body has 1 to 16 updates. Calls expand into the caller's existing 16-instruction budget.

## VS92 | Typed class instances and field inheritance

In [TwinDrift](../examples/twin-drift.vts), Motion declares distance and steps. Drift extends Motion with speed. Declare `private var east:Drift = new Drift();` and a separate west instance. In an event handler, `east.distance += this.east.speed;` changes only the east instance. Press Right twice and Left once. The sun moves three pixels. The basket has its own initial speed and moves 1.25 pixels to the left before display rounding. See [23 replay checks](../examples/twin-drift.replay).

Place data classes before the public controller. A class can extend one earlier data class. Use public int and Number fields with constant initializers. Each class needs at least one own or inherited field. Field names must be unique across the inheritance chain. Use the exact declared class in a zero-argument new expression. Instances are private controller fields initialized at startup and restored on restart. Each instance consumes one private slot per field, including inherited fields, from the shared budgets of 32 ints and 32 Numbers. Read and update individual fields. In VS92, whole-object assignment, methods on data classes, dynamic allocation, nested objects, arrays of instances and multidimensional arrays remain unsupported.

## VS91 | Rotation and scale

In [Pivot](../examples/pivot.vts), press Right to turn the balloon and stretch its local horizontal axis. Click the basket or press Left to reflect it. Press Up to test overlap with the sun. Read `var angle:Number = envelope.rotation;` and write `envelope.rotation += 90;`, `envelope.scaleX = 1.5;` or `basket.scaleY *= -1;`. As with alpha, a read fills a scalar Number field or local. Use a separate statement for arithmetic on a read. See [22 behavior checks](../examples/pivot.replay) and [six color checks](../examples/pivot-pixels.replay).

In [Rotor](../examples/rotor.vts), motion rotation keys add a signed offset to the local base before drawing and picking. Script reads and updates the base in degrees. Pause freezes the offset. Reset clears the offset and stops that clock.

Local scales default to 1 and rotation to 0. Scene fields scale_x_percent, scale_y_percent and angle override these defaults. For example, a stored -50 percent reads as -0.5 in Script. Scale about the local origin, then rotate clockwise in degrees, then translate. Rotation readback keeps the assigned degrees, including full turns. Each scale accepts -1024 through 1024 inclusive. An invalid update leaves its destination unchanged. Zero collapses the subtree. Restart restores authored values. The parent transforms child translations. A click tests the original contour after inverse mapping. hitTestObject compares axis-aligned world bounds and can count empty corners. See [architecture](architecture.md) for VS89 numerical limits and VS90 rendering details.

## VS88 | Display alpha

In [Fade](../examples/fade.vts), Right subtracts 0.5 from the sun's opacity. Left restores it. Write `basket.alpha = 0.5;` and read `var amount:Number = basket.alpha;`. Each object starts at its authored opacity divided by 100, defaulting to 1. Compound updates support the same Number operators as x and y. Finite results clamp to [0, 1]. Missing operands or nonfinite results leave alpha unchanged. Restart restores each authored value.

Readback is local. In [Pulse](../examples/pulse.vts), motion opacity keys modulate rendered alpha without changing the value read by Script. Pausing freezes the multiplier. Reset stops that track at full strength while retaining the script base. A half-transparent parent and half-transparent child yield a child opacity of 0.25 before rounding to 64/255. Each shape is composited separately in draw order. Transparent objects keep their visibility and click behavior. Set visible to false to hide the object and suppress picking. See the [14 behavior checks](../examples/fade.replay) and [eight color checks](../examples/fade-pixels.replay).

## VS87 | Fractional display coordinates

In [LocalPosition](../examples/local-position.vts), each frame adds 0.25 to the sun's x and subtracts 0.5 from y. Read a coordinate directly into a scalar Number field or local, for example `var start:Number = event.currentTarget.x;`. Use the scalar in further arithmetic. Write `basket.y = start + 2.5;` or compound updates on a bound display object. See the [19 replay checks](../examples/local-position.replay).

Coordinates include the local motion sample and script offset, excluding parent movement. Assignment sets the offset relative to the current sample, so motion continues. Each offset stays within ±10000 pixels. Missing operands and nonfinite results skip that update. Integer moveBy preserves existing fractions. Display and picking round each offset to the nearest pixel with ties toward positive infinity before composing parents. Restart clears offsets. Use the current runtime to load the new instructions.

## VS86 | Bounded for loops

Use [PathSum](../examples/path-sum.vts) on Flight. Right sums and increments fixed offsets. Up records a fractional lift. Left removes the recorded lifts. See the [19 checks](../examples/path-sum.replay).

```actionscript
for (var i:int = 0; i < offsets.length; i++) {
    dx += offsets[i];
}
```

Use the same cursor in all three clauses. It is read-only and local to the loop. The limit is one int operand, evaluated once before iteration. A constant must be in 0 through 32. A negative live limit or one above 32 skips the body. Zero runs no iterations. Changing an array length during the loop does not alter the count. Element accesses still check the current length. Use a nonempty body without nested loops, break, continue or returns. A handler loop can call helpers. A helper cannot call another helper. The header uses a private int slot and one instruction. Its body counts once toward the 16-instruction budget, including helper expansion.

## VS85 | Numeric parameters and return values

[ScaledSteps](../examples/scaled-steps.vts) passes a sampled Number and a scale factor to a function, rounds its result and calls a void helper. Press Right twice and Left to reset the cursor. See the [19 replay checks](../examples/scaled-steps.replay).

```actionscript
private function scale(value:Number, factor:Number):Number {
    return value * factor;
}
```

In an event handler, use `var distance:Number = scale(steps[cursor], 2);`. Declare functions before their callers. Pass int or Number arguments by value. An int argument accepts a single int operand, including indexed reads, or an explicit Number conversion. Number arguments accept Number expressions. A void helper runs actions. A value function consists of one return statement. Assign its result directly to a matching scalar field or local. Use a separate statement for each call. Calls inside helpers, recursion, chaining and discarded return values are unsupported.

Each parameter uses a private slot and two instructions at each call to reset and copy the argument. A missing live argument element leaves its parameter at zero and the function still runs. A failed read in a return expression skips the destination write. A value return costs one instruction. A local declaration adds its own reset. The complete event after expansion must fit 16 instructions.

## VS84 | Numeric block-local variables

In [LocalSteps](../examples/local-steps.vts), Right reads the next pair of offsets into `var dx:int = offsets[index];` and `var dy:Number = heights[index] * 2;`. A helper has its own dx. Left rewinds the index. The third Right in a fresh run encounters missing elements and leaves the envelope in place. See the [20 replay checks](../examples/local-steps.replay).

Declare an int or Number in a helper, handler action sequence or conditional branch. Use the name without this only after the initializer and within the same block. Do not reuse a field, class, method, event parameter, Math or earlier local name in the same scope. Branches and helpers have independent scopes. A local accepts the same right-hand side as assignment to a scalar of its type. The compiler emits a zero reset followed by the initializer. If runtime evaluation skips the assignment, the local stays zero. Each declaration uses two of the 16 instructions and one slot from the matching 32-slot table. Use fields for state that must persist between events.

## VS83 | String state

Use [LaunchState](../examples/launch-state.vts) with Flight. Right sets the phase to Running and builds a message. Left checks both the phase and message before moving the sun. Up restores the saved message and the Ready phase. Press Y in Studio preview to cycle through the watched fields. Strings appear in quotes after Boolean and int fields. See [19 replay checks](../examples/launch-state.replay).

```actionscript
private const READY:String = "Ready";
private var phase:String = READY;
private var message:String = "";
```

The quoted token is double-quoted UTF-8 text. Escape a quote, backslash, newline, carriage return or tab with a backslash followed by a quote, another backslash, n, r or t respectively. Reject raw control characters. Comment delimiters inside quotes are text. Initializers accept a literal or previously declared String constant.

Use = to copy and += to append a literal, String constant or String field. Both read the source before changing the destination. Compare a mutable String with another text value using ==, ===, != or !==. Comparison is exact and case-sensitive with no Unicode normalization or implicit numeric conversions. Assign message.length to an int field to count Unicode scalar values. A combining mark counts separately.

A scene supports 32 String fields. Each listener can reference up to 256 distinct pooled write literals, including helpers. Each value holds at most 1024 UTF-8 bytes. An oversized literal fails compilation. An append beyond the limit skips the write and preserves the entire original value. Restart restores all initializers. Text display objects and general concatenation with + are outside this increment.

## VS82 | Fractional conditions

Use `if (progress >= bounds[1] && velocity > 0)` to change direction without rounding. [Shuttle](../examples/shuttle.vts) advances by a quarter unit every 20 ms and reverses at 0.75 and zero. Press Right at the origin to count a visit. Outside the origin the early return leaves visits unchanged. See the [20 replay assertions](../examples/shuttle.replay).

The left operand must be a Number field or an element of a fixed Number array addressed by a literal or int constant. The right operand may also be a numeric constant expression. Copy variable-indexed or bounded elements to a scalar before comparing. Compute live arithmetic separately. There is no implicit conversion of an int field. Equality compares the exact binary64 values with either spelling. Negative and positive zero compare equal. Prefer ordered comparisons for crossing a decimal threshold.

## VS81 | Fixed-step frames and timers

Run [SunClock](../examples/sun-clock.vts) on Flight. In Studio preview, watch the sun move left. Right toggles the scripted movement. The 60 ms timer keeps counting. F pauses the preview clock, R restarts. Check [51 replay assertions](../examples/sun-clock.replay). A single update spanning 252 frame boundaries runs periodic listeners at the first 250. Splitting the same interval into 250 boundaries and two more lets all 252 run.

```actionscript
sun.addEventListener(Event.ENTER_FRAME, animate);
badge.addEventListener(TimerEvent.TIMER, sample, 60);
```

Use an Event parameter on animate and TimerEvent on sample. Each exposes currentTarget. Register one listener per object. Up to eight Sprite or MovieClip instances can own timed handlers. Buttons, keyboard shortcuts and collect require click listeners. A timed child passes clicks to its nearest click-listening ancestor. Hiding an object or pausing its own motion track leaves its timed registration active.

A logical frame lasts 20 ms, independent of display refresh. Timer intervals must be constant int multiples of 20 from 20 through 60000 ms. The first callback occurs after one interval. At each boundary, first update motion tracks, then run due listeners in scene object order. A listener observes earlier writes on the same boundary. Due callbacks run before gameplay input arriving with that time slice. No callbacks run at the time limit, after winning or during global pause. Restart resets the schedule. A single advance processes up to 250 frame boundaries. Longer gaps advance motion and time over the remainder and discard missed callbacks, retaining the schedule phase.

## VS80 | Absolute value and limits

Use Math.abs(value) to get magnitude. Math.min(left, right) returns the lower Number and Math.max(left, right) the higher. They accept finite Number expressions including live fields and array elements. Use numeric constants for initializers. Both binary arguments are evaluated. An invalid index cancels the instruction even if the other operand would win. Calls and parenthesized groups share the 16-level nesting limit. Each live formula has a separate limit of 255 compiled steps after constant folding. Count one per remaining operand, unary minus, arithmetic operator or function call. Parentheses add no steps.

In [SpeedLimit](../examples/speed-limit.vts), `speed = Math.min(LIMIT, Math.max(-LIMIT, speed));` limits velocity in both directions. Press Right to record speeds and move the balloon. Left brakes using the second sample. With fewer than two samples, the missing reads skip their own instructions. Check [22 assertions](../examples/speed-limit.replay).

## VS78 | Live Number expressions

A Number is a finite binary64 scalar. Use private var speed:Number = 1.25; or private const DT:Number = 0.5; with no array declaration. In a handler, write distance += speed * DT; and pixels = Math.round(distance * 2);. See [Odometer](../examples/odometer.vts) for a scalar controller.

[Acceleration](../examples/acceleration.vts) combines scalars and one bounded Number array. Press Right three times to accelerate. Up exercises invalid intermediate values. Left inverts the velocity and rewrites the samples. See [27 checks](../examples/acceleration.replay). Each press advances by a scripted step, independent of wall time.

Combine live Number fields and elements with numeric constants, parentheses, unary signs and left-associative arithmetic. Multiplication and division bind before addition and subtraction. Use expressions in Number updates, push and fill, and inside Math.round, Math.floor and Math.ceil on assignments or movement axes. An int field cannot act as a Number operand. Initializers require constants. Nested arrays remain unsupported.

A missing element or nonfinite intermediate cancels that instruction before mutation. This includes both axes of a movement and the length of a push. Constant zero divisors fail compilation. Limit each expression to 64 operands and 16 nested groups. A program supports 64 distinct compound formulas including preceding helpers.

## VS77 | Undo a movement with typed pop results

Open [UndoSteps](../examples/undo-steps.vts) on Flight. Right records integer and fractional offsets and moves the envelope. Left consumes the last pair and moves back by its rounded displacement. Two Rights and two Lefts return the envelope to its origin. Up is a separate test of indexed editing. It increments the second pair and applies it again when available. See the [27 assertions](../examples/undo-steps.replay).

Use `removed = steps.pop();` for an int array and `lastLift = lifts.pop();` for a Number array. Assign to a matching scalar field. On an empty array the destination stays unchanged. Test length before relying on a new result. A standalone pop still discards the value. Nested pop expressions and indexed destinations are unsupported.

Use `steps[0]` or `steps[this.FIRST]` with bounded arrays wherever a scalar cursor works. The index must be within capacity. The instruction still skips missing elements at runtime. Each distinct constant index across bounded arrays reserves one shared private int slot. Fixed array indices retain their original direct addressing. Copy an indexed bounded element to a scalar before using it in a comparison.

## VS76 | Bounded arrays

Use [Trail](../examples/trail.vts) on Flight. Right appends a pair of offsets. Left drops the last pair. Up reverses a partial trail or fills a full one. Down empties both lists. Each command moves the envelope by the first remaining pair, if any. Check the [28 replay assertions](../examples/trail.replay).

```actionscript
private var steps:Array<int> = Array.withCapacity(3);
private var lifts:Array<Number> = Array.withCapacity(1 + 2);
```

The capacity is a positive compile-time int expression up to 32. Reserve one int slot per live length plus the full capacity in the corresponding element table. Each table has 32 slots shared with other fields. An int array can therefore reserve at most 31 cells. A literal initializer keeps a fixed length, including zero. Both forms have read-only capacity and length. Only fixed lengths are constants. Use a live length in an int update or comparison such as `if (steps.length < steps.capacity)`. Copy it to an int field before using it as an axis.

Bounded arrays start empty on load and restart. Use a scalar int field as the index in VS76. A read or write outside the live prefix skips the instruction. Use push(value) with the same operand type as fill(value), pop() to discard the last element or clear() to remove all elements. These statements only accept bounded receivers. A full push or empty pop leaves the collection unchanged. A failed operand lookup skips the mutation. Reverse and fill operate on the live prefix and preserve length.

## VS75 | Reverse and fill

Call reverse() to reverse element order in place, or fill(value) to replace all elements with one value. Both are statements with no return value. Use an Array<int> or Array<Number> field as the receiver. An int array takes an updateValue and a Number array takes a numberValue. The argument is read once before any write, including when reading the same array. An invalid live source index skips the fill. Both operations preserve length, work on empty arrays, and count as one instruction each. Restart restores initial values and order.

In [PaletteSteps](../examples/palette-steps.vts), Right reverses both arrays. Left fills them from their respective middle elements. The next movement uses the new first elements. MovieClip.reverse() continues to change playback direction.

## VS74 | Variable indices in fractional arrays

Use an int field to select an element of a nonempty Array<Number>. The [Stride controller](../examples/stride.vts) adds gain[mode] to steps[cursor] and rounds the selected step for display and movement. Both indices are resolved before the update. Reading and writing the same element is valid. If a live index is outside the array, skip the affected update, conversion or entire moveBy and continue the handler. Literal and named constant indices still require valid bounds during compilation.

In VS74 a Number source must be a constant expression, a Number field or a single Number element. Use Math.round, Math.floor or Math.ceil to convert to an int field, a fixed integer element or a movement axis. Indices cannot themselves be indexed expressions. These arrays remain fixed in length.

## VS73 | Arrays of fractional values

The [VectorStep controller](../examples/vector-step.vts) keeps two velocity components in a private Array<Number>. Each element is a mutable Number field. Access an element by zero-based integer literal or previously declared int constant. Assign and update it like any Number field. Explicitly round when feeding an integer destination or movement axis. Length is a read-only integer constant. An empty array has length zero.

Number fields and their array elements share 32 slots. Integer fields and their array elements have a separate 32-slot budget. Initializers accept the same finite expressions as Number constants. VS73 rejects variable indices on fractional arrays. VS74 accepts a scalar int index. Nested arrays, implicit element conversions, resizing and whole-array assignments remain unsupported.

## VS72 | Runtime displacement

The [Steps example](../examples/steps.vts) combines an indexed horizontal step with a rounded vertical Number field. Each axis of moveBy accepts a constant integer expression, one int field or element, or a live Number conversion using Math.round, Math.ceil or Math.floor. These arguments are single values. Compute changes to a live field before calling moveBy. In VS72 direct fractional arguments and arithmetic mixing a live field and a constant in an axis remain invalid.

A bad live index or a live distance outside -10000 through 10000 skips both axes and continues the event. Each accumulated script offset is still clamped to the same range. Restart clears both offsets. The source drawing and its original timeline remain unchanged. Use the current Player for runtime axes.

## VS71 | Persistent fractional values

Declare up to 32 private Number fields with constant initializers. The [Odometer controller](../examples/odometer.vts) adds a quarter unit per click and projects the live value into public int counters. Each field retains its binary64 value across events until restart. Keep the fraction in the Number field and round only for display.

In a helper or handler, assign a constant numeric expression or a single Number field. Use =, +=, -=, *= or /=. To use a live Number in an integer assignment write nearest = Math.round(distance). Math.floor and Math.ceil work the same way. The destination may be a scalar int or a constant-indexed integer element. A division by a constant zero is a compiler error. A zero divisor read during playback, a nonfinite result or a conversion outside the int range skips the affected update and preserves the destination. The next statement still runs.

The VS71 subset does not support arbitrary live expressions, live comparisons of Number fields, Number arrays or fractional stage coordinates. Use the workspace Player. Earlier Players reject the new declarations and operations.

## VS70 | Variable indices in integer updates

Use a mutable int field as the index in a nonempty Array<int>. The [Carousel example](../examples/carousel.vts) updates items[cursor] from bonus[cursor] and copies the result to score. Assignment, +=, -=, ++ and -- accept indexed destinations. An indexed source can also feed an ordinary int field. Both indices and the source value are read before the write. A negative or out-of-range variable index skips only that statement. Execution continues with the next statement. Constant indices outside the array remain compile errors. Restart restores all fields.

In VS70 only integer updates accept variable indices. VS72 also allows them as movement axes. To test an item in a condition, first capture it into a scalar during an earlier event. Do not assume an invalid read clears the destination. Check the index against zero and the array length. The array size is still fixed. Use a current Player for variable indices.

## VS69 | Number constants for vector calculations

The [Fractional controller](../examples/fractional.vts) uses a private Number constant for a 2.5 scale. The compiler evaluates finite binary64 expressions in precedence order with up to 64 operands and 16 nested groups per expression. A numberAtom member names an earlier Number or int constant. Write decimal digits on both sides of the decimal point without spaces. No leading zeroes except zero itself, exponents, NaN or infinities. Division by either sign of zero and nonfinite intermediates are errors.

Math.floor rounds down, Math.ceil rounds up and Math.round chooses the nearest integer with ties toward positive infinity. For example, Math.round(-1.5) yields -1. The result must fit a signed 32-bit integer. Use these conversions in int operands, including movement and array initialization. Avoid naming an array or event parameter Math. The compiler rejects implicit narrowing. VS69 has no mutable Number fields, fractional stage positions or general runtime math library.

## VS68 | Mutable integer arrays

In the grammar, intConstant must resolve to a declared int constant. An unindexed intRef names a mutable int field. An indexed intRef requires an Array<int> field, while length accepts either array type. Index constants must be nonnegative and in range.

Use a private field such as `private var items:Array<int> = [1, 2 * 3];` with explicit element type. Empty arrays are allowed. Initializers use the checked int constant grammar. In a handler or helper an int field reference can also be an indexed member, for example `items[0]++`. Index with a nonnegative decimal literal or an earlier int constant, optionally qualified with this. The compiler rejects indices outside the array. `items.length` is a read-only integer constant operand, including on the right of a comparison. Array elements are live fields, so they cannot supply constant movement distances. Use a public int field to expose a result.

Arrays are fixed in VS68. Before VS70 there is no variable index, whole-array assignment, resize or nested arrays. All int fields and array elements together occupy at most 32 slots. Elements retain state between events and reset on restart. Internal counter names in compiled output are implementation details. See [Inventory](../examples/inventory.vts).

## Edit Starlock grid formulas

Use the VS60 workspace build from the repository root. Choose a fresh folder name.

```powershell
target/debug/vetorim-studio --project examples/starlock.json examples/grid-formulas.vts FormulaGrid.vproj
target/debug/vetorim-studio FormulaGrid.vproj
```

Press Space and then Up. The ship and cockpit move 100 pixels together. Return to design mode with Space. In FormulaGrid.vproj/controller.vts change `SCALE:int = 4` to `SCALE:int = 3` and save. Press F5 in Studio to reload and preview. Up now moves 75 pixels. The board still uses 100-pixel cells, so use this shorter step only to inspect the effect. Press Space and F7 to save a separate project-N.vproj in the launch folder. Reopen that numbered folder in Studio to verify the shorter step.

In the original FormulaGrid project restore 4, reload with F5 and press Up to confirm alignment. Press Space and F11 to create a new release-N folder for Player and web. A failed F5 keeps the last accepted code in memory. Fix the error and retry before copying or exporting. P43 predates the formulas.

## Compute movement offsets

In the VS59 workspace, use `private const CELL:int = 24;` in a Starlock controller. Move right with `ship.moveBy(this.CELL * 4 + 4, 0);` or up with `ship.moveBy(0, 0 - (CELL + 1) * 4);`. Each moves one 100-pixel cell. Keep the matching column or row update and edge guard. Each axis accepts its own 64 operands and 16 nested groups. All intermediate operations must fit a signed 32-bit integer. The final offset on each axis must be between -10000 and 10000 inclusive. VS59 rejects mutable scores and Boolean distances. VS72 accepts a single int field as a distance. P43 requires a literal or a signed constant name for each axis.

## Compute a grid step at compile time

In a VS58 workspace copy of examples/grid-step.vts, replace the STEP declaration with these two lines.

```ts
private const CELL:int = 24;
private const STEP:int = (this.CELL + 1) * 4;
```

The compiler computes 100 before export. Use an earlier private int constant by name or qualify it with this. Multiplication binds more tightly than addition and subtraction. Equal precedence groups from left to right. A single minus can prefix a literal or name. Write `0 - (CELL + 1)` to negate a group. Separate adjacent minus signs with whitespace. Each declaration allows 64 operands and 16 nested pairs of parentheses. Every intermediate result must fit a signed 32-bit integer, so `2147483647 + 1 - 1` fails at the plus sign. Division, mutable fields, Boolean operands and forward references are invalid. VS58 supports these expressions in private int constants. VS59 also accepts them directly in moveBy arguments. Counter updates still take a single operand. P43 needs the original literal declaration.

## Private Boolean constants

VS43 accepts `private const OFF:Boolean = false;` and `private const ON:Boolean = true;`. Each Boolean constant initializer must be a literal. A fixedBool member means a Boolean constant. Use it on the right of a Boolean comparison, to initialize a later flag or to assign a flag, visibility or button input. A named constant cannot serve as a standalone condition. The same restriction applies to a bare true or false condition.

The [named controls example](../examples/named-controls.vts) uses `event.currentTarget.enabled = this.OFF;` and `if (this.pausePad.enabled === ON) { return; }`. Both compile to the same operations as the original Controls script. The names consume no flag slots. A mutable flag still supports only direct literal or constant assignment and its own negation. Integer thresholds for visibility remain available. The P37 kit predates these features.

## Signed grid movement

Declare `private const STEP:int = 100;` and use `ship.moveBy(-STEP, 0);` for left and `ship.moveBy(0, -this.STEP);` for up. Keep the step aligned with the board spacing. A single minus can negate a named int constant in a mutable int initializer, comparison, assignment, compound update, visibility threshold or movement argument. From VS58, private int declarations with const also accept earlier integer constants and checked arithmetic. Negating a mutable field, a Boolean or the minimum signed integer is a compile error. The literal -2147483648 remains valid. In the grammar, fixed uses a constant member. An intOperand also accepts a mutable int field without a minus sign.

The current example requires VS51 for its block comment. P41 includes the uncommented VS50 version. In the VS51 workspace run `target/debug/vetorim-cli build examples/starlock.json --script examples/grid-step.vts target/Grid.vplay` with a fresh output name. Run `target/debug/vetorim-player --replay target/Grid.vplay examples/starlock.replay` for 29 checks. P40 predates this syntax. See [the controller](../examples/grid-step.vts).

## Private integer constants

VS42 adds named integer values to a controller. In the grammar, a member used as a fixed value must name an integer constant. Before VS58 its own initializer required a signed decimal literal. A mutable int initializer can use a previously declared constant. In handlers and helpers, use constants as the right operand of int assignments, updates, comparisons and visibility thresholds or as either moveBy argument. The left operand of a comparison remains a mutable int. Both STEP and this.STEP resolve to the same value. From VS50 use -STEP or -this.STEP for the opposite direction.

```actionscript
private const STEP:int = 5;
public var bonus:int = STEP;
```

The [named score controller](../examples/named-score.vts) uses `bonus += this.STEP;` and `cover1.visible = points < this.STEP;`. Build it with examples/scoreboard.json and replay examples/scoreboard.replay for 94 checks. Its default exports are identical to the literal version. Constants consume no counter slots, have no runtime watch entry and cannot be changed by a handler. The word const is contextual, so earlier fields named const still compile. The P37 kit predates VS42.

## Static binding and dispatch

One class controls one scene. The constructor has the class name. Fields, class, helpers and handler names are distinct. Each public Sprite, Button or MovieClip field is an injected, read-only reference to the scene instance with exactly that ID. Sprite exposes click registration, keyboard shortcuts, visibility assignments, movement and self-collection. MovieClip requires a motion track and additionally exposes five timeline operations. An animated object can be viewed as a Sprite to restrict its capabilities. Each source can register once. A handler can serve multiple sources. Every handler must be registered and each registration must resolve. The event parameter cannot shadow a field or a previously declared helper. The event parameter exposes only currentTarget. Use the declared parameter name in place of parameter in the grammar.

The constructor declares the event table at compile time. It runs no arbitrary initialization code. The CLI links the two explicit inputs. A script-bound scene cannot contain on_click or compiled code. The resulting scene must pass all v1 validation rules. Studio saves the visual JSON independently. Use an external editor or the Windows editor introduced in VS31. Studio loads a controller explicitly at launch or through the Windows File menu. Keep the two sources together when sharing editable work. A rename requires updating field names and references.

The Player needs only the compiled .vplay. A click resolves the topmost visible hit and follows existing parent lookup to the first object with a click listener. The VM runs statements synchronously in source order, at most 16. Play resumes, pause holds, toggle flips playback, reset pauses at zero in the forward direction and reverse changes direction. Collect must be the only statement and target the listener source. Existing game rules apply. The language has no filesystem, network, dynamic evaluation, unbounded loops or arbitrary calls.

## Generate a playback panel

Use a VS38 build with `vetorim-studio examples/flight.json`. Stay in design mode. On Windows choose File → Insert playback panel. This adds eight shapes near the bottom center as one visual edit. Use Undo and Redo to inspect the change. Choose File → Create playback controller to save a new numbered project and attach its controller. Press Space. Click the amber bars or press Left to pause all motion tracks. Use the green triangle or Right to resume. Counters appear with up to 13 tracks. Fourteen tracks leave no instructions for counters. A first Right press starts tracks configured to wait.

To create a separate project without opening a window run `vetorim-studio --starter-controls examples/flight.json target/Controls.vproj` with a new destination. Open it with `vetorim-studio target/Controls.vproj`. Build with `vetorim-cli build target/Controls.vproj target/Controls.vplay`. Use `vetorim-player --replay target/Controls.vplay examples/controls.replay` for 18 assertions on this Flight example. Export with `vetorim-cli web target/Controls.vproj target/Controls-Web`.

Start with one to fourteen animated layers whose names are valid script identifiers, no inline actions, no arrow bindings and no attached controller. The [panel recipe](../examples/controls.recipe) reserves shadow, deck, pausePad, resumePad, amber, bar1, bar2 and go. Leave room at x 338–561 and y 440–523. Keep the panel IDs, static layers and hierarchy when generating the controller. You can customize positions and fills. Insertion validates the proposed script before committing. Creating the controller writes both files before attaching it. Visual Undo after attachment can remove referenced layers. Use Redo before previewing again or reopen the saved project.

## Control input with a Button

In VS37 open `vetorim-studio examples/controls.json --script examples/controls.vts` and press Space. Click the amber pause icon or press Left. Both balloon tracks pause, the button turns gray and repeated clicks or Left presses leave the pause count unchanged. Click the green launch icon or press Right to resume. R restarts the scene. These controls change only the balloon tracks. The global playback clock keeps running.

The [drawing recipe](../examples/controls.recipe) adds a panel, pads and icons to Flight. The [controller](../examples/controls.vts) registers each pad as a Button. Clicks on its icon route to the pad.

```actionscript
public var pausePad:Button;
```

Register a click handler in the constructor. In that handler use `event.currentTarget.enabled = false;` to block further input. Another handler can test `if (pausePad.enabled) { return; }` and set `pausePad.enabled = true;`. Use `pausePad.enabled = !pausePad.enabled;` to toggle. A Button is a static scene layer with its own click listener and the capabilities of Sprite. Button is a contextual type, so existing identifiers remain valid. It has no native widget, automatic styling, focus or tab navigation.

The local enabled flag starts true. Disabling a button blocks pointer and arrow input throughout its subtree. A hit on disabled artwork stops there. It cannot activate a listener above or behind it. Descendants retain their own flags. Rendering, visibility tests, collisions and motion are unaffected. The example explicitly hides the amber overlay to reveal the gray pad. Restart restores the initial state. Use a current Player for the new instructions.

Run `vetorim-cli build examples/controls.json --script examples/controls.vts target/controls.vplay` in a workspace with a fresh output name. Use `vetorim-player --replay target/controls.vplay examples/controls.replay` for 18 checks or `examples/controls-pixels.replay` for ten checks including nine GPU colors. Use `vetorim-cli web target/controls.vplay target/controls-web` to export.

## Inspect blocked input

In VS39 open `vetorim-studio examples/controls.json --script examples/controls.vts`. In design mode click the left dark pause bar at (387, 477). Release the mouse, press Space, then Shift+Y or choose Playback → Watch layer input on Windows. Press Left. The watch reads `bar1 | local=true enabled=false by pausePad visible=true`. Press Right to restore input or R to restart. Shift+Y hides the watch, Y switches to script variables. F5 reload and returning to design mode clear the input watch.

The selected layer's local flag can remain true while a parent blocks its input. The watch names the closest disabled layer, starting with the selection itself. The effective enabled flag checks only this chain. Visibility, a listener, hit geometry, pause and completion still affect whether an action can run. A hidden layer can be enabled.

Use `local-enabled bar1 true` to check the layer itself, `enabled bar1 false` to check its inherited state and `visible bar1 true` to test visibility independently. Both new assertions accept any existing layer ID and exactly one lowercase Boolean. Run `vetorim-player --replay target/controls.vplay examples/controls-state.replay` on the compiled Controls project for 18 checks.

## Find the click handler for a layer

With VS30, launch `vetorim-studio examples/flight.json --script examples/dispatch.vts`. Stay in design mode. Click the small badge on the basket, release the mouse and press F3. On Windows choose File → Inspect click handler. If necessary use Tab to select badge.

The status shows `L15 toggleTrack | Left | owner basket | from badge`. The basket receives a click on its badge because the badge has no handler. The Left shortcut belongs to the basket. Select the envelope and press F3 to see the same method with Right. The sun uses home on line 20. The line refers to the method name in the last accepted controller, counting from one. F3 does not reread changes on disk. Press F5 to reload and play, then Space to return to design mode.

Inspection follows the selected object's parent chain without simulating pointer hit testing. A covered layer may not receive a real click. An inline action displays its instructions. If no object on the route handles clicks, Studio reports that explicitly. Finish gestures and pending edits before inspecting. Long names may be clipped by the native status bar. P29 predates this shortcut.

## Score with a changing bonus

Use the VS33 workspace build. The P31 preview predates these instructions. Launch `vetorim-studio examples/flight.json --script examples/bonus.vts` and press Space. Click the sun twice to earn 5 and then 10 points. Click the basket to save 15 points and return the bonus to 5. Each click on the balloon spends the current bonus and pauses the envelope. When the balance cannot cover another payment, the next click restores the saved score and resumes the envelope. R restarts the scene.

```actionscript
this.points += this.bonus;
bonus += 5;
saved = points;
points -= bonus;
```

The four statements above illustrate execution order. Starting at zero with a bonus of 5, they finish at points = -5, bonus = 10 and saved = 5. Each statement reads its source before writing its destination. Self-addition doubles the current value and self-subtraction produces zero. Assignment copies the value. Only declared int fields are eligible. Arithmetic wraps as signed 32-bit integers. Mutable int fields can also start from a previously declared int constant.

Run `vetorim-cli build examples/flight.json --script examples/bonus.vts target/bonus.vplay` with a fresh destination, then `vetorim-player --replay target/bonus.vplay examples/bonus.replay` for 14 assertions. Use `vetorim-cli web target/bonus.vplay target/bonus-web` for the browser export.

## Compare current values

Use the VS29 compiler and Player for [Capacity](../examples/capacity.vts). Start `vetorim-studio examples/flight.json --script examples/capacity.vts`. Press Space, then click the balloon panel to pause both tracks. Click the basket twice to fill both seats. Another click cannot overbook. Click the sun to add a seat and try to depart by clicking the balloon. It stays grounded until a third passenger boards. Click the balloon again to depart.

```actionscript
private function board(event:MouseEvent):void {
    if (this.passengers >= this.seats) { return; }
    passengers++;
}
```

Every dispatch reads the current operands. All eight int comparison operators accept two int fields. From VS33 the right side of an arithmetic assignment can also be an int field. Build with `vetorim-cli build examples/flight.json --script examples/capacity.vts target/capacity.vplay`. Run `vetorim-player --replay target/capacity.vplay examples/capacity.replay` for [nine checks](../examples/capacity.replay). Regenerate web exports with the current CLI. The P29 kit predates this syntax.

## Compare a Boolean with a literal

VS34 adds explicit tests such as `if (event.currentTarget.playing === false) { return; }` in [Hold](../examples/hold.vts). An equality test against true preserves the condition and equality against false negates it. Inequality reverses those rules. Both equality spellings are strict. Use true, false or a Boolean constant (VS43 or later) on the right of a Boolean comparison. A Boolean field, visibility, playback state, hit test or grouped predicate can appear on the left. Unary ! binds before comparison, then && and finally ||. Write `(points >= bonus) === true` to compare an integer test result. Chained comparisons without parentheses are errors. The compiled instructions are identical to the equivalent direct condition or negation. Recompile the source using VS34 or later.

## Stop a handler early

VS28 introduced leading return guards. The current Hold example uses VS34 syntax. For VS28 through VS33 use the equivalent negated test below. Try `vetorim-studio examples/flight.json --script examples/hold.vts` and press Space. Right pauses the envelope and Left pauses the basket. Clicking a stopped track spends nothing. Click the sun to resume both. After two stops further requests have no effect until R restarts the scene.

```actionscript
private function holdTrack(event:MouseEvent):void {
    if (!event.currentTarget.playing) { return; }
    if (stops >= 2) { return; }
    event.currentTarget.pause();
    stops++;
}
```

The first true guard ends this invocation. Braces and the semicolon are required. Follow the guards with 1 to 16 ordinary actions. A return cannot carry a value. Do not combine these guards with an else, nested conditionals or collection. The combined predicate has a 31-term budget, including one NOT and one OR between adjacent guards. The [Hold controller](../examples/hold.vts) declares the public stops counter and binds both tracks. Build with `vetorim-cli build examples/flight.json --script examples/hold.vts target/hold.vplay` and run `vetorim-player --replay target/hold.vplay examples/hold.replay` for [12 checks](../examples/hold.replay). P29 predates this syntax.

## VS3 | Branch on playback

Open the same visual scene with `vetorim-studio examples/flight.json --script examples/mooring.vts`. In [Mooring](../examples/mooring.vts) a click on the envelope pauses or resumes both tracks together. The condition reads a Boolean property of an injected MovieClip. It reads the individual track even when the scene has a separate transport pause. Only one block runs. Changing the track during the first call does not change that choice.

```text
if (envelope.playing) {
    envelope.pause();
    basket.pause();
} else {
    envelope.play();
    basket.play();
}
```

A conditional with an action block occupies the entire handler body. The else block is optional. A false condition without an else block leaves state unchanged. Every written block must have at least one statement. The handler may contain up to 16 statements total. Conditional collection is invalid. Nested handlers, arbitrary expressions and implicit truth conversion are unsupported. A two-way conditional on a playing track requires VS3 or later. Omitting else requires a VS18-aware Player. Rebuild the web output to include the matching runtime.

## VS4 | Remember a choice across events

Run `vetorim-studio examples/flight.json --script examples/clearance.vts` and press Space. Click the balloon to halt. Click the sun once and click the balloon again to fly. The next balloon click halts both tracks. Clicking the basket docks the balloon and grants a new departure. See [Clearance](../examples/clearance.vts) and [its replay](../examples/clearance.replay).

```text
private var cleared:Boolean = false;

private function changeSignal(event:MouseEvent):void {
    cleared = !cleared;
}

private function requestFlight(event:MouseEvent):void {
    if (cleared) {
        cleared = false;
        envelope.play();
        basket.play();
    } else {
        envelope.pause();
        basket.pause();
    }
}
```

Declare up to 32 private mutable Boolean fields before the constructor. Initialize with true, false or an earlier Boolean constant (VS43). Assign a literal, a Boolean constant or the negation of the same field. A bare field predicate must name a declared Boolean. No assignment to scene references, implicit conversion, cross-field copying or local variables. Each assignment uses one instruction. A conditional reads the predicate once even when the chosen block changes its value.

All listeners within one playback share the fields. Pause retains them and suppresses clicks. A motion reset affects just that track. Restart, seek from start and a fresh preview restore the declared values. Running two instances gives each its own state. Compiled files and CLI inspect contain the initial values only. Use a VS4-aware Player for these programs.

## VS6 | Combine Boolean tests

Run `vetorim-studio examples/flight.json --script examples/safety.vts`. Click the envelope to pause it. While the basket is moving, the envelope cannot restart. Click the basket to steady it and click the envelope to fly. A click on the sun bypasses both checks once. See [Safety](../examples/safety.vts) and [the eight replay assertions](../examples/safety.replay).

```text
if (overrideOnce || !envelope.playing && !basket.playing) {
    overrideOnce = false;
    envelope.play();
    basket.play();
} else {
    envelope.pause();
}
```

Negation binds most tightly, followed by AND and then OR. Here the override suffices even if the basket is moving. Change the predicate to `(overrideOnce || !envelope.playing) && !basket.playing` to require a steady basket even with the override. Save and press F5 to compare.

Use Boolean fields, MovieClip.playing, button input state, layer visibility, or integer comparisons as operands. Use contiguous && and || operators. Evaluate left to right and skip the right operand of false AND or true OR. All references must resolve at compile time. Expressions allow 31 terms including each operator and operand, and up to 12 nested parentheses and negations combined, excluding the mandatory if parentheses. Assignment syntax remains unchanged. Use an updated Player and regenerate web files for compound conditions.

## VS8 | Count tickets

Run `target/debug/vetorim-studio examples/flight.json --script examples/tickets.vts`. Press Space and click the balloon to ground it. Each click on the sun adds a ticket. The basket spends one if available. Click the balloon with at least two tickets to resume flight and clear the balance.

```text
private var tickets:int = 0;
```

Declare `public var points:int = 0;` to include points in the status during Studio preview, standalone playback and web playback. Public counters retain their normal assignment rules. The status lists each name once in ASCII order. Use short names and a few values because narrow windows may clip long lines. Use private fields for internal state. The Y watch and replays can still inspect them. Both kinds are serialized, so visibility provides no confidentiality.

Inside a handler, use `tickets++;`, `tickets--;`, `tickets = 3;`, `tickets += 25;` or `tickets -= 10;`. The last three take a signed decimal int literal, constant or mutable int field. Addition and subtraction wrap modulo 2^32 with a signed result, including subtraction of -2147483648. These are whole statements. Compare an int field with a signed decimal literal, constant or another int field. Use `tickets === 0`, `tickets !== 0`, `tickets < 2`, `tickets <= 2`, `tickets > 2` or `tickets >= 2`. The shorter == and != forms have the same strict integer semantics. No conversions occur. A bare counter is invalid as a predicate. No prefix updates, leading zeros or general arithmetic are supported. Keep each operator together. Negate a whole comparison with `!(tickets < 2)`. For a range use `tickets > 0 && tickets <= 3`. Chained comparisons and comparisons against non-integer fields are invalid.

The 31-term budget applies after compilation. For comparisons against integer literals, each comparison costs one term plus a second term for implicit negation in !=, !==, < and <=. At the largest int, 2147483647, > costs two terms and <= costs one. The compiler handles this boundary without wrapping. Ten less-than comparisons and one strict equality joined with ten && operators cost 31 terms. Replacing that equality with strict inequality costs 32 and fails compilation. VS8 runtimes support these literal comparison instructions.

Comparisons between two int fields require VS29. Equality (== or ===), >= and <= cost one term each. Inequality (!= or !==), < and > cost two terms each. The compiler swaps the operands for <= and >. These costs are independent of the current field values.

Each controller can have up to 32 mutable int fields in addition to 32 Boolean fields. Literals range from -2147483648 through 2147483647. Increment wraps from maximum to minimum, decrement from minimum to maximum. Each update consumes one statement. Restart restores initial values. Use current tools to build and run the [controller](../examples/tickets.vts) with [16 replay assertions](../examples/tickets.replay). An older Player cannot load counter bytecode.

## Play and edit Starlock

From the workspace root, open `target/debug/vetorim-studio examples/starlock.json --script examples/starlock.vts`. Press Space to enter preview. Steer the ship with the arrow keys or the four turquoise buttons. Avoid the red mines. Reach the gold station, click the padlock on the right, then click the revealed star. A mint check mark confirms victory. Press R to restart. In Studio press F to pause and Space to leave preview. In Player and the web export press Space to pause.

To reproduce the drawing, run these commands with the debug tools on PATH. Use fresh output names. The [board recipe](../examples/starlock-board.recipe) and [game recipe](../examples/starlock.recipe) are separate to stay within the Studio command limit. The [controller](../examples/starlock.vts) owns movement, collision rules and unlocking. If you move a mine, update the movement guards and the grid fixture in tests/web.py together.

```text
vetorim-studio --edit examples/empty.json examples/starlock-board.recipe target/board.json
vetorim-studio --edit target/board.json examples/starlock.recipe target/game.json
vetorim-cli build target/game.json --script examples/starlock.vts target/game.vplay
vetorim-player --replay target/game.vplay examples/starlock.replay
vetorim-cli web target/game.vplay target/game-web
```

To change just the hull, put `select-id ship` and `fill 3154A9` on separate lines in target/paint.recipe. Run `vetorim-studio --edit target/game.json target/paint.recipe target/painted.json`. Build again with the same controller. The original and recolored games should each pass all 29 replay checks. To save both source files as a portable project, open the painted drawing with --script and press F7.

## Docking | Detect contact between moving objects

Open `vetorim-studio examples/flight.json --script examples/docking.vts`. Press Space and Y. Press Right once to shift the balloon toward the sun. As the cream panel crosses the sun, press Up. The sun disappears, both tracks pause and the landing counter reaches one. Press R to try again. Left and Right adjust the horizontal position. Down hides or reveals the balloon.

```text
if (sun.hitTestObject(panel)) {
    landings++;
    envelope.pause();
    basket.pause();
    sun.visible = false;
}
```

[Docking](../examples/docking.vts) checks contact only when the landing handler runs. The predicate costs one condition term. Both arguments are declared scene fields. Each uses its own axis-aligned rectangle at its current stage position, including parent transforms, timeline motion and script displacement. Child artwork does not expand a parent's rectangle. Positive overlap on both axes is required. Edge contact alone fails. Transparent corners of an ellipse count inside its rectangle. Hidden and collected objects fail even when their coordinates overlap. Occlusion by another object does not affect this test.

Build with `vetorim-cli build examples/flight.json --script examples/docking.vts target/docking.vplay` to a fresh path. Run `vetorim-player --replay target/docking.vplay examples/docking.replay` for 21 checks with a VS21 or newer Player.

## Pilot | Move a character without changing the drawing

Open `vetorim-studio examples/flight.json --script examples/pilot.vts` and press Space. Use the arrow keys to steer the balloon as it follows its timeline. Click the sun to reset and stop both tracks. The balloon keeps its steering offset. The sun shifts left. Click the balloon to move it right or the basket away from the badge to move it left. Click the badge to descend. R resets the entire scene.

```text
private function rise(event:MouseEvent):void {
    envelope.moveBy(0, -30);
}
```

The [Pilot controller](../examples/pilot.vts) binds this handler to the Up shortcut through the peak0 field. Positive x moves right and positive y moves down. Sprite, Button and MovieClip accept two signed integer literals or constants, each between -10000 and 10000. Each call adds to the local displacement and clamps each accumulated axis to that same range before the next statement. Objects may move offstage. Each child inherits its parent's movement. Rendered positions and pointer hits include the displacement. Restart clears it, and saving or exporting the project excludes playback changes.

Build with `vetorim-cli build examples/flight.json --script examples/pilot.vts target/pilot.vplay` to a new file and use a VS20 or newer Player. Run `vetorim-player --replay target/pilot.vplay examples/pilot.replay` for 22 checks. For graphics checks use examples/pilot-pixels.replay. Export with `vetorim-cli web target/pilot.vplay target/pilot-web` to a new directory.

## Helm | Use the keyboard and mouse together

Run `vetorim-studio examples/flight.json --script examples/helm.vts`. Press Space to enter preview and Y to watch the action count. Try these controls from [Helm](../examples/helm.vts).

| Arrow | Mouse target | Action |
| --- | --- | --- |
| Up | Sun | Hide or reveal the balloon and its children |
| Right | Balloon envelope | Pause or resume the crossing |
| Left | Basket away from the badge | Pause or resume the basket's local motion |
| Down | Badge | Reset both tracks and hold them at the start |

In the constructor, declare `sun.bindKey(Keyboard.UP);` before or after `sun.addEventListener(MouseEvent.CLICK, reveal);`. The shortcut calls that same handler directly. Every shortcut requires a click listener on the same field. Each object can have one arrow, and each arrow belongs to one object. An existing key on the drawing cannot be replaced by the script. Hidden objects and children of hidden objects ignore arrow presses. The visible sun can still reveal the balloon. A global pause suppresses both input methods.

Build with `vetorim-cli build examples/flight.json --script examples/helm.vts target/helm.vplay`. Run `vetorim-player --replay target/helm.vplay examples/helm.replay` for 24 checks or export with `vetorim-cli web target/helm.vplay target/helm-web`. Choose new paths. Inspect the compiled file to see the keys. The drawing stays unchanged.

## Boarding | Use a guard to limit tickets

Open `vetorim-studio examples/flight.json --script examples/boarding.vts`. Press Space and Y. Click the basket with zero tickets to dock. Click the sun three times. The counter stops at two because [Boarding](../examples/boarding.vts) only issues a ticket below the cap.

```text
private function issue(event:MouseEvent):void {
    if (tickets < 2) {
        tickets++;
    }
}
```

Click the balloon to spend a ticket and toggle both tracks. With one ticket left the basket ignores clicks. Click the balloon again to stop. At zero tickets, a balloon click does nothing and a basket click docks both tracks. R restarts the scene. Build with `vetorim-cli build examples/flight.json --script examples/boarding.vts target/boarding.vplay` to a fresh path. Run `vetorim-player --replay target/boarding.vplay examples/boarding.replay` for 14 checks.

## VS9 | Watch variables in Studio

During preview press Y or choose Playback → Watch next variable. The status line shows one field and its live value. Each press advances through Boolean fields first, then int fields, in case-sensitive name order within each type. One more press hides the watch. With Tickets, click the sun twice to see `tickets:int = 2`. Press F to pause. Clicks during pause do not change the count. R restores the initial value and keeps the watch. Leaving preview or reloading successfully clears the selection. A recovery warning keeps the live value beside the save reminder. A failed reload shows the error over the previous watch. Press Y to cycle again. This display belongs to Studio and does not change exported content.

## VS10 | Verify live values in a replay

Build the Tickets controller with the Flight drawing and play the same interactions without a window.

```text
vetorim-cli build examples/flight.json --script examples/tickets.vts target/tickets.vplay
vetorim-player --replay target/tickets.vplay examples/tickets.replay
```

A replay can inspect controller fields without changing them or advancing time. Use `counter tickets 0` for an int and `flag cleared false` for a Boolean in Clearance. Field names are case sensitive. Write the exact signed decimal value without leading zeros, plus signs or negative zero. Boolean text is lowercase. Unknown fields, type errors and mismatches fail at the physical line, including comments and blank lines in the count. The web test harness reads these commands separately from the application. Older Players do not recognize these assertions.

## VS11 | Control visibility

Launch `vetorim-studio examples/flight.json --script examples/eclipse.vts` and press Space. Click the basket badge to hide it. Click the sun to hide the balloon, wait a moment and click the sun again. The balloon has moved while hidden. Click the balloon to restore its badge. Read the [controller](../examples/eclipse.vts) and [22 replay checks](../examples/eclipse.replay).

```text
badge.visible = false;
envelope.visible = !envelope.visible;
badge.visible = true;
```

The target must be a declared Sprite, Button or MovieClip. Negation must reference that same property on the same object. Each statement costs one instruction. Visibility is local, initially true and independent of motion. Hiding an ancestor removes all descendants from painting, picking and arrow input. Showing the ancestor preserves each descendant's local choice. Hidden objects keep moving and scripts can still change them. A collected object stays absent. Restart restores initial state. No visibility edits persist to the drawing or exported initial state.

In replays `visible badge false` checks effective visibility, independent of occlusion and stage bounds. Position checks still work on hidden objects. Use a current Player for these instructions.

## Reuse actions in a private method

In VS36 declare a private method after the constructor and before its first caller. The [Scoreboard controller](../examples/scoreboard.vts) uses one method to update all five lamps. This shorter example updates two.

```actionscript
private function refreshMeter():void {
    cover1.visible = points < 5;
    cover2.visible = points < 10;
}

private function earn(event:MouseEvent):void {
    points += bonus;
    this.refreshMeter();
}
```

Register earn for clicks and call `refreshMeter();` or `this.refreshMeter();` from any handler, including after a return guard or inside either branch. In this earlier syntax, helpers have no parameters, return void and must contain at least one ordinary action. VS85 adds numeric parameters and return values. They cannot access the caller's event, call methods on the controller, recurse, declare conditions or serve as listeners. Every helper must be called. Use explicit scene fields for object operations.

The compiler inserts the actions at each call site. All expanded instructions across both branches must fit the 16-instruction limit. One call to the five-lamp helper costs five instructions. F3 still identifies the registered handler. Earlier compilers require the actions written out in place.

## Show a score on the stage

Use VS36 or later for the factored controller. Open `vetorim-studio examples/scoreboard.json --script examples/scoreboard.vts` and press Space. The [drawing](../examples/scoreboard.json) places five colored lamps behind dark covers. The [controller](../examples/scoreboard.vts) assigns `cover1.visible = points < 5;` after changing the balance. Each cover hides its own sparkle when it disappears. The fully lit meter means 25 or more points. The status line keeps the exact value.

Click the sun three times to earn 5, 10 and 15 points. The balance reaches 30. Click the basket to save it and return the bonus to 5. Click the balloon six times to spend the balance, then once more to restore the saved amount. R clears the meter.

A Sprite, Button or MovieClip can receive the result of one comparison between a mutable int and a signed decimal literal or constant. All eight comparison spellings are supported. A visibility assignment samples the current value when it executes. Later changes require another assignment. Each sample uses one instruction. The 16-instruction limit counts both branches. This example uses 14 in spend. Existing initial visibility stays true.

To regenerate the drawing run `vetorim-studio --edit examples/flight.json examples/scoreboard.recipe target/panel.json` with a new destination. Build with `vetorim-cli build target/panel.json --script examples/scoreboard.vts target/panel.vplay`. Run `vetorim-player --replay target/panel.vplay examples/scoreboard.replay` for 94 logic assertions and repeat with `examples/scoreboard-pixels.replay` for 45 native GPU samples. Export using `vetorim-cli web target/panel.vplay target/panel-web`. Earlier Players need rebuilding.

## VS12 | Read the local visibility flag

Run `vetorim-studio examples/flight.json --script examples/lantern.vts`. Click the sun twice in preview. The balloon disappears and pauses, then reappears and flies. Click the balloon to turn off the badge. Repeat the two sun clicks. The balloon now stays paused after it returns. Click the balloon to restore the badge and cycle the sun again to resume.

The [Lantern controller](../examples/lantern.vts) tests `!envelope.visible && (badge.visible)`. When an ancestor is hidden, the child can still have its own flag set to true. The script reads that local value. The [replay](../examples/lantern.replay) checks effective visibility with `visible badge false`. This distinction lets the controller inspect a hidden group's settings before revealing it. A visible property read costs one condition term, works on Sprite and MovieClip, and obeys the same short-circuit rules as a Boolean field.

## Generate a controller from a layer

Open examples/flight.json alone. Select the sun in edit mode. Press F8 or choose File → Create controller for selection. Studio creates a new numbered .vproj folder in the working directory and attaches its controller.vts. Press Space, then Y. Click the sun twice to see the clicks counter reach 2. R resets it. Change the initial value in controller.vts, save it and press F5, then Y, to check your edit.

The generated class gives a stationary layer a Sprite field and a moving layer a MovieClip field. Both count clicks. A MovieClip also toggles its own motion. In case of a collision with the selected layer ID, the affected generated name gains an underscore. Use a valid script identifier. The drawing must have no inline actions or attached controller. The counter is visible through Studio's variable watch and replay assertions. It does not add a label to the artwork.

The new scene.json is a snapshot. F8 keeps the current undo history and unsaved status. To preserve subsequent drawing changes with the loaded script, press F7 and reopen that newer copy. To generate from a known layer ID without the graphical interface, run these commands with the debug tools on PATH and new output names.

```text
vetorim-studio --starter examples/flight.json envelope Balloon.vproj
vetorim-studio Balloon.vproj
vetorim-cli build Balloon.vproj balloon.vplay
vetorim-cli web Balloon.vproj balloon-web
```

Click the balloon to pause its horizontal motion. The basket keeps moving on its own track. Click the balloon again to resume.

## Create timeline controls from Studio

With VS27 or newer, open `vetorim-studio examples/flight.json` without a script. In design mode press F9 or choose File → Create controller for all tracks on Windows. This creates a numbered .vproj in the draft directory and attaches the new controller. Press Space to preview. The balloon panel and the basket badge now pause their respective tracks and share a click counter. The sun has no handler. F9 uses every animated layer regardless of the selection. Use F8 for just one selected layer.

Finish any gesture first. F9 requires at least two animated layers with script-compatible IDs, no inline behavior and no attached controller. It preserves the current drawing and undo history. For a chosen subset or to include static layers use the command below.

## Generate one controller for a group

With VS26 or newer, start from a drawing without inline behavior. Supply at least two different layer IDs and finish with a new project directory.

```text
vetorim-studio --starter-group examples/flight.json envelope basket sun Shared.vproj
vetorim-studio Shared.vproj
vetorim-cli build Shared.vproj shared.vplay
vetorim-cli web Shared.vproj shared-web
```

Press Space in Studio. Click the balloon to pause its horizontal motion. Click the badge to pause the basket as well. Both use the same currentTarget handler. Clicking the sun increments the public clicks counter without changing any track. The counter includes clicks on both kinds of layer. Press R to restart. Edit Shared.vproj/controller.vts to customize the methods and press F5 to reload.

Only the named objects get listeners. Unhandled child clicks reach the nearest ancestor with a listener. Animated layers use MovieClip and the others use Sprite. Generated names gain a numeric suffix when needed. The drawing is copied into scene.json. Invalid script identifiers, repeated IDs, unknown layers, incompatible scripts and existing destinations fail before writing the project. Keep a single layer on the original --starter command or F8.

## Export a project to both targets

In VS45 Studio, press F11 or use File → Export for Player and web on Windows. Studio creates the next available release-N folder in its launch directory. Open project.vplay with Player or Web/index.html in a browser. The export includes unsaved drawing edits and the most recently accepted controller. Press F5 first to load changes made in another editor. If reloading fails, the previous controller remains active. Preview progress, scores and pause state stay in Studio. Use F7 separately for an editable project copy. F6 still exports only the site. P37 predates F11.

In VS44, compile a saved project once for both Player and the browser. From a fresh workspace build, use the debug tools on PATH and choose unused output names.

```text
vetorim-studio --project examples/controls.json examples/named-controls.vts target/Switches.vproj
vetorim-cli export target/Switches.vproj target/Switches-Release
vetorim-player --replay target/Switches-Release/project.vplay examples/controls-state.replay
```

Expect 18 input checks. Open Web/index.html in the new export folder. Distribute all three Web files together. The desktop program needs Vetorim Player. Keep the .vproj folder to make further edits. The P37 kit predates the combined command.

Use a new directory outside the source project with an existing parent. The command takes only a .vproj folder and a destination. On Windows avoid device names, colons and trailing periods or spaces in the final folder name. It validates the project and prepares both exports before creating the directory. An I/O failure during writing may leave partial output. Retry with a new directory. The separate build and web commands remain available.

## Reopen a scripted project

With VS41, combine a drawing and a controller without opening a window. Use a new .vproj directory in an existing parent. The P35b portable tools and P36b source archive predate this command.

```text
vetorim-studio --project examples/controls.json examples/controls.vts target/Panel.vproj
vetorim-cli check target/Panel.vproj
vetorim-cli build target/Panel.vproj target/Panel.vplay
vetorim-player --replay target/Panel.vplay examples/controls-state.replay
vetorim-cli web target/Panel.vproj target/Panel-Web
```

Expect 18 input checks. Open the result with `vetorim-studio target/Panel.vproj`. Studio validates the layer bindings before creating the directory. It serializes the drawing to scene.json and saves the original script text as controller.vts. Existing destinations are refused, including empty folders. A disk error during writing can leave a partial copy. Keep the input files and retry under a new name.

In Studio with a controller attached, press F7 or choose File → Copy scripted project. This creates project-1.vproj in the working directory, skipping occupied numbers. It saves the current drawing and the last successfully loaded script. Press F5 first if you want a changed script from disk. A failed reload leaves the previous script active. The copy preserves your edit history, unsaved status and preview in the original window. It excludes runtime changes such as collected items. Reopen the copy with `vetorim-studio project-1.vproj`. If a write fails, an incomplete directory may remain. Retry to a new number.

On Windows, leave preview and save any unsaved changes. Choose File → Open scripted project (scene.json)... and select scene.json inside the .vproj folder. Studio validates both members before replacing your current drawing. Cancel to keep working. Ctrl+O opens just the drawing, even inside a project folder.

To assemble one manually, create a new directory called Harbor.vproj. Copy examples/tidepost.json to Harbor.vproj/scene.json and examples/tidepost.vts to Harbor.vproj/controller.vts. Move or rename the directory as a unit, keeping the .vproj suffix. With the debug tools on PATH, run these commands from its parent.

```text
vetorim-studio Harbor.vproj
vetorim-cli check Harbor.vproj
vetorim-cli inspect Harbor.vproj
vetorim-cli build Harbor.vproj harbor.vplay
vetorim-cli web Harbor.vproj harbor-web
```

Studio loads both files at startup. Press Space to preview. Edit controller.vts and press F5 to reload. The project shares the recovery key of its scene.json. Opening that JSON alone still opens only the drawing. S saves a separate drawing. For recipe edits, pass the scene.json path directly. Choose new destinations for exports.

The folder and its two required entries must be ordinary local directories and files without hard-linked members, symbolic links or Windows reparse points. Use trusted local projects. The loader checks entries at open time and does not isolate the filesystem. A missing member or an extra --script option is an error.

## Create and edit Tidepost

From the repository root after a debug build, choose fresh output paths. The Studio recipe draws 95 objects from an empty stage. The controller binds four click handlers by object ID.

```text
target/debug/vetorim-studio --edit examples/empty.json examples/tidepost.recipe target/my-port.json
target/debug/vetorim-studio target/my-port.json --script examples/tidepost.vts
target/debug/vetorim-cli build target/my-port.json --script examples/tidepost.vts target/my-port.vplay
target/debug/vetorim-player --replay target/my-port.vplay examples/tidepost.replay
target/debug/vetorim-cli web target/my-port.json --script examples/tidepost.vts target/my-port-web
```

Press Space in Studio to preview. Click the lamp to switch its reflection off. Click the sun to reveal the night sky and relight the tower. Click the moon to return to daylight. A click on a cabin window travels up to the ferry. The handler pauses both the crossing and the cabin's vertical motion. Click again to resume. R restarts playback. Press Space to return to editing and F6 to export a web snapshot. In Player, Space pauses the whole scene.

To change only the artwork, write `select-id hull` and `fill 4C66A4` on separate lines in target/hull.recipe. Run `target/debug/vetorim-studio --edit target/my-port.json target/hull.recipe target/blue-port.json`. Repeat the build and replay with the new drawing and a fresh output. All 30 checks should still pass. For a behavior change, copy the VTS file, remove `light.visible = true;` from dusk and attach that copy instead. Switch off the lamp before sunset to see the difference. The original replay expects automatic lighting.

## Play and edit Sunvault

Start from a debug build. Run these commands from the workspace root with fresh output paths.

```text
target/debug/vetorim-studio --edit examples/empty.json examples/sunvault.recipe target/my-vault.json
target/debug/vetorim-studio target/my-vault.json --script examples/sunvault.vts
target/debug/vetorim-cli web target/my-vault.json --script examples/sunvault.vts target/my-vault-web
```

Press Space in Studio. The filled symbols above the door indicate active switches. Click the circle and triangle, leave the diamond off and press the green arrow. A wrong combination clears all switches. Watch the door slide right and click the star while uncovered to win. Changing any switch closes the door. Press R to try again.

To reskin the door, put `select-id gate` and `fill 4559A4` on separate lines in target/color.recipe. Run `target/debug/vetorim-studio --edit target/my-vault.json target/color.recipe target/blue-vault.json`. Open the new drawing with the same script. The moving ornament follows its parent. To change the puzzle instead, edit the condition in a copy of sunvault.vts and update the clue in the drawing to match.

## Language profile and compilation targets

Use [ECMA-262 edition 5.1](https://262.ecma-international.org/5.1/) as a semantic reference for the planned expression subset. Vetorim adds nominal scene types, explicit declarations, mandatory semicolons, classes and compile-time checks. VS8 implements typed event signatures, member calls, private Boolean and int fields and one optionally compound Boolean condition per handler. There is no claim of full ECMAScript compatibility.

For subsequent expression support adopt binary64 Number arithmetic, UTF-16 String values, Boolean predicates, strict equality (section 11.9.6), left-to-right evaluation and short-circuit logical operators. Require operands of declared types. Reject implicit string and numeric coercion, truthiness, loose equality, untyped fields, eval and dynamic property creation. Require explicit conversions. Keep scene handles distinct from data values. Check a program once before lowering to either the native bytecode or a web application with HTML, CSS and JavaScript. The browser runtime must consume structured instructions without executing source strings.

## Proposed language and component model

This historical VS8 roadmap includes features now implemented in limited form. Use the [current workflows](workflows.md) and the individual component sections for supported syntax and limits.

| Layer | Owner | Proposed interface |
| --- | --- | --- |
| Visual composition | Studio | Stage, nested Sprite instances, MovieClip symbols and tracks. Publish named instance slots for script binding. |
| UI | Studio and component library | Extend VS37 Button with focus and add Label, TextInput and Slider with typed properties and change events. Keep layout and skins in the document. |
| Images and characters | Asset library | Image references a decoded asset. Character composes named clips and poses. Controllers select animation states. |
| Media | Asset library and host | Audio and Video expose playback, position, completion and errors through validated asset handles. Audio may be nonvisual. |
| Behavior | Vetorim Script | General expressions, nested conditions, user-defined method calls and event payloads. |
| Scheduling | Runtime | Scene entry, frame updates, input, timers and media completion use a documented order and bounded work per frame. Dispose listeners when a scene unloads. |

Preserve the separation by storing asset IDs and instance bindings in project data. Scripts should receive typed handles through the scene boundary. A future Studio workspace should show the stage, hierarchy, component inspector, script editor, diagnostics and live preview together. Design-time edits must stay independent of transient runtime state. A later bytecode revision must specify allocation bounds, type validation and old Player rejection before introducing dynamically allocated values.

## Export an offline browser application

Press F6 in Studio during editing or preview. Windows also offers File → Export for web. Studio chooses the first unused folder from web-1 through web-9999 in its launch directory. Check the status for the resulting path. A failed write can leave a partial folder. Retry with F6 to use a new folder.

The export compiles the current drawing and the accepted script snapshot. If you changed the script, press F5 and check for errors before exporting. Runtime counters, paused positions and watch selections stay in Studio. The page starts a fresh session. Save the visual source separately with S.

Build the workspace and run these commands with target/debug on PATH. Choose a new folder for every export.

```text
vetorim-cli web examples/flight.json --script examples/flight.vts target/Flight-Web
vetorim-cli web examples/fireflies.json target/Fireflies-Web
vetorim-cli web examples/orbit.vplay target/Orbit-Web
```

Open index.html and keep style.css and player.js beside it. The JavaScript contains the compiled scene and a small interpreter. No source parsing, dynamic evaluation or network is required. Click the stage, use arrow bindings where assigned, press Space to pause or R to restart. The current target assumes modern Canvas 2D, Path2D and JavaScript support. Test the intended browser before distribution.

From a debug workspace build, run `python -B tests/web.py --node node` with Node 22 to check 507 logic assertions across 27 projects plus 18 generated panel checks, 56 Button checks and nine simulated button colors, 103 Scoreboard checks and 45 simulated lamp samples, 41 Boolean equivalence checks, 21 live integer update and boundary checks, fifteen live integer comparison checks, twelve early-return checks, six status checks, five signed arithmetic boundary checks, 480 Starlock grid checks, 29 edited-game checks, 29 explicit controller reference checks, five overlap boundary checks, five movement boundary checks, thirty generated-controller checks, eight integer comparison checks, twelve overlapping-layer checks, two signed overflow scenarios and 18 invalid replay assertions. The in-memory host simulates input, path hits and 119 opaque fill samples across the dashboard projects. Nine additional negative checks cover malformed samples, transparency and mismatched colors. Node does not rasterize the scene or verify layout. Generate a browser suite with `python -B tests/web.py --pages target/web-check` and open its index.html. The W7 dashboard runs 27 projects in sequence and expects 670 assertions. The validator also accepts W6 reports with 24 projects and 464 assertions and original W4 reports with 22 projects and 383 assertions. The suite label, order and counts must match a single version. A missing reply after 15 seconds fails that project and advances the queue. Open a project link to inspect its diagnostic page. Use Save JSON report after the last case. From the workspace run `python -B tests/web.py --report path/to/vetorim-web-report.json`. Exit 0 means all reported assertions passed, 1 means a consistent report with failures and 2 means an invalid or unreadable report. The offline validator accepts UTF-8 files up to 256 KiB and checks counts and consistency only. It cannot establish which browser or build produced a file. Each passing project contributes its full expected count. Failed projects contribute zero. Reload the index to repeat the suite. Controls restarts before its 18 input checks and again before graphics. Expect pass-46 for Controls, pass-139 for Scoreboard and pass-21 for Bonus. All thirteen editable kit projects, including Hold (pass-19), Capacity (pass-16), Starlock (pass-40) and Tidepost (pass-42), restart after their logic checks and read Canvas RGBA at the same coordinates used by the native graphics replays. The --browser option runs a local Chromium executable in headless mode where supported.

## Reusable components

Use the VS66 Windows workspace. Open `target/debug/vetorim-studio examples/empty.json` and choose File → Insert component. Select examples/probe.vcomp twice. Each copy contains a moving probe with a port and lens. The second root starts 24 pixels farther right and down. In Preview click the left side of the first probe to pause it. The second continues. Return to Design, select a root in Layers and drag it to position the group. Ctrl+Z undoes one insertion or edit. Save the drawing with S or export both targets with F11.

To build your own library, select a root and choose File → Save selection as component. Pick a fresh .vcomp filename in a folder you manage. The copy keeps descendants, paint order, motion and self-contained click actions. It omits the surrounding scene, external controller and global key bindings. References outside the group are rejected. A scene with an attached controller accepts visual components without inline click actions. Insertion generates fresh IDs and selects the root. Editing a copy leaves the library file and other copies unchanged. P44 predates the library.

From the workspace root use fresh output names.

```powershell
target/debug/vetorim-studio --insert-component examples/empty.json examples/probe.vcomp One.json
target/debug/vetorim-studio --insert-component One.json examples/probe.vcomp Pair.json
target/debug/vetorim-cli check Pair.json
target/debug/vetorim-cli build Pair.json Pair.vplay
target/debug/vetorim-cli web Pair.vplay PairWeb
```

## Syntax highlighting and diagnostics

In the VS65 Windows workspace open `target/debug/vetorim-studio examples/starlock.json --script examples/grid-formulas.vts`. Choose Script or press F4. Keywords, types, decimal numbers and comments use distinct colors. Remove a semicolon and choose Check script. Read the diagnostic above the editor and look for the red mark at the reported position. The next edit clears the mark. Restore the semicolon and check again before choosing Save project copy. Cancel leaves the accepted controller unchanged. Colors are a reading aid. The compiler decides validity. Selected text and non-ASCII characters retain their native styling. Highlighting skips rows over 65535 UTF-16 units and drafts over 131072 units. The compiler still enforces the 65536-byte script limit. P44 predates the color overlay.

## Edit a controller in Windows Studio

Use a VS31 or newer Windows build. The P29 preview predates this editor. Open Flight with Dispatch as above, select the badge and press F4 in design mode, or use File → Edit controller copy. The editor opens the last accepted text at the selected handler, falling back to the first line if the link or selection is missing. Reload external changes with F5 and return to design mode with Space before editing.

Replace `clicks++;` with `clicks += 3;` and choose Save project copy. Studio validates the controller against the current drawing. Parser diagnostics use one-based lines and character columns. CRLF, LF and CR each count as one line break. On error, correct the returned text or press Esc to discard it. A write failure may leave an incomplete directory. Existing files remain untouched. A successful save creates a new numbered project-N.vproj in the draft directory with scene.json and controller.vts. Text uses LF line endings. Studio attaches the new controller and keeps the drawing history and dirty flag. S still saves the visual source separately. Reopen the new project to work from both saved files.

In the P44 Windows kit or a VS53 Windows workspace build open a scripted project and press F4 in design mode. Select Check script to compile the draft against the current drawing. A missing layer or syntax error appears above the editor. A source location moves the caret to the error. Successful validation keeps the draft open without creating files or changing playback. Editing clears the result. Choose Save project copy to validate again and attach the new controller, or Esc to discard the draft. P40 and P41 predate Check script.

In the VS52 Windows workspace build, press F4 in design mode. If Save project copy reports a compiler location, the editor reopens your draft with the caret at that line and column. For example, type `/* note */ broken` on the first line in place of the class declaration. The caret returns to the b in broken. Press Esc to discard this test. A diagnostic without a source location returns to the start. P40 and the P41 source ZIP use line-only navigation.

Press Space and click the basket to see the counter reach 3. F5 now reloads the new controller. Keep scripts within the compiler size limit. If a paste exceeds the native control limit, copy your work elsewhere and cancel.

## Verify edited exports in a browser

Double-click VerifyBrowsers.cmd to build offline, test both installed browsers and compare new reports against a single fresh export set. The Windows pair requires Chrome in Program Files and Edge in Program Files (x86). Status.cmd shows progress. A failed browser leaves the other browser eligible for independent checks. A partial run cannot pass the pair. The existing BrowserCheck.cmd remains available for a single browser.

Once published to the public AndreMurtaX/vetorim main branch with Actions enabled, the VS67 workflow runs on pushes to main. Inspect the job for the intended commit and both JSON records. A skipped job, an unavailable graphics adapter or a missing report leaves acceptance pending. The two reviews remain separate. No local listener or scheduled task is required.

Run BrowserCheck.cmd from the Windows workspace with Rust, cached Cargo dependencies, Python, Node 22 and Chrome or Edge installed. The launcher builds offline, prefers Chrome in Program Files and uses Edge if Chrome is absent. For another installed Chromium path, build the debug workspace and run `python -B tests/templates.py --browser "C:\path\to\browser.exe"`. Each launch has a 15-second timeout. Keep browser security settings unchanged.

Expect six passes totaling 92 assertions. Two independent component instances and retimed Orbit contribute four each. Starlock contributes 40 and Tidepost 42 including 22 Canvas pixel reads across the two projects. The edited versions check one changed behavior each, a reversed arrow binding and a lamp that turns off at dusk. The suite drives synthetic DOM events on a deterministic clock. It does not assess manual interaction or performance.

A successful run writes a fresh target/VS67-*.json with UTC time, executable name, full product version, browser user agent, counts and SHA-256 digests of exported files and check scripts. The executable version is read before and after testing because the browser user agent may show only the major version. Treat reports as local evidence, not signed attestations. A failure does not invalidate or replace an older report. Check the current output path. Without --browser the template suite only exercises Player and Node and creates no browser report. Run `python -B tests/templates.py --verify-report target/VS67-NAME.json` using the actual filename to compare the six results with newly generated files. A match checks consistency only. It cannot authenticate a browser run.

To compare two saved reports with the same fresh exports, repeat the option with the actual paths, for example `python -B tests/templates.py --verify-report target/VS67-FIRST.json --verify-report target/VS67-SECOND.json`. The comparison prints report identities only after every file matches. Check the executable and version for each run. Repeating a file gives no additional browser coverage.

## Group playback

In [Duplex](../examples/duplex.vts), a group is a Sprite with an optional local motion. Declare it as a MovieClip if you also need its single-track controls. Use `west.playTree()`, `west.pauseTree()` and `west.resetTree()` in a handler. Each accepts zero arguments. The linker requires a group. Calls affect the group and every nested track, including hidden layers. Play resumes all local clocks, including those initially paused. Pause keeps their time and direction. Reset stops each clock at zero in forward direction. Static members have no clock. Script variables, timers, visibility and other instances are untouched. The operation is immediate. Later statements may change individual tracks.

Run `vetorim-studio examples/duplex.json --script examples/duplex.vts` and press Space. Left starts the left pair, Right starts the right pair. Each pair has its own Play, Pause and Reset controls. Use R in Player to restore both original autoplay settings.

## One-shot scene scripts

Use `sun.addEventListener(Event.AT_FRAME, rise, 50);` with `private function rise(event:Event):void` in [Daybreak](../examples/daybreak.vts). Frame 1 occurs after 20 ms of scene time. Frame 50 occurs after one second. The last supported index is 180000. Pass an integer constant expression. Each source accepts one listener. The eight timed listener slots include frame cues, recurring frames and timers. Buttons and keyboard bindings cannot host a timed listener.

A cue runs once per scene run, even on a hidden source. Pausing the scene freezes its clock. Stopping a group or a clip only affects motion. Scene restart arms cues again. A preview seek restarts the scene and replays cues through the requested time. Simultaneous events follow drawing order. A finished game suppresses further events, including at its deadline. Periodic callbacks keep their 250-tick limit per advance. One-shot cues beyond that limit still run in time order.

## Frame labels

Give a one-shot cue a fourth argument such as `sun.addEventListener(Event.AT_FRAME, rise, 50, "Sunrise");`. Use a String literal or private String constant. Names are case-sensitive and unique in the scene. Use 1 to 24 ASCII letters, digits or underscores, starting with a letter. Omit the argument for an unnamed cue.

In Studio preview press Page Down or Page Up to jump between labeled instants. The inspector restarts and advances through that time, then pauses. Cues at a shared time have separate stops in layer order. Each stop shows the result of every handler at that time. Cues at or after a deadline are excluded. Seeking discards live input history and retains the 250-tick periodic catch-up limit. Labels travel with the exported program. The navigation keys are for Studio only.

## Switching scenes with SceneGroup

Declare a top-level drawing group as `public var fjord:SceneGroup;` in the controller. Call `fjord.activate();` in a handler to switch to it. The first SceneGroup field starts active. Switching again to the same scene preserves its state. Restart selects the first scene and resets playback.

Inactive scene trees stop receiving pointer and key input and freeze their motion tracks. They keep local visibility flags and resume on return. Timers, frame cues and controller variables remain global. Objects outside the declared trees are shared. Activation preserves paint order. Design mode displays the original drawing, so use the layer list to select overlapping objects. The ordered `scene_groups` list belongs to linked output only.

Try [Outpost](../examples/outpost.vts) with [its drawing](../examples/outpost.json). Use Left and Right to select Dunes and Fjord. Click the moving moon or press Up in Dunes and Down in Fjord to increase the corresponding counter.

## Label

Bind an existing vector text layer by ID with `public var status:Label;`. Inside a handler, write `status.text = "ON";`. Use a String literal or String constant with 1 to 48 characters, including at least one visible glyph. Supported characters are uppercase A through Z, digits, spaces and `.,!?:+-/`. Mutable String fields, concatenation and reading the text property are outside this increment.

The lettering stretches to the original box and keeps its color, transform and parent. Only painted spans receive clicks. A replacement affects that instance until another assignment or restart. The drawing remains unchanged. Each distinct replacement per target counts against the 32768 sample budget. See [Switchboard](../examples/switchboard.vts).

## CheckBox

Use a static clickable vector shape for the box and a separate static Sprite mark painted above it. The mark must be a direct child with no children, listener, motion or key of its own. Each CheckBox requires one click listener and one unique mark. Add a passive caption as another child to extend the click area.

```actionscript
public var grid:CheckBox;
public var gridTick:Sprite;
```

In the constructor, call `grid.bindMark(gridTick);` and `grid.addEventListener(MouseEvent.CLICK, change);`. For keyboard access add `grid.bindKey(Keyboard.LEFT);`. Reuse the handler across controls.

```actionscript
private function change(event:MouseEvent):void {
    event.currentTarget.checked = !event.currentTarget.checked;
}
```

The handler decides whether to toggle. Read `grid.checked` in a condition or assign true or false. The state is the local visibility of the mark, initially true on startup and restart. Hiding an ancestor preserves the state. Setting `grid.enabled = false;` blocks pointer and key activation. See [Overlays](../examples/overlays.vts) for two independent controls.

## RadioButton

Declare two or more static RadioButton fields and a distinct Sprite mark for each. Each mark must be a static passive leaf drawn after its parent control. In the constructor, use the second argument of bindChoice to identify the initially selected button. That button must reference itself. Binding order does not affect selection.

```actionscript
slow.bindChoice(slowDot, slow);
fast.bindChoice(fastDot, slow);
slow.addEventListener(MouseEvent.CLICK, choose);
fast.addEventListener(MouseEvent.CLICK, choose);
```

Share a click handler and read the Boolean selected property to ignore repeated choices.

```actionscript
private function choose(event:MouseEvent):void {
    if (event.currentTarget.selected) { return; }
    event.currentTarget.select();
}
```

Use `fast.select();` to select from another handler. A group always has one locally selected mark. Assigning visibility to a radio mark is invalid. Ancestor visibility can hide a selection. Disabling a button blocks pointer and key activation and keeps its current selection. Restart restores the initial choice. See [Presets](../examples/presets.vts).

## ComboBox

Use a static clickable shape for a ComboBox. Give it two direct children, a passive vector text Label for the caption and a static group declared as Sprite for the list. Paint both the caption and group after their owner. Give the group at least two static clickable option shapes drawn after it. Option buttons may carry child lettering. Keep the list free of listeners and shortcuts. The drawing displays all options for editing. Playback starts with the list closed.

```actionscript
public var theme:ComboBox;
public var themeList:Sprite;
public var themeValue:Label;
public var iceRow:Button;
public var sunRow:Button;
```

In the constructor bind `theme.bindList(themeList, themeValue);` and add click handlers for the header and each option. The header toggles `theme.expanded = !theme.expanded;`. A row handler calls `theme.choose("ICE");` to update the caption and close the list. Read expanded in a condition to test the local open state. The caption accepts the same constant lettering as Label. Scripts supply the caption and any application state, such as an integer index. The component does not infer a value from the row drawing. Opening another list leaves this one unchanged. Restart closes lists and restores authored captions.

See [Weather Desk](../examples/weatherdesk.vts). Left opens or closes Theme and Up chooses Ice when open. Right toggles Wind and Down chooses High when open. Click any visible row to select it.

## Slider

Use a static rectangular Slider track and a passive Sprite thumb painted after it. The thumb must be a direct leaf child with local x zero, no rotation, unit scale and a height that fits within the track. Reserve at least 100 local pixels of travel after subtracting the thumb width. Move or transform the track to place the control.

```actionscript
public var speed:Slider;
public var speedKnob:Sprite;
public var pace:int = 0;
```

In the constructor call `speed.bindThumb(speedKnob);` and `speed.addEventListener(MouseEvent.CLICK, changeSpeed);`. A press sets the position before calling the listener. A drag calls the listener again for each change of the rounded percentage. Pointer motion past the track clamps at either end. Release ends the drag.

```actionscript
private function changeSpeed(event:MouseEvent):void {
    pace = event.currentTarget.value;
}
```

Assign an integer literal or int constant from 0 to 100 with `speed.value = 25;`. This moves the thumb without firing a click. Read the value directly into a scalar int field. Restart restores zero. The enabled property controls user input. Use `drag 450 170 780 200` in a Player replay to press at the first stage point, move to the second and release. See [Mixer](../examples/mixer.vts).

## TextInput

Create a static rectangle and a passive child text layer containing a single hyphen. Paint the child after its parent. Declare the rectangle as TextInput and the child as Label. In the constructor call `pilot.bindText(pilotCaption);` and `pilot.addEventListener(Event.SUBMIT, savePilot);`. The input owns its caption and accepts no arrow binding.

```actionscript
private function savePilot(event:Event):void {
    pilotName = event.currentTarget.text;
    pilotSize = pilotName.length;
}
```

Declare pilotName as a String field and pilotSize as an int. Click the field to edit. Use A through Z, digits and spaces, up to 12 characters. Letters display in uppercase. Backspace removes the last character. Enter submits and releases focus. Escape or clicking elsewhere keeps the draft without submitting. A plus indicates focus and a hyphen represents a blank field. Neither belongs to the returned string. Restart clears drafts. The enabled property blocks input when false.

This is a short game input for names or codes. There is no clipboard, IME or cursor navigation. In a replay, use `type R_S` for R, space and S, then `backspace`, `submit` or `escape`. See [Manifest](../examples/manifest.vts).

## Image

An Image is a group of one or more passive rectangle leaves painted after their parent. Give the group a click listener and move it as one object. Clicks on the runs reach the group. The group itself has no painted surface. See [Lagoon](../examples/lagoon.vts).

```text
public var image1:Image;
```

Studio chooses the first free image number and reserves its Run prefix. Use the actual group ID when binding a controller. Import accepts opaque 24-bit BI_RGB with a 40-byte header, no palette, offset 54, exact file length and dimensions from 1 to 64 pixels. Both scan directions work. Each horizontal color run uses one rectangle. The group and these rectangles count toward the 512-object scene limit. Detailed photographs usually exceed this budget. Use small pixel art. There is no runtime file loading or texture API.

## Audio

Attach audio to a display object before linking its controller. Studio accepts a canonical 44-byte RIFF/WAVE header with a 16-byte PCM format chunk followed directly by the data chunk. Use 8000 Hz unsigned 8-bit mono PCM, one to 8000 samples per cue and 32000 per scene. The optional object field `pcm8` holds integer samples in 0..255 with silence at 128. Use `vetorim-studio --attach-wav drawing.json vent effect.wav new.json` to replace the cue in a new drawing. The drawing, project and exported players include the samples.

Declare `public var vent:Audio;` and call `vent.play();` or `vent.stop();` in a listener. See [Airlock](../examples/airlock.vts). There is one shared effects channel. Play starts from sample zero and replaces any previous sound. Stop cuts off the channel even if another object started it. The last command in a native update or web draw wins. Restart and leaving preview stop playback. A one-shot already playing runs to completion during pause. No looping, mixing, seeking or streaming is provided.

Windows Studio and Player use the default sound device. Web Audio may require user interaction. Headless replays and non-Windows native hosts stay silent. Script effects and counters are independent of audio hardware.

## Video

Declare `public var video1:Video;` using the group ID printed by Studio. Call `video1.play();` to start or resume, `video1.pause();` to hold the frame and its elapsed fraction, or `video1.reset();` to stop at the first frame. Play while running leaves the clock alone. Restart restores the stopped first frame. See [Scanline](../examples/scanline.vts).

A Video is a group with `video_frame_ms` between 20 and 60000. Its 2 to 64 direct child groups are frames in paint order. Each frame contains passive rectangle leaves. Edit their colors and geometry while retaining the group structure. Attach click handlers to the root. Frame selection controls rendering and hit testing. Visibility assigned by script is a separate restriction. Playing videos loop while their scene is active, including when manually hidden.

Import with `vetorim-studio --import-video base.json output.json 200 first.bmp second.bmp`. The same BMP restrictions as Image apply. Use equal dimensions and list files in playback order. Leave room in the 512-object scene for one Video group, one group per frame and all color runs. The resulting silent sequence is self-contained. There is no MP4, GIF, compressed video or synchronized soundtrack support.
