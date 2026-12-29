# Test fonts

`cff-subset.otf` is Source Han Sans SC Regular (Adobe, SIL Open Font
License 1.1; the licence text is `crates/helixlang-figure/assets/fonts/OFL-Noto.txt`), cut to the
letters `H`, `e`, `l` and `o` with:

```console
$ python -m fontTools.subset SourceHanSansSC-Regular.otf --text="Helo" \
    --output-file=tests/fixtures/cff-subset.otf --no-hinting --desubroutinize \
    --drop-tables+=GSUB,GPOS,GDEF,DSIG
```

The PDF writer needs a face whose outlines are a `CFF ` table rather than
`glyf` to exercise the other CID font flavour; the built-in faces are all
TrueType.
