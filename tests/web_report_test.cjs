"use strict";
const assert = require("node:assert/strict");
const start = require("./web_report.js");
const counts = JSON.parse(process.argv[2]);
assert.equal(Object.keys(counts).length, 27);
assert.equal(counts.scoreboard, 139);
assert.equal(counts.bonus, 21);
assert.equal(counts.controls, 46);
assert.equal(counts.hold, 19);
assert.equal(counts.capacity, 16);
assert.equal(counts.starlock, 40);
assert.equal(counts.tidepost, 42);

async function simulate(faults) {
    const rows = Object.entries(counts).map(([name, count]) => ({
        dataset:{case:name, count:String(count)}, cell:{}, querySelector() { return this.cell; }
    }));
    const ui = {progress:{max:670}, summary:{}, download:{hidden:true}};
    let frame, listener, timer, old;
    const doc = {
        body:{dataset:{}, append(item) { assert.equal(frame, undefined); frame = item; }},
        getElementById(id) { return ui[id]; },
        querySelectorAll() { return rows; },
        createElement() { return {contentWindow:{}, remove() { frame = undefined; }}; }
    };
    const host = {
        addEventListener(_, fn) { listener = fn; },
        removeEventListener(_, fn) { assert.equal(fn,listener); listener = undefined; },
        setTimeout(fn, ms) { assert.equal(ms,15000); timer = fn; return fn; },
        clearTimeout(fn) { assert.equal(fn,timer); timer = undefined; }
    };
    start(doc,host);
    let expected = 0;
    for (const [i,row] of rows.entries()) {
        const name = row.dataset.case;
        assert.equal(frame.src, name + "/test.html");
        assert.equal(ui.download.hidden,true);
        assert.equal(doc.body.dataset.verdict,undefined);
        const source = frame.contentWindow;
        const data = {kind:"vetorim-result", name, verdict:"pass-" + counts[name]};
        listener({source: old || {}, data});
        listener({source, data:{...data,name:"different"}});
        listener({source, data:{...data,verdict:42}});
        listener({source, data:null});
        assert.equal(row.dataset.state,"running");
        const expired = timer;
        if (faults && i === 0) listener({source,data:{...data,verdict:"pass-999"}});
        else if (faults && i === 1) listener({source,data:{...data,verdict:"failed Replay line 4: <b>wrong</b>"}});
        else if (faults && i === 2) timer();
        else { listener({source,data}); expected += counts[name]; }
        expired();
        assert.equal(row.dataset.state, faults && i < 3 ? "failed" : "passed");
        assert.equal(ui.progress.value,expected);
        old = source;
    }
    assert.equal(frame,undefined);
    assert.equal(listener,undefined);
    assert.equal(timer,undefined);
    assert.equal(doc.body.dataset.verdict,faults ? "failed" : "pass-670");
    assert.equal(ui.download.hidden,false);
    const blob = require("node:buffer").resolveObjectURL(ui.download.href);
    const report = JSON.parse(await blob.text());
    URL.revokeObjectURL(ui.download.href);
    assert.equal(report.results.length,27);
    assert.equal(report.suite,"Vetorim web W7");
    assert.equal(report.passed,expected);
    assert.equal(report.ok,!faults);
    if (faults) {
        assert.equal(report.results[1].verdict,"failed Replay line 4: <b>wrong</b>");
        assert.match(rows[1].cell.textContent,/<b>wrong<\/b>/);
        assert.match(report.results[2].verdict,/Timeout/);
    }
    return report;
}
(async () => {
    console.log(JSON.stringify([await simulate(false), await simulate(true)]));
})().catch(error => { console.error(error); process.exitCode = 1; });
