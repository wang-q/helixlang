"""Check the legacy TVA commands and compare their TSV output with hxe."""
from pathlib import Path
import subprocess
import tempfile

root = Path(__file__).resolve().parents[1]
inputs = root / "tests/expr_host/inputs.tsv"


def check_legacy(tva):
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

    # Compare with table_inference_precedes_expression_binding in tests/expr_host/drawing.rs.
    check("@id", ["id", "1", "2"], "-H", inputs)
    check("@label", ["label", "null", "xy"], "-H", inputs)
    check("@n", ["n", "9007199254740993", "2.5"], "-H", inputs)
    missing = subprocess.run([tva, "expr", "-H", "-E", "@missing", inputs],
                             capture_output=True, text=True)
    if missing.returncode == 0 or "missing" not in missing.stderr:
        raise SystemExit("Expected an error for the missing column")


def check_migration(tva, hxe, diamonds):
    """Run the published TVA examples on the original input, including the header."""
    legacy = [tva, "expr"]
    current = [hxe]

    def run(command, *args, data=b"", error=b""):
        result = subprocess.run([*command, *args], input=data, capture_output=True)
        if (result.returncode, result.stderr) != (int(bool(error)), error):
            raise SystemExit(f"{command} {args}: exit {result.returncode}, stderr {result.stderr!r}")
        return result.stdout

    def expect(actual, expected, name):
        if actual != expected:
            pos = next((i for i, (a, b) in enumerate(zip(actual, expected)) if a != b),
                       min(len(actual), len(expected)))
            raise SystemExit(f"{name} at byte {pos}: expected {expected[pos:pos+80]!r}, "
                             f"got {actual[pos:pos+80]!r}")

    # docs/expr.md and docs/benchmarks.md in the archived TVA tree.
    predicate = "@carat > 1 and @cut eq q(Premium) and @price < 3000"
    for mode, source, count in [
        ("eval", "@price / @carat", 53940),
        ("eval", "[@carat, @cut, @price]", 53940),
        ("extend", "@price / @carat as @price_per_carat", 53940),
        ("extend", "[@price / @carat as @price_per_carat, @carat as @carat_rounded]", 53940),
        ("mutate", "@price / @carat as @price", 53940),
        ("skip-null", f"if({predicate}, @0, null)", 40),
        ("filter", "@price > 10000", 5222),
        ("filter", predicate, 40),
    ]:
        args = ["-H", "-E", source, diamonds]
        expected = run(legacy, "-m", mode, *args)
        if expected.count(b"\n") != count + 1:
            raise SystemExit(f"Unexpected row count for {mode} {source}")
        expression = source.replace("@cut eq q(Premium)", "str:eq(@cut,q(Premium))")
        if mode == "skip-null":
            old = b'if(@carat > 1 and @cut eq "Premium" and @price < 3000, @0, null)'
            header, rows = expected.split(b"\n", 1)
            expect(header, old, "TVA skip-null header")
            expected = old.replace(b'@cut eq "Premium"', b'str:eq(@cut, "Premium")') + b"\n" + rows
        expect(run(current, "-m", mode, "-H", "-E", expression, diamonds),
               expected, f"{mode} {source}")
        if mode in ("extend", "mutate"):
            expect(run([tva, mode], *args), expected, f"tva {mode} {source}")

    for command in [legacy, current]:
        # Rebinding a name masks its column, but the positional reference
        # still reads the input in both inline and header modes.
        shadow = "@price*2 as @price; @price + @1"
        expect(run(command, "-n", "price,id", "-r", "010,001", "-E", shadow),
               b"30\n", "inline column shadowing")
        expect(run(command, "-H", "-E", shadow, "stdin", data=b"price\tid\n010\t001\n"),
               b"@price + @1\n30\n", "file column shadowing")
        for source, expected in [("@id", b"id\n1\n2\n"), ("@n", b"n\n9007199254740993\n2.5\n")]:
            expect(run(command, "-H", "-E", source, inputs), expected, source)
    expect(run(legacy, "-H", "-E", "@label", inputs), b"label\nnull\nxy\n", "TVA null")
    expect(run(current, "-H", "-E", "@label", inputs), b"label\n\nxy\n", "hxe null")
    identifier = b"id\n001\n99999999999999999999999999\n"
    args = ["-H", "-E", "@id", "stdin"]
    expect(run(legacy, *args, data=identifier), b"id\n1\n100000000000000000000000000\n", "TVA ID")
    overflow = (b"hxe: stdin:3: Overflow at bytes 0..3 "
                b"(Integer in input column 1 is outside the signed 64-bit range)\n")
    expect(run(current, *args, data=identifier, error=overflow), b"id\n1\n", "hxe overflow")
    expect(run(current, "--text-column", "@id", *args, data=identifier), identifier, "text IDs")

    with tempfile.TemporaryDirectory() as folder:
        a, b = Path(folder) / "a.tsv", Path(folder) / "b.tsv"
        a.write_bytes(b"price\tid\n100\t007\n10\t010\n")
        b.write_bytes(b"id\tprice\n008\t110\n")
        source = "default(@__sum,0)+@price as @__sum; [@__index,@id,@__sum]"
        expected = b"@__index\tid\t@__sum\n1\t7\t100\n2\t10\t110\n3\t8\t220\n"
        for command in [legacy, current]:
            expect(run(command, "-H", "-E", source, a, b), expected, "file order")
            expect(run(command, "-H", "-E", source, b),
                   b"@__index\tid\t@__sum\n1\t8\t110\n", "new command resets the session")
        expect(run(current, "--text-column", "@id", "-H", "-E", source, a, b),
               b"@__index\tid\t@__sum\n1\t007\t100\n2\t010\t110\n3\t008\t220\n", "text IDs across files")
        nested = "[@__index,@id,default(@__sum,0)+@price as @__sum]"
        expect(run(legacy, "-H", "-E", nested, a, b), expected.replace(b"@__sum", b"__sum"), nested)
        error = f"hxe: {a}:2: UnknownName at bytes 22..28\n".encode()
        expect(run(current, "-H", "-E", nested, a, b, error=error), b"@__index\tid\t__sum\n", nested)

    group = ["-r", "100", "-E", "regex_extract('abc','(a)(b)',1.5)"]
    expect(run(legacy, *group), b"b\n", "TVA group")
    group[-1] = "str:regex_extract('abc','(a)(b)',group=1.5)"
    expect(run(current, *group, error=b"hxe: <inline>:1: Domain at bytes 0..17\n"), b"", "hxe group")

    # Both conversions fail on the second record. Check the first error and partial output.
    data = b"price\tqty\n1\t2\nB\tC\nD\t1\n"
    args = ["-H", "-E", "int(@price) + int(@qty)", "stdin"]
    for command, error in [
        (legacy, b"Error: Error processing file: Type error: int: cannot convert 'B' to integer\n"),
        (current, b"hxe: stdin:3: Type at bytes 0..3 (Cannot convert the text argument to an integer)\n"),
    ]:
        expect(run(command, *args, data=data, error=error), b"int(@price) + int(@qty)\n3\n", "first error")
    print("Checked five output modes, two aliases, column inference, cross-file state and first errors")


if __name__ == "__main__":
    check_legacy(root.parent / "tva/target/debug/tva")
