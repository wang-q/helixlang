# mhchem in HelixTeX

HelixTeX distributes a selection from the [mhchem bundle](https://ctan.org/pkg/mhchem)
dated 2024-01-29. The upstream author and maintainer is Martin Hensel.
Download the [complete original bundle](https://mirrors.ctan.org/macros/latex/contrib/mhchem.zip)
from CTAN, including its manifest, manuals, hpstatement and rsphrase packages.

This distribution contains two files from that bundle, both byte-for-byte
unchanged. Omitting the rest of the bundle is the only change to the upstream
distribution. The selected files retain their original notices.

- `mhchem.sty`, v4.10, copyright 2004–2024 Martin Hensel, is distributed
  under the LaTeX Project Public License 1.3c.
  SHA-256 `ab1e2c5a3dae5735ee084cdd31209ac9ea4a3ad528d6a15e3595d99b2a2812d6`.
- `lppl-1-3c.txt` contains the license text from the LaTeX3 Project.
  SHA-256 `5f05fcf6ef25a6c31bccd2df7c0c46b23107bbeb2ce5cdba74efb5cc357f4dbb`.

HelixTeX supplies its own macro interpreter, selects `version=4` and loads
`helixtex.tex` after the package. This separate MIT-licensed driver maps
presentation commands to the host's math syntax. It adapts script placement,
fonts, spacing, Greek letters, arrows and bonds and groups each formula.
HelixTeX implements a subset of the TeX and expl3 operations required by
these definitions. Report integration issues to the
[HelixTeX project](https://github.com/wang-q/helixtex/issues).
