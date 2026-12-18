"""Check tva file and inline expression semantics after migration."""
from pathlib import Path
import subprocess
import tempfile

tva = Path(__file__).resolve().parents[2] / "tva/target/debug/tva"


def check(expr, expected, *args, data=None):
    result = subprocess.run([tva, "expr", "-E", expr, *args], input=data,
                            capture_output=True, text=True, check=True)
    actual = result.stdout.splitlines()
    if actual != expected:
        raise SystemExit(f"{expr} {args}: expected {expected}, got {actual}")


check("180000000 as @start; map([180000000,180000003,180000010], p => p - @start)",
      ["0\t3\t10"], "-r", "100")
check("map([1,2],x=>x+1)", ["2\t3"], "-r", "100")
check("slice([1,2,3],1,3)", ["2\t3"], "-r", "100")
check("reduce([1,2,3],0,(acc,x)=>acc+x)", ["6"], "-r", "100")
check('fmt("%[2] %{1} %()", "001", "中文")', ["中文 001 001"], "-r", "100")
check("sin(90)", ["0.8939966636005579"], "-r", "100")
check("0 and (1 / 0)", ["false"], "-r", "100")
check("@1", ["1"], "-r", "001")
check('"001"', ["001"], "-r", "100")
check("10 / 3 * 3", ["10"], "-r", "100")
check("10 / 3 * 3", ["10"], "stdin", data="100\n")
check("10 / 3 * 3", ["10 / 3 * 3", "10"], "-H", "stdin", data="price\n100\n")
row = ("-n", "price,unit cost", "-r", "010,3")
check("@0", ["010\t3"], *row)
check('@"unit cost"', ["3"], *row)
check("@price*2 as @price; @price + @1", ["30"], *row)
check("@1 == null", ["false"], *row)
check("type(x=>x)", ["lambda"], *row)
check("regex_extract('abc','(a)(b)',1.5)", ["b"], *row)
check("@1 == null", ["true", "false"], "stdin", data="\tA\n010\tB\n")
shadow = "@price * 2 as @price; @price"
check(shadow, ["200"], "-n", "price", "-r", "100")
check(shadow, ["price", "200"], "-H", "stdin", data="price\n100\n")
with tempfile.TemporaryDirectory() as folder:
    a, b = Path(folder) / "a", Path(folder) / "b"
    a.write_text("price\tid\n100\t7\n", encoding="utf-8")
    b.write_text("id\tprice\n8\t110\n", encoding="utf-8")
    check("@price", ["price", "100", "110"], "-H", a, b)
    a.write_text("10\n20\n", encoding="utf-8")
    b.write_text("30\n", encoding="utf-8")
    for _ in range(2):
        check("[@__index, @__file, default(@__sum,0)+@1 as @__sum]",
              [f"1\t{a}\t10", f"2\t{a}\t30", f"3\t{b}\t60"], a, b)

# Compare with table_inference_precedes_expression_binding in expr-check.
inputs = Path(__file__).resolve().parents[1] / "crates/expr-check/tests/inputs.tsv"
check("@id", ["id", "1", "2"], "-H", inputs)
check("@label", ["label", "null", "xy"], "-H", inputs)
check("@n", ["n", "9007199254740993", "2.5"], "-H", inputs)
missing = subprocess.run([tva, "expr", "-H", "-E", "@missing", inputs],
                         capture_output=True, text=True)
if missing.returncode == 0 or "missing" not in missing.stderr:
    raise SystemExit("Expected an error for the missing column")
