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
    const result = [fonts.map(font => font.status),
                    String(window.getSelection()), node.getComputedTextLength()];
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


def check(files, profile):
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
    for status, text, width in reports.values():
        if status != ["loaded"] or text != TITLE or not width > 0:
            raise SystemExit("SVG font loading or selection failed")
        if abs(width - reports["/embed.svg"][2]) > 0.1:
            raise SystemExit("SVG subset changed the advance width")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--woff2", action="store_true")
    args = parser.parse_args()
    with TemporaryDirectory(dir=Path.home()) as tmp:
        src = Path(tmp) / "title.hxs"
        src.write_text(f'draw text([0,0],"{TITLE}", size=14);', encoding="utf-8")
        files = {}
        for mode in ("embed", "subset"):
            files[f"/{mode}.svg"] = subprocess.check_output(
                ["target/debug/hxs", str(src), f"--svg-{mode}", "--stdout"]
            )
        if args.woff2:
            files["/subset.woff2.svg"] = subset_svg.rewrite(
                files["/embed.svg"].decode(), woff2=True
            ).encode()
        check(files, tmp)


if __name__ == "__main__":
    main()
