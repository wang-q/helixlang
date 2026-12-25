"""Check the same figure in native PNG, Firefox SVG and Poppler PDF."""
from pathlib import Path
import shutil
import subprocess
from tempfile import TemporaryDirectory

from PIL import Image, ImageChops

SOURCE = """page options(bbox=[[0,0],[240,160]]);
draw rect([0,0],[240,160], stroke="none", fill="#ffffff");
draw rect([10,10],[90,90], stroke="none", fill=["#ff0000","#0000ff"]);
draw rect([110,10],[190,90], stroke="none", name="window");
draw group(clip="window") {
    draw rect([100,0],[220,100], fill="#ff0000", stroke="none");
    draw rect([150,0],[220,100], fill="#0000ff", opacity=0.5, stroke="none");
}
draw text([20,120],"Helix", size=24, color="#000000");
tip("Bar", at="start", width=28, line_width=8, stroke=alpha("#ff0000",0.4)) as @bar;
tip("Triangle", length=30, width=32, fill=alpha("#0000ff",0.6)) as @head;
mark("circle", distance=28, length=16, fill=alpha("#00ff00",0.8),
    line_width=4, stroke=alpha("#ff0000",0.6)) as @dot;
draw line([120,125],[215,125], stroke="none", opacity=0.5, arrow=[@bar,@head], mark=@dot);
"""


def check(path):
    with Image.open(path) as image:
        rgb = image.convert("RGB")
    if rgb.size != (240, 160):
        raise SystemExit(f"{path.name}: unexpected canvas {rgb.size}")
    for point, expected in [
        ((50, 80), (222, 0, 33)),
        ((50, 140), (30, 0, 225)),
        ((120, 100), (255, 0, 0)),
        ((170, 100), (128, 0, 128)),
        ((205, 100), (255, 255, 255)),
        # Check both ends and a mark on the untrimmed path, with opacity applied once.
        ((124, 35), (255, 204, 204)),
        ((148, 35), (153, 255, 153)),
        ((156, 35), (255, 178, 178)),
        ((161, 35), (255, 255, 255)),
        ((200, 35), (178, 178, 255)),
    ]:
        actual = rgb.getpixel(point)
        if max(abs(x - y) for x, y in zip(actual, expected)) > 6:
            raise SystemExit(f"{path.name}: {point} got {actual}, expected {expected}")
    crop = rgb.crop((0, 0, 110, 60))
    box = ImageChops.invert(crop).getbbox()
    if not box:
        raise SystemExit(f"{path.name}: missing text")
    return box


def main():
    with TemporaryDirectory(dir=Path.home()) as tmp:
        root = Path(tmp)
        try:
            render(root)
        except (Exception, SystemExit):
            dest = Path("out/render-failure")
            dest.mkdir(parents=True, exist_ok=True)
            for path in root.iterdir():
                if path.is_file() and path.suffix in {".png", ".pdf", ".svg", ".hxs"}:
                    shutil.copyfile(path, dest / path.name)
            raise


def render(root):
    src = root / "probe.hxs"
    src.write_text(SOURCE, encoding="utf-8")
    for ext, options in [("png", ["--scale", "1"]), ("svg", ["--svg-outline"]), ("pdf", [])]:
        subprocess.run(["target/debug/hxs", src, "-o", src.with_suffix("." + ext), *options], check=True)
    subprocess.run(["pdftoppm", "-scale-to", "240", "-singlefile", "-png",
                    src.with_suffix(".pdf"), root / "pdf"], check=True)
    profile = root / "profile"
    profile.mkdir()
    subprocess.run(["firefox", "--no-remote", "--profile", profile, "--headless",
                    "--window-size", "240,160", "--screenshot", root / "svg.png",
                    src.with_suffix(".svg").as_uri()], check=True, timeout=60)
    boxes = [check(root / name) for name in ("probe.png", "svg.png", "pdf.png")]
    print("Text bounds (PNG, SVG, PDF)", boxes)
    if any(max(axis) - min(axis) > 2 for axis in zip(*boxes)):
        raise SystemExit("Text bounds differ by more than two pixels")


if __name__ == "__main__":
    main()
