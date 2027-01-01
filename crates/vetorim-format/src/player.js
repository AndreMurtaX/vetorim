// Scene and normalized contours are serialized by the exporter.
const canvas = document.querySelector("canvas");
const ctx = canvas.getContext("2d");
const statusLine = document.getElementById("status");
const pauseButton = document.getElementById("pause");
const layers = scene.objects;
const byId = new Map(layers.map(o => [o.id, o]));
const videos = new Map();
for (const root of layers) {
    if (!root.video_frame_ms) continue;
    const frames = layers.filter(child => child.parent === root.id);
    const video = {root, frames, time:0, playing:false};
    videos.set(root.id, video);
    for (const frame of frames) frame.video = video;
}
const inputCaptions = new Map(scene.text_inputs ?? []);
const inputValues = new Map();
let focusedInput = null;
function paintInput(id) {
    let value = inputValues.get(id) ?? "";
    if (id === focusedInput) value += "+";
    else if (!value.trim()) value += "-";
    const label = byId.get(inputCaptions.get(id));
    const width = value.length*6-1;
    const spans = [];
    for (let i=0; i<value.length; ++i) {
        for (const [l,t,r,b] of contours.keyboard[value[i]] ?? []) {
            spans.push([(i*6+l*5)/width,t,(i*6+r*5)/width,b]);
        }
    }
    label.path = path(label,spans);
}
function blurInput() {
    const id = focusedInput;
    focusedInput = null;
    if (id) paintInput(id);
}
function typeInput(key) {
    const id = focusedInput;
    let value = inputValues.get(id) ?? "";
    if (key === "Enter" || key === "Escape") {
        blurInput();
        if (key === "Enter") execute(byId.get(id).code);
        else draw();
        return;
    }
    if (key === "Backspace") value = value.slice(0,-1);
    else if (value.length < 12 && /^[a-zA-Z0-9 ]$/.test(key)) value += key.toUpperCase();
    inputValues.set(id,value);
    paintInput(id);
    draw();
}
const sliderThumbs = new Map(scene.sliders ?? []);
let sliderDrag = null;
let suppressSliderClick = false;
function setSlider(track,value) {
    const thumb = byId.get(sliderThumbs.get(track.id));
    track.sliderValue = value;
    thumb.shiftX = Math.round((track.size.x-thumb.size.x)*value/100);
    for (const layer of layers) layer.world = null;
}
function positionSlider(track,x,y) {
    const pose = world(track);
    if (!pose.matrix || !pose.visible || !pose.enabled || paused || finished()) return false;
    const [a,b,c,d,tx,ty] = pose.matrix;
    const local = (d*(x-tx)-c*(y-ty))/pose.det;
    const width = byId.get(sliderThumbs.get(track.id)).size.x;
    const value = Math.min(100,Math.max(0,Math.round((local-width/2)*100/(track.size.x-width))));
    if (value === track.sliderValue) return false;
    setSlider(track,value);
    return true;
}
const sceneGroups = new Set(scene.scene_groups ?? []);
const sceneOwners = new Map();
let activeScene = scene.scene_groups?.[0];
if (sceneGroups.size) {
    for (const layer of layers) {
        let root = layer;
        while (root.parent) root = byId.get(root.parent);
        if (sceneGroups.has(root.id)) sceneOwners.set(layer, root.id);
    }
}
function onStage(layer) {
    return !sceneOwners.has(layer) || sceneOwners.get(layer) === activeScene;
}
const groupTracks = new Map();
for (const layer of layers) {
    if (!layer.motion) continue;
    for (let node = layer; node; node = byId.get(node.parent)) {
        if (node.shape !== "group") continue;
        if (!groupTracks.has(node.id)) groupTracks.set(node.id, []);
        groupTracks.get(node.id).push(layer.motion);
    }
}
const goal = scene.collection_goal ?? layers.filter(o => o.code?.op === "collect").length;
const collected = new Set();
const hidden = new Set();
const disabled = new Set();
const flags = new Map();
const texts = new Map();
function fitsText(value) {
    let bytes = 0;
    for (const character of value) {
        const cp = character.codePointAt(0);
        bytes += cp <= 127 ? 1 : cp <= 2047 ? 2 : cp <= 65535 ? 3 : 4;
        if (bytes > 1024) return false;
    }
    return true;
}
const numbers = new Map();
const numericBuffer = new DataView(new ArrayBuffer(8));
function binary64(words) {
    numericBuffer.setUint32(0, words[0]);
    numericBuffer.setUint32(4, words[1]);
    return numericBuffer.getFloat64(0);
}
const counters = new Map();
const publicCounters = [...new Set(layers.flatMap(o => (o.code?.counters ?? [])
    .filter(field => field.public).map(field => field.name)))].sort();
let elapsed, paused, last;

function path(o, pose) {
    const p = new Path2D();
    const {x: w, y: h} = o.size;
    if (o.shape === "rect") p.rect(0, 0, w, h);
    else if (typeof o.shape === "object" && typeof o.shape.text === "string") {
        for (const [l,t,r,b] of pose ?? contours.lettering[layers.indexOf(o)]) {
            p.rect(l*w,t*h,r*w-l*w,b*h-t*h);
        }
    }
    else if (o.shape === "ellipse") p.ellipse(w/2, h/2, w/2, h/2, 0, 0, 2*Math.PI);
    else {
        if (o.shape === "triangle") {
            p.moveTo(Math.floor(w/2), 0);
            p.lineTo(0, h);
            p.lineTo(w, h);
        } else {
            const points = pose ?? (typeof o.shape === "string" ? contours[o.shape] : contours.paths[layers.indexOf(o)]);
            points.forEach(([x,y], i) => {
                if (i === 0) p.moveTo(x*w, y*h);
                else p.lineTo(x*w, y*h);
            });
        }
        p.closePath();
    }
    return p;
}

for (const o of layers) {
    if (o.motion?.shape_target) {
        o.poses = contours.morphs[layers.indexOf(o)].map(points => path(o, points));
        o.path = o.poses[0];
    } else o.path = o.shape === "group" ? null : path(o);
    if (!o.motion) continue;
    const m = o.motion;
    const zero = {x: 0, y: 0};
    m.points = [zero, m.delta, ...(m.waypoints || []), zero];
    const weights = m.weights || [];
    m.spans = weights.length && !weights.every(v => v === weights[0])
        ? weights : Array(m.points.length - 1).fill(1);
    m.total = m.spans.reduce((a,b) => a+b, 0);
}

function sample(m) {
    let t = m.time * m.total;
    let i = 0;
    while (t >= m.spans[i] * m.period_ms) {
        t -= m.spans[i++] * m.period_ms;
    }
    const phase = t / (m.spans[i] * m.period_ms);
    const round = value => Math.sign(value) * Math.round(Math.abs(value));
    if (m.easing !== "linear" && m.points.length === 3 && m.total === 2) {
        const k = 0.5 - 0.5 * Math.cos(m.time / m.period_ms * (2*Math.PI));
        return {x: round(k*m.delta.x), y: round(k*m.delta.y)};
    }
    const k = m.easing === "linear" ? phase : 0.5 - 0.5 * Math.cos(phase*Math.PI);
    const a = m.points[i], b = m.points[i+1];
    return {x: round(a.x+(b.x-a.x)*k), y: round(a.y+(b.y-a.y)*k)};
}

function compose(o, parent, x, y) {
    if (!parent) return {};
    const [a,b,c,d,tx,ty] = parent;
    const angle = (o.rotation % 360 + propertySample(o.motion, o.motion?.rotation_keys, 0, 1)) % 360;
    const radians = angle * (Math.PI / 180);
    const [sin,cos] = angle === 0 ? [0,1] : angle === 90 || angle === -270 ? [1,0]
        : Math.abs(angle) === 180 ? [0,-1] : angle === -90 || angle === 270 ? [-1,0]
        : [Math.sin(radians), Math.cos(radians)];
    const u = cos*o.scalex, v = sin*o.scalex, w = -sin*o.scaley, z = cos*o.scaley;
    const A = a*u+c*v, B = b*u+d*v, C = a*w+c*z, D = b*w+d*z;
    const X = a*x+c*y+tx, Y = b*x+d*y+ty;
    const scale = Math.max(1,Math.abs(A),Math.abs(B),Math.abs(C),Math.abs(D));
    if (!(scale <= 1024 && Math.abs(X) <= 16777216 && Math.abs(Y) <= 16777216)) return {};
    const result = {x:Math.round(X), y:Math.round(Y)};
    const det = A*D-B*C;
    if (Math.abs(det) <= 1e-12*scale*scale) return result;
    result.matrix = [A,B,C,D,X,Y];
    result.det = det;
    const extent = (p,q,t) => {
        const i = p*o.size.x, j = q*o.size.y;
        return [Math.min(t,i+t,j+t,i+j+t),Math.max(t,i+t,j+t,i+j+t)];
    };
    [result.left,result.right] = extent(A,C,X);
    [result.top,result.bottom] = extent(B,D,Y);
    return result;
}

function propertySample(m, keys, rest, unit) {
    if (!keys) return rest/unit;
    const time = m.time * 1000;
    let left = 0, a = rest;
    for (let i = 0; i <= keys.length; i++) {
        const right = (i === keys.length ? 1000 : keys[i][0]) * m.period_ms;
        const b = i === keys.length ? rest : keys[i][1];
        if (time < right) return ((right-time)*a + (time-left)*b) / ((right-left)*unit);
        left = right;
        a = b;
    }
    return rest/unit;
}

function world(o) {
    if (o.world) return o.world;
    const parent = o.parent ? world(byId.get(o.parent)) : {matrix:[1,0,0,1,0,0],visible:true,enabled:true,alpha:1};
    const offset = o.motion ? sample(o.motion) : {x:0,y:0};
    const result = compose(o,parent.matrix,o.pos.x+offset.x+Math.round(o.shiftX),o.pos.y+offset.y+Math.round(o.shiftY));
    result.alpha = parent.alpha * (o.alpha * propertySample(o.motion, o.motion?.opacity_keys, 100, 100));
    result.enabled = parent.enabled && !disabled.has(o.id);
    const current = !o.video || o.video.frames[Math.floor(o.video.time / o.video.root.video_frame_ms)] === o;
    result.visible = current && onStage(o) && parent.visible && !hidden.has(o.id) && !collected.has(o.id);
    o.world = result;
    return result;
}

function won() { return goal > 0 && collected.size === goal; }
function timeout() { return elapsed >= (scene.time_limit_ms ?? Infinity); }
function finished() { return won() || timeout(); }

let audioContext, playingSound, soundCommand;
function flushSound() {
    if (soundCommand === undefined) return;
    const samples = soundCommand;
    soundCommand = undefined;
    try {
        if (playingSound) {
            playingSound.stop();
            playingSound.disconnect();
            playingSound = null;
        }
        if (!samples || !window.AudioContext) return;
        audioContext ??= new window.AudioContext();
        if (audioContext.state === "suspended") audioContext.resume().catch(() => {});
        const buffer = audioContext.createBuffer(1, samples.length, 8000);
        const channel = buffer.getChannelData(0);
        for (let i=0; i<samples.length; ++i) channel[i] = (samples[i]-128)/128;
        const source = audioContext.createBufferSource();
        source.buffer = buffer;
        source.connect(audioContext.destination);
        source.start();
        playingSound = source;
        source.onended = () => {
            if (playingSound === source) playingSound = null;
        };
    } catch {
        playingSound = null;
    }
}
function draw() {
    flushSound();
    ctx.fillStyle = scene.background;
    ctx.fillRect(0, 0, 900, 540);
    for (const o of layers) o.world = null;
    for (const o of layers) {
        const {matrix,visible} = world(o);
        if (!visible || !matrix || !o.path) continue;
        if (o.poses) {
            const {time,period_ms} = o.motion;
            const phase = Math.min(time,period_ms-time);
            o.path = o.poses[Math.floor((phase*128 + Math.floor(period_ms/2))/period_ms)];
        }
        ctx.setTransform(...matrix);
        ctx.globalAlpha = Math.round(o.world.alpha * 255) / 255;
        if (o.gradient) {
            const horizontal = o.gradient.axis === "horizontal";
            const fill = ctx.createLinearGradient(0, 0, horizontal ? o.size.x : 0, horizontal ? 0 : o.size.y);
            fill.addColorStop(0, o.color);
            fill.addColorStop(1, o.gradient.end);
            ctx.fillStyle = fill;
        } else {
            ctx.fillStyle = o.color;
        }
        ctx.fill(o.path);
    }
    ctx.globalAlpha = 1;
    ctx.resetTransform();
    const label = won() ? "You win!" : timeout() ? "Time up!" : paused ? "Paused" : "Playing";
    const score = goal ? " · " + collected.size + "/" + goal : "";
    const left = scene.time_limit_ms ? " · " + ((scene.time_limit_ms-elapsed)/1000).toFixed(2) + " s" : "";
    const values = publicCounters.map(name => " · " + name + ": " + counters.get(name)).join("");
    const text = label + score + left + values;
    if (statusLine.textContent !== text) statusLine.textContent = text;
    pauseButton.disabled = finished();
    if (pauseButton.textContent !== (paused ? "Resume" : "Pause"))
        pauseButton.textContent = paused ? "Resume" : "Pause";
}

function restart() {
    for (const video of videos.values()) Object.assign(video, {time:0, playing:false});
    soundCommand = null;
    activeScene = scene.scene_groups?.[0];
    elapsed = 0;
    last = Math.floor(performance.now());
    paused = false;
    collected.clear();
    focusedInput = null;
    inputValues.clear();
    sliderDrag = null;
    for (const id of sliderThumbs.keys()) byId.get(id).sliderValue = 0;
    hidden.clear();
    for (const list of scene.combo_lists ?? []) hidden.add(list);
    for (const group of scene.radio_groups ?? []) for (const mark of group.slice(1)) hidden.add(mark);
    disabled.clear();
    flags.clear();
    texts.clear();
    numbers.clear();
    counters.clear();
    for (const o of layers) {
        if (o.shape.text !== undefined) o.path = path(o);
        o.rotation = o.angle ?? 0;
        o.scalex = (o.scale_x_percent ?? 100) / 100;
        o.scaley = (o.scale_y_percent ?? 100) / 100;
        o.alpha = (o.opacity ?? 100) / 100;
        o.shiftX = o.shiftY = 0;
        for (const field of o.code?.texts ?? []) texts.set(field.name, field.initial);
        for (const field of o.code?.numbers ?? []) numbers.set(field.name, binary64(field.initial));
        for (const field of o.code?.counters ?? []) counters.set(field.name, field.initial);
        for (const field of o.code?.flags ?? []) flags.set(field.name, field.initial);
    }
    for (const o of layers) if (o.motion) {
        Object.assign(o.motion, {time:0, running:o.motion.playing, reversed:false});
    }
    draw();
}

const timed = layers.filter(o => o.code?.every_ms || o.code?.at_frame);
const frameTimes = timed.filter(o => o.code.at_frame).map(o => o.code.at_frame * 20);
function advance(ms) {
    if (paused || finished() || ms <= 0) return;
    ms = Math.min(ms, (scene.time_limit_ms ?? Infinity) - elapsed);
    if (timed.length) {
        for (let tick = 0; tick < 250 + frameTimes.length; tick++) {
            const until = tick < 250 ? 20 - elapsed % 20
                : Math.min(...frameTimes.filter(t => t > elapsed)) - elapsed;
            if (ms < until) break;
            advanceTracks(until);
            ms -= until;
            if (finished()) break;
            for (const o of timed) {
                if (o.code.at_frame ? elapsed !== o.code.at_frame * 20
                    : tick >= 250 || elapsed % o.code.every_ms !== 0) continue;
                for (const layer of layers) layer.world = null;
                execute(o.code, false);
            }
        }
    }
    if (ms > 0) advanceTracks(ms);
    draw();
}

function advanceTracks(ms) {
    for (const video of videos.values()) {
        if (!video.playing || !onStage(video.root)) continue;
        const period = video.root.video_frame_ms * video.frames.length;
        video.time = (video.time + ms % period) % period;
    }
    elapsed += ms;
    for (const o of layers) {
        const m = o.motion;
        if (!m?.running || !onStage(o)) continue;
        const step = ms % m.period_ms;
        m.time = (m.time + (m.reversed ? m.period_ms-step : step)) % m.period_ms;
    }
}

function sync() {
    const now = Math.floor(performance.now());
    advance(now-last);
    last = now;
}

function compare(test, current, value) {
    return test === "eq" ? current === value : test === "ne" ? current !== value
        : test === "lt" ? current < value : test === "le" ? current <= value
        : test === "gt" ? current > value : current >= value;
}

function condition(branch) {
    if (!branch) return true;
    if (branch.flag !== undefined) return flags.get(branch.flag);
    if (branch.playing !== undefined) return byId.get(branch.playing).motion.running;
    let cursor = 0;
    function read(active) {
        const term = branch.expression[cursor++];
        if (term === "not") return !read(active);
        if (term === "and" || term === "or") {
            const left = read(active);
            const right = read(active && (term === "and" ? left : !left));
            return term === "and" ? left && right : left || right;
        }
        if (!active) return false;
        if (term.startsWith("texteq:") || term.startsWith("textlit:")) {
            const start = term.indexOf(":") + 1, end = term.indexOf(":", start);
            const rhs = term.slice(end + 1);
            return texts.get(term.slice(start, end)) === (term.startsWith("textlit:") ? rhs : texts.get(rhs));
        }
        if (term.startsWith("num:")) {
            const [, test, left, right, low] = term.split(":");
            const value = low === undefined ? numbers.get(right) : binary64([Number(right), Number(low)]);
            return compare(test, numbers.get(left), value);
        }
        if (term.startsWith("overlap:")) {
            const [, first, second] = term.split(":");
            const a = byId.get(first), b = byId.get(second);
            const p = world(a), q = world(b);
            return !!a.path && !!b.path && p.visible && q.visible && !!p.matrix && !!q.matrix &&
                Math.max(p.left,q.left) < Math.min(p.right,q.right) &&
                Math.max(p.top,q.top) < Math.min(p.bottom,q.bottom);
        }
        if (term.startsWith("enabled:")) return !disabled.has(term.slice(8));
        if (term.startsWith("visible:")) return !hidden.has(term.slice(8));
        if (term.startsWith("flag:")) return flags.get(term.slice(5));
        if (term.startsWith("eqfield:") || term.startsWith("gefield:")) {
            const [op, lhs, rhs] = term.split(":");
            const a = counters.get(lhs), b = counters.get(rhs);
            return op === "eqfield" ? a === b : a >= b;
        }
        if (term.startsWith("eq:") || term.startsWith("ge:")) {
            const [op, id, literal] = term.split(":");
            const value = counters.get(id);
            return op === "eq" ? value === Number(literal) : value >= Number(literal);
        }
        return byId.get(term.slice(8)).motion.running;
    }
    return read(true);
}

function* expandedCalls(program, calls) {
    for (let pc = 0; pc < calls.length; pc++) {
        const {op, target} = calls[pc];
        if (typeof op === "string" || !op.repeat) {
            yield calls[pc];
            continue;
        }
        const {span, field, limit} = op.repeat;
        const count = field ? counters.get(program.counters[limit].name) : limit;
        if (count >= 1 && count <= 32) {
            for (let index = 0; index < count; index++) {
                counters.set(target, index);
                for (let offset = 1; offset <= span; offset++) yield calls[pc + offset];
            }
        }
        pc += span;
    }
}

function checkInputFocus() {
    if (!focusedInput) return;
    for (const layer of layers) layer.world = null;
    const state = world(byId.get(focusedInput));
    if (!state.visible || !state.enabled) blurInput();
}
function execute(program, render = true) {
    if (!program || paused || finished()) return;
    const branch = program.branch;
    const primary = condition(branch);
    const calls = !primary
        ? branch.otherwise : [program, ...(program.then || [])];
    const lengthKey = (mask, number) => {
        const bound = program.bounds?.find(b => b.mask === mask && b.number === number);
        return bound ? program.counters[bound.length].name : undefined;
    };
    const resolve = (mask, index, fields = program.counters) => {
        const key = lengthKey(mask, fields === program.numbers);
        if (key !== undefined && index >= counters.get(key)) return;
        for (let slot = 0; slot < fields.length; slot++) {
            if ((mask & (1 << slot)) !== 0 && index-- === 0)
                return fields[slot].name;
        }
    };
    const fieldValue = (slot, mask) => numbers.get(mask
        ? resolve(mask, counters.get(program.counters[slot].name), program.numbers)
        : program.numbers[slot].name);
    const numberAt = (slot, mask = 0) => {
        if (slot !== 254) return fieldValue(slot, mask);
        const stack = [];
        for (const step of program.formulas[mask]) {
            let value;
            if (step.kind === "literal") value = binary64(step.value);
            else if (step.kind === "field") value = fieldValue(step.slot, step.mask);
            else if (step.kind === "abs") value = Math.abs(stack.pop());
            else if (step.kind === "neg") value = -stack.pop();
            else {
                const right = stack.pop(), left = stack.pop();
                value = step.kind === "min" ? Math.min(left, right) : step.kind === "max" ? Math.max(left, right)
                    : step.kind === "add" ? left + right : step.kind === "sub" ? left - right
                    : step.kind === "mul" ? left * right : left / right;
            }
            if (!Number.isFinite(value)) return undefined;
            stack.push(value);
        }
        return stack[0];
    };
    const distance = axis => {
        if (axis.kind === "pixels") return axis.value;
        if (axis.kind === "rounded") return Math[axis.method](numberAt(axis.slot, axis.mask));
        const n = counters.get(program.counters[axis.slot].name);
        return axis.mask ? counters.get(resolve(axis.mask, n)) : n;
    };
    for (const {op,target} of expandedCalls(program, calls)) {
        if (op.label !== undefined) {
            const layer = byId.get(target);
            layer.path = path(layer, contours.variants[program.literals[op.label]]);
            continue;
        }
        if (op.text) {
            const {slot, literal, append} = op.text;
            const value = (append ? texts.get(target) : "") +
                (literal ? program.literals[slot] : texts.get(program.texts[slot].name));
            if (fitsText(value)) texts.set(target, value);
            continue;
        }
        if (op.textlength !== undefined) {
            counters.set(target, Array.from(texts.get(program.texts[op.textlength].name)).length);
            continue;
        }
        if (op.array) {
            const a = op.array;
            if (a.kind === "empty") continue;
            const number = a.number || a.kind === "fillnumber";
            const fields = number ? program.numbers : program.counters;
            const values = number ? numbers : counters;
            let keys = fields.filter((_, slot) => a.mask & (1 << slot)).map(field => field.name);
            const key = lengthKey(a.mask, number);
            const size = key === undefined ? keys.length : counters.get(key);
            if (a.kind === "take") {
                if (size > 0) {
                    values.set(target, values.get(keys[size - 1]));
                    counters.set(key, size - 1);
                }
                continue;
            }
            if (a.kind === "shrink") {
                counters.set(key, a.clear ? 0 : Math.max(0, size - 1));
                continue;
            }
            keys = a.push ? keys.slice(size, size + 1) : keys.slice(0, size);
            if (a.kind === "reverse") {
                const snapshot = keys.map(key => values.get(key)).reverse();
                keys.forEach((key, index) => values.set(key, snapshot[index]));
            } else {
                let value;
                if (number) {
                    value = a.slot === 255 ? binary64(a.literal) : numberAt(a.slot, a.read);
                } else {
                    value = a.field ? counters.get(fields[a.operand].name) : a.operand;
                    if (a.read) value = counters.get(resolve(a.read, value));
                }
                if (value !== undefined && keys.length) {
                    for (const id of keys) values.set(id, value);
                    if (a.push) counters.set(key, size + 1);
                }
            }
            continue;
        }
        const axis = op.position ?? op.readposition;
        if (op.readinput !== undefined) {
            texts.set(program.texts[op.readinput].name,inputValues.get(target) ?? "");
            continue;
        }
        if (op.readslider !== undefined) {
            counters.set(program.counters[op.readslider].name, byId.get(target).sliderValue);
            continue;
        }
        if (op.setslider !== undefined) {
            setSlider(byId.get(target),op.setslider);
            continue;
        }
        if (op.readalpha !== undefined) {
            numbers.set(program.numbers[op.readalpha].name, byId.get(target).alpha);
            continue;
        }
        if (op.readtransform) {
            const {field,slot} = op.readtransform;
            numbers.set(program.numbers[slot].name,byId.get(target)[field]);
            continue;
        }
        const property = op.transform?.field;
        if (op.numeric || axis || op.alpha || property) {
            const object = (axis || op.alpha || property) && byId.get(target);
            const key = axis?.y ? "y" : "x";
            const shift = axis?.y ? "shiftY" : "shiftX";
            const base = axis && object.pos[key] + (object.motion ? sample(object.motion)[key] : 0);
            if (op.readposition) {
                numbers.set(program.numbers[axis.slot].name, base + object[shift]);
                continue;
            }
            const numeric = op.numeric ?? op.alpha ?? op.transform?.value ?? axis.value;
            const {kind, slot, literal} = numeric;
            const rhs = slot === 255 ? binary64(literal) : numberAt(slot, numeric.read);
            if (rhs === undefined) continue;
            if (kind === "round" || kind === "floor" || kind === "ceil") {
                const value = Math[kind](rhs);
                if (value >= -2147483648 && value <= 2147483647) counters.set(target, value | 0);
            } else {
                const name = numeric.write
                    ? resolve(numeric.write, counters.get(target), program.numbers) : target;
                if (name === undefined) continue;
                const lhs = property ? object[property] : op.alpha ? object.alpha : axis ? base + object[shift] : numbers.get(name);
                const value = kind === "set" ? rhs : kind === "add" ? lhs + rhs
                    : kind === "sub" ? lhs - rhs : kind === "mul" ? lhs * rhs : lhs / rhs;
                if (!Number.isFinite(value)) continue;
                if (property) {
                    if (property === "rotation" || Math.abs(value) <= 1024) object[property] = value;
                } else if (op.alpha) object.alpha = Math.min(1, Math.max(0, value));
                else if (axis) object[shift] = Math.min(10000, Math.max(-10000, value - base));
                else numbers.set(name, value);
            }
            continue;
        }
        if (op.indexed) {
            const {write, read, operand, field, add, subtract} = op.indexed;
            const name = write ? resolve(write, counters.get(target)) : target;
            if (name === undefined) continue;
            let rhs = field ? counters.get(program.counters[operand].name) : operand;
            if (read) {
                const source = resolve(read, rhs);
                if (source === undefined) continue;
                rhs = counters.get(source);
            }
            counters.set(name, (add ? counters.get(name) + rhs
                : subtract ? counters.get(name) - rhs : rhs) | 0);
            continue;
        }
        if (typeof op.setint === "number") {
            counters.set(target, op.setint);
            continue;
        }
        if (typeof op.addint === "number") {
            counters.set(target, (counters.get(target) + op.addint) | 0);
            continue;
        }
        if (op.visibleif) {
            const {slot, test, value} = op.visibleif;
            const current = counters.get(program.counters[slot].name);
            const show = compare(test, current, value);
            if (show) hidden.delete(target);
            else hidden.add(target);
            checkInputFocus();
            continue;
        }
        const slot = op.copyfield ?? op.addfield ?? op.subfield;
        if (slot !== undefined) {
            const rhs = counters.get(program.counters[slot].name);
            const value = op.addfield !== undefined ? counters.get(target) + rhs
                : op.subfield !== undefined ? counters.get(target) - rhs : rhs;
            counters.set(target, value | 0);
            continue;
        }
        if (op.moveby || op.shift) {
            const dx = op.shift ? distance(op.shift.x) : op.moveby.dx;
            const dy = op.shift ? distance(op.shift.y) : op.moveby.dy;
            if (!(Math.abs(dx) <= 10000 && Math.abs(dy) <= 10000)) continue;
            const object = byId.get(target);
            object.shiftX = Math.min(10000, Math.max(-10000, object.shiftX + dx));
            object.shiftY = Math.min(10000, Math.max(-10000, object.shiftY + dy));
            continue;
        }
        const m = byId.get(target)?.motion;
        switch (op) {
            case "settrue": flags.set(target, true); break;
            case "setfalse": flags.set(target, false); break;
            case "increment": counters.set(target, (counters.get(target) + 1) | 0); break;
            case "decrement": counters.set(target, (counters.get(target) - 1) | 0); break;
            case "zero": counters.set(target, 0); break;
            case "flip": flags.set(target, !flags.get(target)); break;
            case "enable": disabled.delete(target); break;
            case "disable": disabled.add(target); break;
            case "toggleenabled":
                if (!disabled.delete(target)) disabled.add(target);
                break;
            case "show": hidden.delete(target); break;
            case "hide": hidden.add(target); break;
            case "togglevisible":
                if (!hidden.delete(target)) hidden.add(target);
                break;
            case "collect": collected.add(target); break;
            case "selectchoice":
                for (const mark of scene.radio_groups.find(group => group.includes(target))) {
                    if (mark === target) hidden.delete(mark);
                    else hidden.add(mark);
                }
                for (const layer of layers) layer.world = null;
                break;
            case "activatescene":
                activeScene = target;
                for (const layer of layers) layer.world = null;
                break;
            case "playvideo": videos.get(target).playing = true; break;
            case "pausevideo": videos.get(target).playing = false; break;
            case "resetvideo":
                Object.assign(videos.get(target), {time:0, playing:false});
                for (const layer of layers) layer.world = null;
                break;
            case "startsound": soundCommand = byId.get(target).pcm8; break;
            case "stopsound": soundCommand = null; break;
            case "playtree":
            case "pausetree":
            case "resettree":
                for (const track of groupTracks.get(target) ?? []) {
                    if (op === "resettree") Object.assign(track, {time:0, running:false, reversed:false});
                    else track.running = op === "playtree";
                }
                break;
            case "play": m.running = true; break;
            case "pause": m.running = false; break;
            case "toggle": m.running = !m.running; break;
            case "reverse": m.reversed = !m.reversed; break;
            case "reset": Object.assign(m, {time:0, running:false, reversed:false}); break;
        }
        checkInputFocus();
    }
    if (render) draw();
}

function clickStage(x,y,sliderOnly=false) {
    if (paused || finished()) return;
    if (!sliderOnly && focusedInput) {blurInput();draw();}
    for (let i=layers.length-1; i>=0; --i) {
        let o = layers[i];
        if (!o.path || !o.world.visible || !o.world.matrix) continue;
        const [a,b,c,d,tx,ty] = o.world.matrix;
        const dx = x-tx, dy = y-ty;
        if (!ctx.isPointInPath(o.path,(d*dx-c*dy)/o.world.det,(a*dy-b*dx)/o.world.det)) continue;
        if (!o.world.enabled) return;
        while (o && (!o.code || o.code.every_ms || o.code.at_frame)) o = byId.get(o.parent);
        const slider = sliderThumbs.has(o?.id);
        if (sliderOnly && !slider) return;
        if (inputCaptions.has(o?.id)) {
            focusedInput=o.id;
            paintInput(o.id);
            draw();
            return;
        }
        if (slider) {blurInput(); positionSlider(o,x,y);}
        execute(o?.code);
        return slider ? o : null;
    }
}

function togglePause() {
    sync();
    if (!finished()) paused = !paused;
    draw();
}

function stagePoint(event) {
    const box = canvas.getBoundingClientRect();
    return [Math.floor((event.clientX-box.left)*900/box.width),
            Math.floor((event.clientY-box.top)*540/box.height)];
}
if (sliderThumbs.size) {
    window.addEventListener("blur", () => {
        if (!sliderDrag) return;
        const {id} = sliderDrag;
        sliderDrag = null;
        if (canvas.hasPointerCapture?.(id)) canvas.releasePointerCapture(id);
    });
    canvas.addEventListener("pointerdown", event => {
        if (event.button !== 0 || event.isPrimary === false) return;
        sync();
        suppressSliderClick = false;
        const track = clickStage(...stagePoint(event),true);
        if (!track) return;
        sliderDrag = {track,id:event.pointerId};
        suppressSliderClick = true;
        if (event.isTrusted) canvas.setPointerCapture(event.pointerId);
    });
    canvas.addEventListener("pointermove", event => {
        if (!sliderDrag || sliderDrag.id !== event.pointerId) return;
        sync();
        const track = sliderDrag.track;
        const pose = world(track);
        if (!paused && (!pose.enabled || !pose.visible || finished())) {
            sliderDrag = null;
            return;
        }
        if (positionSlider(track,...stagePoint(event))) execute(track.code);
    });
    for (const type of ["pointerup","pointercancel","lostpointercapture"]) {
        canvas.addEventListener(type, event => {
            if (sliderDrag?.id === event.pointerId) sliderDrag = null;
        });
    }
}
canvas.addEventListener("click", event => {
    if (suppressSliderClick) { suppressSliderClick = false; return; }
    sync();
    const box = canvas.getBoundingClientRect();
    clickStage(Math.floor((event.clientX-box.left)*900/box.width),
               Math.floor((event.clientY-box.top)*540/box.height));
});
pauseButton.addEventListener("click", togglePause);
document.getElementById("restart").addEventListener("click", restart);
window.addEventListener("keydown", event => {
    if (event.altKey || event.metaKey || event.ctrlKey || event.repeat) return;
    if (focusedInput && !finished()) {
        event.preventDefault();
        sync();
        if (focusedInput && !paused && !finished()) typeInput(event.key);
        return;
    }
    if (event.code === "Space") {
        event.preventDefault();
        togglePause();
    } else if (event.key.toLowerCase() === "r") restart();
    else if (event.key.startsWith("Arrow")) {
        event.preventDefault();
        sync();
        const key = event.key.slice(5).toLowerCase();
        execute(layers.find(o => o.key === key && o.world.visible && o.world.enabled)?.code);
    }
});
if (layers.some(o => o.key)) document.getElementById("hint").textContent += " · Arrow keys";
restart();
function frame() {
    sync();
    requestAnimationFrame(frame);
}
requestAnimationFrame(frame);
