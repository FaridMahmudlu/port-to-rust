"""Build the strangler shim: upstream's wcwidth package with wcwidth() and
wcswidth() served by the Rust extension.

usage: make_shim.py <upstream package dir> <extension .so> <out dir>

The upstream sources are copied unchanged. The two original modules are also
kept as `_wcwidth_py` / `_wcswidth_py` (the Rust side hands them the argument
shapes it does not model), and one rebinding line is appended to each of
`_wcwidth.py` and `_wcswidth.py`, so every internal caller in the package
(width(), wrap(), clip(), ...) goes through Rust as well.
"""
import shutil
import sys
from pathlib import Path

src, so, out = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])
pkg = out / "wcwidth"
if pkg.exists():
    shutil.rmtree(pkg)
shutil.copytree(src, pkg, ignore=shutil.ignore_patterns("__pycache__", "*.so"))
shutil.copy(so, pkg / "_wcwidth_rs.so")
shutil.copy(pkg / "_wcwidth.py", pkg / "_wcwidth_py.py")
shutil.copy(pkg / "_wcswidth.py", pkg / "_wcswidth_py.py")
with open(pkg / "_wcwidth.py", "a", encoding="utf-8") as f:
    f.write("\n\n# --- port-to-rust shim ---\n"
            "from ._wcwidth_rs import wcwidth as _rs_wcwidth  # noqa: E402\n"
            "_py_doc = wcwidth.__doc__\n"
            "wcwidth = lru_cache(maxsize=1024)(_rs_wcwidth)\n"
            "# introspection stays upstream's (tests assert wcwidth.__module__)\n"
            "wcwidth.__module__, wcwidth.__doc__ = __name__, _py_doc\n")
with open(pkg / "_wcswidth.py", "a", encoding="utf-8") as f:
    f.write("\n\n# --- port-to-rust shim ---\n"
            "from ._wcwidth_rs import wcswidth  # noqa: E402,F811\n")
print(f"shim: {pkg}")
