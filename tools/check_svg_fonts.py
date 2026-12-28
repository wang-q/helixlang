"""Load hxs fonts in a fresh browser profile and compare selectable SVG text."""
import argparse
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
import time

import shot
import subset_svg

TITLE = "Base composition (%)"
TICK = "-1000000000"
DIGITS = "0000000000000000"
PROBE = b"""<script>
window.addEventListener("load", async () => {
    const node = document.querySelector("text");
    node.style.fontKerning = "none";
    const fonts = Array.from(document.fonts);
    await Promise.allSettled(fonts.map(font => font.load()));
    await document.fonts.ready;
    const range = document.createRange();
    range.selectNodeContents(node);
    window.getSelection().addRange(range);
    const page = node.ownerSVGElement.viewBox.baseVal;
    const result = [fonts.map(font => font.status),
                    String(window.getSelection()), node.getComputedTextLength(),
                    node.getStartPositionOfChar(0).x,
                    node.getEndPositionOfChar(node.getNumberOfChars() - 1).x,
                    page.x, page.x + page.width];
    await fetch(location.pathname, {method:"POST", body:JSON.stringify(result)});
});
</script>"""


def browser_command(profile):
    # Ubuntu runners can block Chromium's user namespace sandbox.
    firefox = shutil.which("firefox")
    if not (sys.platform == "linux" and firefox):
        browser = shot.find()
        if browser:
            return [*shot.command(browser, profile), "--headless=new", "--no-first-run", f"--user-data-dir={profile}"]
    if firefox:
        return [firefox, "--headless", "--no-remote", "--profile", str(profile)]
    raise SystemExit("Expected Chrome, Edge, Chromium or Firefox")


def check_report(report, expected, embedded):
    status, text, width, start, end, left, right = report
    if (embedded and status != ["loaded"]) or text != expected or not width > 0:
        raise SystemExit("SVG font loading or selection failed")
    # Endpoints are in logical SVG units. Leave room for subpixel rounding.
    if start < left - 0.1 or end > right + 0.1:
        raise SystemExit(f"SVG text outside the page: {report}")


def check(files, profile, labels):
    reports = {}

    class Handler(BaseHTTPRequestHandler):
        def do_GET(self):
            if self.path == "/favicon.ico":
                self.send_response(204)
                self.end_headers()
                return
            if self.path == "/":
                body = "".join(f'<iframe src="{name}"></iframe>' for name in files).encode()
                mime = "text/html"
            elif self.path in files:
                body = files[self.path].replace(b"</svg>", PROBE + b"</svg>")
                mime = "image/svg+xml"
            else:
                self.send_error(404)
                return
            self.send_response(200)
            self.send_header("Content-Type", mime)
            self.end_headers()
            self.wfile.write(body)

        def do_POST(self):
            if self.path not in files:
                self.send_error(404)
                return
            reports[self.path] = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
            self.send_response(204)
            self.end_headers()

    cmd = browser_command(profile)
    with ThreadingHTTPServer(("127.0.0.1", 0), Handler) as server:
        server.timeout = 0.5
        cmd.append(f"http://127.0.0.1:{server.server_port}/")
        with subprocess.Popen(cmd) as process:
            try:
                deadline = time.monotonic() + 40
                while reports.keys() != files.keys():
                    if process.poll() is not None or time.monotonic() > deadline:
                        raise SystemExit(f"Incomplete browser reports: {reports}")
                    server.handle_request()
            finally:
                process.terminate()
    print(reports)
    for name, report in reports.items():
        label, mode = name[1:].split("-", 1)
        check_report(report, labels[label], embedded=mode != "system.svg")
        if mode.startswith("subset") and abs(report[2] - reports[f"/{label}-embed.svg"][2]) > 0.1:
            raise SystemExit("SVG subset changed the advance width")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--woff2", action="store_true")
    args = parser.parse_args()
    with TemporaryDirectory(dir=Path.home()) as tmp:
        src = Path(tmp) / "title.hxs"
        files = {}
        labels = {"title": TITLE, "tick": TICK, "digits": DIGITS}
        for name, text in labels.items():
            options = 'size=14' if text == TITLE else 'size=11,anchor="east"'
            src.write_text(f'draw text([0,0],"{text}",{options});', encoding="utf-8")
            for mode in ("system", "embed", "subset"):
                flags = [] if mode == "system" else [f"--svg-{mode}"]
                files[f"/{name}-{mode}.svg"] = subprocess.check_output(
                    ["target/debug/hxs", str(src), *flags, "--stdout"]
                )
        if args.woff2:
            files["/title-subset.woff2.svg"] = subset_svg.rewrite(
                files["/title-embed.svg"].decode(), woff2=True
            ).encode()
        check(files, tmp, labels)


if __name__ == "__main__":
    main()
