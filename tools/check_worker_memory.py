"""Run the packaged gallery worker repeatedly in a fresh headless browser."""
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
import time

from check_svg_fonts import browser_command


ROOT = Path(__file__).resolve().parents[1]
GALLERY = ROOT / "target/pages/gallery"

# The worker owns the WebAssembly instance. Observe its current buffer after
# each release, without changing the protocol of the published editor.
PROBE = b"""
const send = self.postMessage.bind(self);
self.postMessage = message => send({...message, bytes: wasm && wasm.memory.buffer.byteLength});
"""
PAGE = rb"""<!doctype html><meta charset="utf-8"><script>
const report = x => fetch("/", {method: "POST", body: JSON.stringify(x)});
async function checkScatter(svg) {
    const doc = new DOMParser().parseFromString(svg, "image/svg+xml");
    const layers = doc.querySelectorAll('g[opacity="0.5"] image');
    if (layers.length !== 1 || !doc.querySelector('path[stroke="#123456"]')
        || !doc.documentElement.textContent.includes("Sites")) throw Error("Missing scatter layer, line or label");
    const image = new Image();
    image.src = layers[0].getAttribute("href");
    await image.decode();
    if (image.width !== 138 || image.height !== 138) throw Error("Wrong image extent");
    const canvas = document.createElement("canvas");
    canvas.width = image.width;
    canvas.height = image.height;
    const context = canvas.getContext("2d");
    context.drawImage(image, 0, 0);
    // The group opacity is applied by SVG, after the blue point covers the red one.
    for (const [x, y, ...rgba] of [
        [9,9,255,0,0,128], [129,9,0,255,0,128], [9,129,0,0,255,128],
        [129,129,255,255,0,128], [69,69,85,0,170,192], [0,0,0,0,0,0],
    ]) {
        const pixel = context.getImageData(x, y, 1, 1).data;
        if (pixel.some((n, i) => Math.abs(n - rgba[i]) > 2)) throw Error("Wrong scatter pixel at " + [x, y]);
    }
}
function measure(module, job) {
    return new Promise((resolve, reject) => {
        const worker = new Worker("/worker.js");
        const sizes = [];
        let first;
        function fail(message) {
            worker.terminate();
            reject(job.name + ": " + message);
        }
        worker.onerror = e => fail(e.message);
        worker.onmessage = ({data}) => {
            if (data.type === "error") return fail(data.message);
            sizes.push(data.bytes);
            if (data.type === "result") {
                const out = data.out;
                if (!out.ok) return fail(JSON.stringify(out.diagnostics));
                if (!out.plain_svg || !out.svg) return fail("Missing SVG");
                if (first && first !== out.plain_svg) return fail("Unstable SVG");
                first = out.plain_svg;
            }
            if (sizes.length === 13) {
                worker.terminate();
                const row = {sizes, circles: (first.match(/<circle /g) || []).length};
                if (job.scatter) checkScatter(first).then(() => resolve(row), fail);
                else resolve(row);
                return;
            }
            worker.postMessage({type: "compile", id: sizes.length, traced: true,
                text: job.text + "\n// edit " + sizes.length, data: job.data});
        };
        worker.postMessage({type: "init", module});
    });
}
(async () => {
    const tests = await (await fetch("/cases")).json();
    const module = await WebAssembly.compileStreaming(fetch("/compiler.wasm"));
    const rows = [];
    for (const test of tests) rows.push(await measure(module, test));
    await report({browser: navigator.userAgent, rows});
})().catch(e => report({error: String(e)}));
</script>"""


def cases():
    src = ROOT / "figures/coverage.hxs"
    table = src.with_suffix(".tsv").read_text(encoding="utf-8")
    yield dict(name="coverage", circles=1, text=src.read_text(encoding="utf-8"),
               data=json.dumps({"tables": {"coverage": table}}))
    for n in (1000, 4096):
        yield dict(name=f"each {n}", circles=n,
                   text=f"each range(1,{n + 1}) as @x {{ draw circle([@x,0],1); }}")
    yield dict(name="JSON 100000", circles=1,
               text="item(@xs,99999) as @x; draw circle([@x,0],1);",
               data=json.dumps({"vars": {"xs": list(range(100000))}}, separators=(",", ":")))
    yield dict(name="captured 100000", circles=1,
               text="range(0,100000) as @xs; (i=>item(@xs,@i)) as @at; draw circle([@at(99999),0],1);")
    yield dict(name="depth 96", circles=1,
               text="reduce(range(0,96),null,(a,x)=>[@a]) as @a; draw circle([0,0],len(@a));")
    yield dict(name="scatter image", circles=0, scatter=True, text="""
draw group(opacity=0.5) {
    draw chart([0,0],[100,100],x_axis=options(min=0,max=10),y_axis=options(min=0,max=10))
        | scatter(x=[2,8,2,8,5,5],y=[8,8,2,2,5,5],r=4,stroke="none",
            tone=[0,1,2,3,0,2],domain=[0,1,2,3],
            palette=[alpha("#ff0000",0.5),alpha("#00ff00",0.5),
                     alpha("#0000ff",0.5),alpha("#ffff00",0.5)],raster=2)
        | line(x=[1,9],y=[3,7],stroke="#123456");
}
draw text([50,115],"Sites",anchor="center");
""")


def run(files):
    result = {}

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *args):
            pass

        def do_GET(self):
            if self.path not in files:
                self.send_error(404)
                return
            mime, data = files[self.path]
            self.send_response(200)
            self.send_header("Content-Type", mime)
            self.end_headers()
            self.wfile.write(data)

        def do_POST(self):
            report = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
            self.send_response(204)
            self.end_headers()
            result.update(report)

    with (TemporaryDirectory(dir=Path.home()) as profile,
          ThreadingHTTPServer(("127.0.0.1", 0), Handler) as server):
        server.timeout = 0.2
        cmd = browser_command(profile) + [f"http://127.0.0.1:{server.server_port}/"]
        with (Path(profile) / "browser.log").open("w+") as log, subprocess.Popen(
            cmd, stdout=log, stderr=subprocess.STDOUT,
        ) as process:
            try:
                deadline = time.monotonic() + 60
                while not result:
                    if process.poll() is not None or time.monotonic() > deadline:
                        log.seek(0)
                        raise SystemExit(f"No worker memory report from browser\n{log.read()}")
                    server.handle_request()
            finally:
                process.terminate()
    return result


def main():
    if not (GALLERY / "hxswasm.wasm").exists():
        raise SystemExit("Build the gallery first with python3 tools/pages.py")
    tests = list(cases())
    result = run({
        "/": ("text/html", PAGE),
        "/worker.js": ("text/javascript", (GALLERY / "play-worker.js").read_bytes() + PROBE),
        "/compiler.wasm": ("application/wasm", (GALLERY / "hxswasm.wasm").read_bytes()),
        "/cases": ("application/json", json.dumps(tests).encode()),
    })
    if "error" in result:
        raise SystemExit(result["error"])
    print(result["browser"])
    print("Linear memory in MiB       ready     edit 1    edit 12")
    for case, row in zip(tests, result["rows"], strict=True):
        sizes = row["sizes"]
        if row["circles"] != case["circles"]:
            raise SystemExit(f"Wrong circle count in {case['name']}")
        if len(sizes) != 13 or not all(sizes):
            raise SystemExit(f"Incomplete memory readings for {case['name']}: {sizes}")
        readings = [sizes[0], sizes[1], sizes[-1]]
        print(f"{case['name']:<22}", *(f"{n / 1048576:10.4f}" for n in readings))


if __name__ == "__main__":
    main()
