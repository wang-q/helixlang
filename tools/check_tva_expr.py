"""Reproduce the observed tva d4486eb behavior, including known differences."""
from pathlib import Path
import subprocess
import tempfile

tva = Path.home() / "Scripts/tva/target/debug/tva"


def check(expr, expected, *args, data=None):
    result = subprocess.run([tva, "expr", "-E", expr, *args], input=data,
                            capture_output=True, text=True, check=True)
    actual = result.stdout.splitlines()
    if actual != expected:
        raise SystemExit(f"{expr} {args}: expected {expected}, got {actual}")


check("180000000 as @start; map([180000000,180000003,180000010], p => p - @start)",
      ["0\t3\t10"], "-r", "100")
check("sin(90)", ["0.8939966636005579"], "-r", "100")
check("0 and (1 / 0)", ["false"], "-r", "100")
check("@1", ["1"], "-r", "001")
check('"001"', ["001"], "-r", "100")
check("10 / 3 * 3", ["10"], "-r", "100")
check("10 / 3 * 3", ["10"], "stdin", data="100\n")
check("10 / 3 * 3", ["10 / 3 * 3", "9"], "-H", "stdin", data="price\n100\n")
shadow = "@price * 2 as @price; @price"
check(shadow, ["200"], "-n", "price", "-r", "100")
check(shadow, ["price", "100"], "-H", "stdin", data="price\n100\n")
with tempfile.TemporaryDirectory() as folder:
    a, b = Path(folder) / "a", Path(folder) / "b"
    a.write_text("price\tid\n100\t7\n", encoding="utf-8")
    b.write_text("id\tprice\n8\t110\n", encoding="utf-8")
    check("@price", ["price", "100", "8"], "-H", a, b)
    a.write_text("10\n20\n", encoding="utf-8")
    b.write_text("30\n", encoding="utf-8")
    for _ in range(2):
        check("[@__index, @__file, default(@__sum,0)+@1 as @__sum]",
              [f"1\t{a}\t10", f"2\t{a}\t30", f"3\t{b}\t60"], a, b)
