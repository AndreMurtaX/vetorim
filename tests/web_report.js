"use strict";

// One live document at a time keeps independent clocks and Canvas state.
function startReport(doc, host) {
    const rows = Array.from(doc.querySelectorAll("tr[data-case]"));
    const summary = doc.getElementById("summary");
    const download = doc.getElementById("download");
    const progress = doc.getElementById("progress");
    const results = [];
    const expected = rows.reduce((sum, row) => sum + Number(row.dataset.count), 0);
    if (!rows.length || expected !== Number(progress.max)) throw Error("Invalid suite totals");
    let passed = 0;
    let active;

    function display() {
        progress.value = passed;
        summary.textContent = results.length + " of " + rows.length + " projects checked · " +
            passed + " of " + expected + " assertions in passing projects";
    }
    function next() {
        display();
        if (results.length === rows.length) {
            host.removeEventListener("message", receive);
            const ok = results.every(item => item.ok);
            doc.body.dataset.verdict = ok ? "pass-" + expected : "failed";
            summary.textContent += ok ? " · All passed" : " · Review failures below";
            const report = {suite:"Vetorim web W7", expected, passed, ok, results};
            const blob = new Blob([JSON.stringify(report, null, 2)], {type:"application/json"});
            download.href = URL.createObjectURL(blob);
            download.hidden = false;
            return;
        }
        const row = rows[results.length];
        const frame = doc.createElement("iframe");
        const name = row.dataset.case;
        const cell = row.querySelector("output");
        cell.textContent = "Running";
        row.dataset.state = "running";
        frame.title = name;
        frame.name = "vetorim-test-" + name;
        frame.tabIndex = -1;
        frame.src = name + "/test.html";
        active = {frame, row, cell, name, count:Number(row.dataset.count)};
        const current = active;
        active.timer = host.setTimeout(() => {
            if (active === current) finish("Timeout after 15 seconds");
        }, 15000);
        doc.body.append(frame);
    }
    function receive(event) {
        if (!active || !event.source || event.source !== active.frame.contentWindow) return;
        const data = event.data;
        if (data?.kind !== "vetorim-result" || data.name !== active.name ||
            typeof data.verdict !== "string") return;
        finish(data.verdict);
    }
    function finish(verdict) {
        const {frame, row, cell, name, count, timer} = active;
        active = null;
        host.clearTimeout(timer);
        frame.remove();
        const ok = verdict === "pass-" + count;
        if (ok) passed += count;
        results.push({name, expected:count, ok, verdict});
        row.dataset.state = ok ? "passed" : "failed";
        cell.textContent = ok ? verdict : "Failed · " + verdict;
        next();
    }
    host.addEventListener("message", receive);
    next();
}

if (typeof module === "object") module.exports = startReport;
else startReport(document, window);
