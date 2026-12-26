// Minimal in-memory host for checking exported logic without a browser.
// Composite straight-alpha fills at pixel centers. This model checks
// geometry, paint order and input, without browser rasterization or CSS.
class Path2D {
    rect(x,y,w,h) {
        (this.rects ??= []).push([x,y,x+w,y+h]);
        this.contains = (a,b) => this.rects.some(([l,t,r,d]) => a>=l && a<=r && b>=t && b<=d);
    }
    ellipse(x,y,w,h) { this.contains = (a,b) => ((a-x)/w)**2 + ((b-y)/h)**2 <= 1; }
    moveTo(x,y) { this.points = [[x,y]]; }
    lineTo(x,y) { this.points.push([x,y]); }
    closePath() {
        this.contains = (x,y) => {
            let inside = false;
            let [a,b] = this.points.at(-1);
            for (const [u,v] of this.points) {
                if ((b>y)!==(v>y) && x < (u-a)*(y-b)/(v-b)+a) inside = !inside;
                a=u; b=v;
            }
            return inside;
        };
    }
}
class Element extends EventTarget {
    click() { this.dispatchEvent(new Event("click")); }
    getBoundingClientRect() { return {width:900,height:540,top:0,left:0}; }
    getContext() {
        const fills = [];
        let matrix = null;
        return {
            globalAlpha: 1,
            fillRect(x,y,w,h) {
                if (this.globalAlpha !== 1) throw Error("background inherited alpha");
                if (x || y || matrix || w !== 900 || h !== 540) throw Error("expected full stage fill");
                fills.length = 0;
                fills.push({color:this.fillStyle});
            },
            setTransform(a,b,c,d,x,y) {
                if (![a,b,c,d,x,y].every(Number.isFinite) || a*d===b*c) throw Error("invalid matrix");
                matrix = [a,b,c,d,x,y];
            },
            resetTransform() { matrix = null; },
            createLinearGradient(x,y,w,h) {
                if (x || y || !matrix || (w>0)===(h>0)) throw Error("expected local axis");
                const stops = [];
                return {
                    addColorStop(index,color) { stops[index]=color; },
                    sample(u,v,rgb) {
                        const t = Math.max(0,Math.min(1,w ? u/w : v/h));
                        const end = rgb(stops[1]);
                        return rgb(stops[0]).map((value,i)=>value+t*(end[i]-value));
                    }
                };
            },
            fill(path) { fills.push({path, matrix, color:this.fillStyle, alpha:this.globalAlpha}); },
            getImageData(x,y,w,h) {
                if (w !== 1 || h !== 1) throw Error("expected a single sample");
                let data = [0,0,0,255];
                for (let i = 0; i < fills.length; i++) {
                    const f = fills[i];
                    let localX,localY;
                    if (f.path) {
                        const [a,b,c,d,tx,ty] = f.matrix;
                        const u=x+0.5-tx, v=y+0.5-ty, det=a*d-b*c;
                        localX=(d*u-c*v)/det;
                        localY=(a*v-b*u)/det;
                        if (!f.path.contains(localX,localY)) continue;
                    }
                    const decode = color => {
                        if (!/^#[0-9a-f]{6}$/i.test(color)) throw Error("expected opaque RGB");
                        const rgb = parseInt(color.slice(1),16);
                        return [rgb>>16,(rgb>>8)&255,rgb&255,255];
                    };
                    const a = f.alpha ?? 1;
                    const src = typeof f.color==="string" ? decode(f.color) : f.color.sample(localX,localY,decode);
                    data = src.map((c,j) => Math.round(c*a + data[j]*(1-a)));
                }
                return {data};
            },
            isPointInPath(path,x,y) { return path.contains(x,y); }
        };
    }
}
class MouseEvent extends Event {
    constructor(type, options) { super(type); Object.assign(this, options); }
}
const KeyboardEvent = MouseEvent;
const window = new Element();
const elements = new Map();
const document = {
    body: {dataset:{}, prepend(){}},
    createElement() { return new Element(); },
    querySelector(key) { return this.getElementById(key); },
    getElementById(key) {
        if (!elements.has(key)) elements.set(key,new Element());
        return elements.get(key);
    }
};
function requestAnimationFrame() {}
