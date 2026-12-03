"""Build the strangler shim: upstream's markupsafe package with the Rust module
as `markupsafe._speedups` (the seam upstream's own C extension fills), and
Markup.striptags routed through Rust's tag scanner and whitespace collapse.

usage: make_shim.py <upstream src/markupsafe> <extension .so> <out dir>
"""
import shutil
import sys
from pathlib import Path

src, so, out = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])
pkg = out / "markupsafe"
if pkg.exists():
    shutil.rmtree(pkg)
shutil.copytree(src, pkg, ignore=shutil.ignore_patterns("__pycache__", "*.so", "*.c"))
shutil.copy(so, pkg / "_speedups.so")
with open(pkg / "__init__.py", "a", encoding="utf-8") as f:
    f.write('''

# --- port-to-rust shim ---
from ._speedups import _striptags_collapse as _rs_striptags_collapse  # noqa: E402


def _rs_striptags(self: Markup, /) -> str:
    return self.__class__(_rs_striptags_collapse(str(self))).unescape()


_rs_striptags.__doc__ = Markup.striptags.__doc__
_rs_striptags.__name__ = _rs_striptags.__qualname__ = "striptags"
Markup.striptags = _rs_striptags  # type: ignore[method-assign]
''')
print(f"shim: {pkg}")
