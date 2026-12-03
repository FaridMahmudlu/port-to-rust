#!/usr/bin/env python3
"""Analyze a source project before porting it to Rust.

Produces an inventory (languages, LOC, build systems, dependencies, tests),
a local module dependency graph, a suggested porting order (leaves first,
cycles grouped), and per-file risk markers.

Standard library only. Python 3.8+.

Usage:
    python3 analyze_project.py <project-root> [--out REPORT.md] [--json analysis.json]
                               [--exclude DIR ...] [--top N] [--include-aux]
"""
from __future__ import annotations

import argparse
import json
import os
import re
import sys
from collections import Counter, defaultdict

SKIP_DIRS = {
    ".git", ".hg", ".svn", "node_modules", "target", "build", "dist", "out",
    "__pycache__", ".venv", "venv", "env", ".env", ".tox", ".mypy_cache",
    ".pytest_cache", ".next", ".expo", ".gradle", "Pods", "DerivedData",
    "coverage", ".idea", ".vscode", "vendor", "third_party", "external",
    "site-packages", ".cache", "cmake-build-debug", "cmake-build-release",
}

LANG_BY_EXT = {
    ".c": "c", ".h": "c-header",
    ".cc": "cpp", ".cpp": "cpp", ".cxx": "cpp", ".c++": "cpp",
    ".hh": "cpp", ".hpp": "cpp", ".hxx": "cpp", ".h++": "cpp", ".ipp": "cpp",
    ".py": "python", ".pyi": "python", ".pyx": "python",
    ".ts": "typescript", ".tsx": "typescript", ".mts": "typescript", ".cts": "typescript",
    ".js": "javascript", ".jsx": "javascript", ".mjs": "javascript", ".cjs": "javascript",
    ".go": "go", ".java": "java",
    ".rs": "rust",
}

BUILD_FILES = {
    "Makefile": "make", "makefile": "make", "GNUmakefile": "make",
    "CMakeLists.txt": "cmake", "meson.build": "meson", "configure.ac": "autotools",
    "BUILD": "bazel", "BUILD.bazel": "bazel", "WORKSPACE": "bazel", "MODULE.bazel": "bazel",
    "SConstruct": "scons", "conanfile.txt": "conan", "conanfile.py": "conan", "vcpkg.json": "vcpkg",
    "setup.py": "setuptools", "setup.cfg": "setuptools", "pyproject.toml": "pyproject",
    "requirements.txt": "pip", "Pipfile": "pipenv", "poetry.lock": "poetry", "uv.lock": "uv",
    "package.json": "npm", "yarn.lock": "yarn", "pnpm-lock.yaml": "pnpm", "bun.lockb": "bun",
    "tsconfig.json": "typescript", "app.json": "expo/rn-config", "metro.config.js": "react-native",
    "Podfile": "cocoapods", "build.gradle": "gradle", "build.gradle.kts": "gradle",
    "Cargo.toml": "cargo", "Dockerfile": "docker",
    "go.mod": "go-modules", "go.work": "go-modules", "pom.xml": "maven",
    "settings.gradle": "gradle", "settings.gradle.kts": "gradle",
    "Makefile.am": "autotools", "configure.in": "autotools", "premake5.lua": "premake",
    "build.zig": "zig", "Package.swift": "swiftpm", "binding.gyp": "node-gyp",
}
# Build files recognized by extension (Visual Studio, Xcode, qmake).
BUILD_SUFFIXES = {".sln": "msbuild", ".vcxproj": "msbuild", ".csproj": "msbuild",
                  ".pro": "qmake", ".xcodeproj": "xcode", ".xcworkspace": "xcode"}

# Source languages the analyzer counts but does not parse. They still matter: native
# modules of an RN app, Objective-C glue, a Kotlin Android layer, assembly.
OTHER_SOURCE_EXT = {
    ".m": "objective-c", ".mm": "objective-c++", ".swift": "swift", ".kt": "kotlin",
    ".kts": "kotlin", ".cs": "c#", ".rb": "ruby", ".php": "php", ".lua": "lua",
    ".zig": "zig", ".s": "assembly", ".asm": "assembly", ".cu": "cuda", ".scala": "scala",
    ".dart": "dart",
}

# C++ markers used to decide whether a .h header is C or C++ in mixed projects.
CPP_HEADER_RE = re.compile(
    r"^\s*(namespace\b|template\s*<|class\s+\w+[^;]*\{|using\s+namespace\b|"
    r"#\s*include\s*<(string|vector|memory|map|iostream|utility|type_traits|cstdint|cstddef|"
    r"algorithm|functional|array|optional|chrono)>)|\bstd::|\bconstexpr\b",
    re.M,
)

RISK_PATTERNS = {
    "c": {
        "manual-memory": r"\b(malloc|calloc|realloc|free)\s*\(",
        "goto": r"\bgoto\b",
        "setjmp/longjmp": r"\b(setjmp|longjmp)\s*\(",
        "union": r"\bunion\b",
        "preprocessor-conditional": r"^\s*#\s*(if|ifdef|ifndef)\b",
        "function-pointer": r"\(\s*\*\s*\w+\s*\)\s*\(",
        "threads": r"\bpthread_\w+|\bthrd_\w+",
        "globals-static": r"^\s*static\s+(?!inline)[\w\s\*]+\s+\w+\s*(=|;)",
        "varargs": r"\bva_(start|arg|end)\b",
        "unsafe-string-fn": r"\b(strcpy|strcat|sprintf|gets)\s*\(",
        "signals": r"\bsignal\s*\(|\bsigaction\b",
        "ctype-classification": r"\b(isspace|isdigit|isalpha|isalnum|ispunct|toupper|tolower)\s*\(",
        "c-string-scan": r"\b(fgets|strlen|strchr|strrchr|strncpy|strtok)\s*\(",
    },
    "cpp": {
        "manual-memory": r"\bnew\b|\bdelete\b",
        "virtual": r"\bvirtual\b",
        "templates": r"\btemplate\s*<",
        "exceptions": r"\bthrow\b|\btry\s*\{",
        "shared_ptr": r"\bshared_ptr\b|\bweak_ptr\b",
        "multiple-inheritance": r"class\s+\w+\s*:\s*[^{]*,",
        "operator-overload": r"\boperator\s*[^\w\s(]",
        "threads": r"std::(thread|mutex|atomic|async|condition_variable)",
        "preprocessor-conditional": r"^\s*#\s*(if|ifdef|ifndef)\b",
        "dynamic_cast": r"\bdynamic_cast\b",
        "goto": r"\bgoto\b",
    },
    "python": {
        "eval/exec": r"\b(eval|exec)\s*\(",
        "dynamic-attr": r"\b(getattr|setattr|delattr|hasattr)\s*\(|__getattr__|__setattr__",
        "metaclass": r"metaclass\s*=|__new__\s*\(",
        "dynamic-import": r"importlib|__import__\s*\(",
        "async": r"\basync\s+def\b|\bawait\b|asyncio",
        "threads/processes": r"\bthreading\b|\bmultiprocessing\b|concurrent\.futures",
        "global-state": r"^\s*global\s+\w+",
        "kwargs": r"\*\*\w+",
        "mutable-default-arg": r"def\s+\w+\([^)]*=\s*(\[\]|\{\}|set\(\))",
        "c-extension/ctypes": r"\bctypes\b|\bcffi\b|\bcython\b",
        "numpy/pandas": r"\b(numpy|pandas)\b",
        "float-formatting": r"\bround\s*\(|:\.\d+f",
        "regex": r"\bre\.(compile|match|search|fullmatch|sub|subn|findall|finditer|split)\s*\(",
        "unicode-categories": r"\.(isdecimal|isdigit|isnumeric|isalpha|isalnum|isspace)\s*\(|\bunicodedata\b",
    },
    "typescript": {
        "any": r":\s*any\b|\bas\s+any\b|<any>",
        "eval": r"\beval\s*\(|new\s+Function\s*\(",
        "non-null-assertion": r"\w!\.",
        "async": r"\basync\b|\bawait\b|Promise\.",
        "timers": r"\bset(Timeout|Interval|Immediate)\s*\(",
        "event-emitter": r"EventEmitter|\.on\(\s*['\"]",
        "inheritance": r"\bclass\s+\w+\s+extends\b",
        "decorators": r"^\s*@\w+",
        "loose-equality": r"[^=!]==[^=]|!=[^=]",
        "number-parsing": r"\bparse(Int|Float)\s*\(|\bNumber\s*\(",
        "bitwise-int-coercion": r"\|\s*0\b|>>>\s*0",
        "json": r"JSON\.(parse|stringify)",
        "regex": r"new\s+RegExp\s*\(|\.(test|exec|matchAll|match|replace|replaceAll|split)\s*\(\s*/|/[gimsuyd]*\.(test|exec)\s*\(",
        "number-formatting": r"\.toFixed\s*\(|\.toPrecision\s*\(|\bString\s*\(\s*\w+\s*\)",
        "react/ui": r"from\s+['\"](react|react-native)['\"]",
    },
}
RISK_PATTERNS["go"] = {
    "goroutines": r"\bgo\s+(func\b|[\w.]+\()",
    "channels/select": r"\bchan\b|\bselect\s*\{",
    "unsafe/cgo": r'\bunsafe\.|import\s+"C"',
    "reflection": r"\breflect\.",
    "panic/recover": r"\bpanic\(|\brecover\(\)",
    "defer": r"\bdefer\b",
    "maps (random iteration order)": r"\bmap\[",
    "interface{}/any": r"interface\{\}|\bany\b",
    "init-functions": r"^func\s+init\s*\(",
    "fmt-formatting": r"\bfmt\.(Sprint|Print|Fprint|Errorf)\w*\(",
    "json": r"\bjson\.(Marshal|Unmarshal|NewEncoder|NewDecoder)",
    "sync/atomic": r"\bsync\.\w+|\batomic\.\w+",
    "numeric-conversions": r"\b(u?int(8|16|32|64)?|float(32|64)|byte|rune)\(",
}
RISK_PATTERNS["java"] = {
    "reflection": r"Class\.forName|getDeclared(Method|Field|Constructor)s?\(|\.invoke\(|Proxy\.newProxyInstance",
    "inheritance": r"\bextends\s+\w+|\babstract\s+class\b",
    "concurrency": r"\bsynchronized\b|\bvolatile\b|\bnew\s+Thread\b|\bExecutor\w*|CompletableFuture|\bAtomic[A-Z]\w*",
    "null-checks": r"[=!]=\s*null\b|@Nullable",
    "checked-exceptions": r"\bthrows\s+\w+",
    "hash-collections (iteration order)": r"\bHash(Map|Set)\b",
    "number-formatting": r"String\.format\(|\.printf\(|\bDouble\.toString\(|DecimalFormat",
    "locale-sensitive": r"\.to(Upper|Lower)Case\(\s*\)|\bLocale\b|NumberFormat|SimpleDateFormat",
    "regex/split": r"\.split\(|Pattern\.compile|\.replaceAll\(|\.matches\(",
    "big-numbers": r"\bBig(Decimal|Integer)\b",
    "dependency-injection": r"@(Autowired|Inject|Component|Service|Repository|Bean|Configuration)\b",
    "serialization": r"\bSerializable\b|@Json\w+|ObjectMapper",
    "native/jni": r"\bnative\s+[\w<>\[\]]+\s+\w+\s*\(",
}
RISK_PATTERNS["javascript"] = RISK_PATTERNS["typescript"]

TEST_FILE_RE = re.compile(
    r"(^tests?\.(py|[cm]?[tj]sx?)$|^test_.*\.py$|.*_test\.py$|.*\.(test|spec)\.(t|j)sx?$|.*_test\.(c|cc|cpp)$|"
    r".*[_-]tests?\.(c|cc|cpp|cxx)$|^tests?[_-].*\.(c|cc|cpp|cxx)$|^test.*\.(c|cc|cpp)$|.*_test\.go$|.*(Test|Tests|IT)\.java$)",
    re.IGNORECASE,
)
TEST_DIR_NAMES = {"test", "tests", "__tests__", "spec", "specs", "testing", "unittest", "e2e",
                  "regress", "regression", "testsuite", "test-suite", "t"}


def is_test_path(rel: str) -> bool:
    parts = rel.replace("\\", "/").split("/")
    if any(p.lower() in TEST_DIR_NAMES or re.match(r"^[A-Z]\w*[a-z]Tests?$", p) for p in parts[:-1]):
        return True  # also Xcode/.NET style test targets: FooTests/, BarTest/
    return bool(TEST_FILE_RE.match(parts[-1]))


# Non-production code: kept out of the porting order, production LOC and risk totals,
# and listed separately (it is ported only if the plan says so).
AUX_DIR_ROLES = {
    "examples": "example", "example": "example", "samples": "example", "sample": "example",
    "demo": "example", "demos": "example",
    "fuzz": "fuzzing", "fuzzing": "fuzzing", "fuzzers": "fuzzing",
    "bench": "benchmark", "benches": "benchmark", "benchmark": "benchmark",
    "benchmarks": "benchmark",
    "docs": "docs", "doc": "docs",
}
AUX_FILE_RE = [
    (re.compile(r"^(\.?[\w.-]+\.config|\.\w+rc)\.(c|m)?(j|t)s$", re.I), "config"),
    (re.compile(r"^(setup|noxfile|fabfile|conftest)\.py$", re.I), "config"),
    (re.compile(r".*fuzz.*\.(c|cc|cpp|py|(t|j)sx?|go|java)$", re.I), "fuzzing"),
    (re.compile(r"^(.*[_.-])?bench(mark)?s?([_.-].*)?\.(c|cc|cpp|py|(t|j)sx?|go|java)$", re.I), "benchmark"),
    (re.compile(r"^.*[a-z0-9]Bench(mark)?s?\.(go|java|(t|j)sx?)$"), "benchmark"),  # FooBenchmark.java
]


def aux_role(rel: str, lang: str = "") -> str | None:
    parts = rel.replace("\\", "/").split("/")
    dirs = parts[:-1]
    if lang == "java" and "src" in dirs:
        dirs = dirs[: dirs.index("src")]  # package dirs (com/example/...) are not roles
    for p in dirs:
        role = AUX_DIR_ROLES.get(p.lower())
        if role == "docs" and lang in ("go", "java"):
            continue  # Go/Java code under doc/ is a real package (e.g. cobra/doc)
        if role:
            return role
    for rx, role in AUX_FILE_RE:
        if rx.match(parts[-1]):
            return role
    return None


def read_text(path: str) -> str:
    try:
        with open(path, "r", encoding="utf-8", errors="replace") as fh:
            return fh.read()
    except OSError:
        return ""


def count_loc(text: str, lang: str) -> int:
    """Rough non-blank, non-comment line count."""
    n = 0
    in_block = False
    line_comment = "#" if lang == "python" else "//"
    for raw in text.splitlines():
        line = raw.strip()
        if not line:
            continue
        if lang != "python":
            if in_block:
                if "*/" in line:
                    in_block = False
                    line = line.split("*/", 1)[1].strip()
                    if not line:
                        continue
                else:
                    continue
            if line.startswith("/*"):
                if "*/" not in line:
                    in_block = True
                continue
        if line.startswith(line_comment):
            continue
        n += 1
    return n


# ---------------------------------------------------------------- import parsing

PY_IMPORT_RE = re.compile(
    r"^[ \t]*(?:from[ \t]+(\.*[\w\.]*)[ \t]+import[ \t]+(\([^)]*\)|[^\n#;]+)|import[ \t]+([^\n#;]+))", re.M
)
JS_IMPORT_RE = re.compile(
    r"""(?:import\s[^'"]*?from\s*|import\s*\(\s*|require\s*\(\s*|export\s[^'"]*?from\s*|import\s+)['"]([^'"]+)['"]"""
)
C_INCLUDE_RE = re.compile(r'^\s*#\s*include\s*([<"])([^>"]+)[>"]', re.M)


def py_module_name(rel: str) -> str:
    mod = rel[:-3] if rel.endswith(".py") else rel.rsplit(".", 1)[0]
    mod = mod.replace("\\", "/").replace("/", ".")
    if mod.endswith(".__init__"):
        mod = mod[: -len(".__init__")]
    return mod


def resolve_python(rel: str, text: str, py_index: dict) -> tuple[set, set]:
    local, external = set(), set()
    pkg_parts = py_module_name(rel).split(".")
    if not rel.endswith("__init__.py"):
        pkg_parts = pkg_parts[:-1]
    for m in PY_IMPORT_RE.finditer(text):
        candidates = []
        if m.group(3):
            for name in m.group(3).split(","):
                name = name.strip().split(" as ")[0].strip()
                if name:
                    candidates.append(name)
        else:
            base = m.group(1)
            names = [n.strip().split(" as ")[0].strip() for n in m.group(2).replace("(", "").replace(")", "").split(",")]
            if base.startswith("."):
                dots = len(base) - len(base.lstrip("."))
                parent = pkg_parts[: len(pkg_parts) - (dots - 1)] if dots > 1 else pkg_parts
                rest = base.lstrip(".")
                base = ".".join([p for p in parent + ([rest] if rest else []) if p])
            for n in names:
                if n and n != "*":
                    candidates.append(f"{base}.{n}" if base else n)
            candidates.append(base)
        for cand in candidates:
            found = None
            parts = cand.split(".")
            # try the longest suffix-matching local module (handles src/ layouts)
            for i in range(len(parts), 0, -1):
                key = ".".join(parts[:i])
                if key in py_index:
                    found = py_index[key]
                    break
            if found and found != rel:
                local.add(found)
            elif not found and cand and not cand.startswith("."):
                external.add(cand.split(".")[0])
    return local, external


def resolve_js(rel: str, text: str, all_files: set) -> tuple[set, set]:
    local, external = set(), set()
    base_dir = os.path.dirname(rel)
    exts = ["", ".ts", ".tsx", ".js", ".jsx", ".mjs", ".cjs", ".mts", ".cts",
            "/index.ts", "/index.tsx", "/index.js", "/index.jsx"]
    for m in JS_IMPORT_RE.finditer(text):
        spec = m.group(1)
        if spec.startswith("."):
            target = os.path.normpath(os.path.join(base_dir, spec)).replace("\\", "/")
            # TS allows importing "./x.js" that refers to "./x.ts"
            stems = [target]
            if re.search(r"\.(m|c)?js$", target):
                stems.append(re.sub(r"\.(m|c)?js$", "", target))
            hit = None
            for stem in stems:
                for e in exts:
                    if stem + e in all_files:
                        hit = stem + e
                        break
                if hit:
                    break
            if hit and hit != rel:
                local.add(hit)
        else:
            pkg = spec.split("/")[0] if not spec.startswith("@") else "/".join(spec.split("/")[:2])
            external.add(pkg)
    return local, external


def resolve_c(rel: str, text: str, by_basename: dict, all_files: set) -> tuple[set, set]:
    local, external = set(), set()
    base_dir = os.path.dirname(rel)
    for m in C_INCLUDE_RE.finditer(text):
        kind, inc = m.group(1), m.group(2)
        cand = os.path.normpath(os.path.join(base_dir, inc)).replace("\\", "/")
        hit = cand if cand in all_files else None
        if not hit:
            matches = by_basename.get(os.path.basename(inc), [])
            hit = matches[0] if len(matches) == 1 else None
            if not hit and matches:
                ends = [p for p in matches if p.endswith(inc)]
                hit = ends[0] if ends else None
        if hit and hit != rel:
            local.add(hit)
        elif kind == "<":
            external.add(inc)
    return local, external


GO_IMPORT_BLOCK_RE = re.compile(r"^import\s*\(([^)]*)\)", re.M)
GO_IMPORT_LINE_RE = re.compile(r'^import\s+(?:[\w.]+\s+)?"([^"]+)"', re.M)
GO_SPEC_RE = re.compile(r'(?:[\w.]+\s+)?"([^"]+)"')


def go_module_roots(root: str, build_systems: dict) -> list:
    """(module path, directory relative to root) for every go.mod, longest dir first."""
    mods = []
    for rel in build_systems.get("go-modules", []):
        if not rel.endswith("go.mod"):
            continue
        m = re.search(r"^module\s+(\S+)", read_text(os.path.join(root, rel)), re.M)
        if m:
            mods.append((m.group(1), os.path.dirname(rel)))
    return sorted(mods, key=lambda x: -len(x[1]))


def resolve_go(rel: str, text: str, mods: list, go_dirs: dict) -> tuple[set, set]:
    local, external = set(), set()
    specs = GO_IMPORT_LINE_RE.findall(text)
    for block in GO_IMPORT_BLOCK_RE.findall(text):
        specs += GO_SPEC_RE.findall(block)
    for spec in specs:
        hit = None
        for mod, mdir in mods:
            if spec == mod or spec.startswith(mod + "/"):
                d = os.path.normpath(os.path.join(mdir, spec[len(mod):].lstrip("/"))).replace("\\", "/")
                d = "" if d == "." else d
                hit = go_dirs.get(d)
                break
        if hit:
            if hit != rel:
                local.add(hit)
        elif "." in spec.split("/")[0]:  # third-party (stdlib paths have no dot)
            external.add("/".join(spec.split("/")[:3]))
    return local, external


JAVA_PACKAGE_RE = re.compile(r"^\s*package\s+([\w.]+)\s*;", re.M)
JAVA_IMPORT_RE = re.compile(r"^\s*import\s+(static\s+)?([\w.]+)(\.\*)?\s*;", re.M)


def resolve_java(rel: str, text: str, java_index: dict, java_pkgs: dict) -> tuple[set, set]:
    local, external = set(), set()
    m = JAVA_PACKAGE_RE.search(text)
    pkg = m.group(1) if m else ""
    for static, name, star in JAVA_IMPORT_RE.findall(text):
        hits = []
        if star and not static:
            hits = java_pkgs.get(name, [])
        else:
            parts = name.split(".")
            for i in range(len(parts), 0, -1):  # a.b.C.inner / static a.b.C.m -> a.b.C
                if ".".join(parts[:i]) in java_index:
                    hits = [java_index[".".join(parts[:i])]]
                    break
        if hits:
            local.update(h for h in hits if h != rel)
        else:
            parts = name.split(".")
            if parts[:2] != ["java", "lang"]:
                pkg_parts = [x for x in (parts if star else parts[:-1]) if x[:1].islower()] or parts[:1]
                depth = 2 if parts[0] in ("java", "javax", "jakarta") else 3
                external.add(".".join(pkg_parts[:depth]))
    # same-package classes need no import: link by simple name
    stripped = re.sub(r"//[^\n]*|/\*.*?\*/|\"(?:\\.|[^\"\\])*\"", " ", text, flags=re.S)
    for other in java_pkgs.get(pkg, []):
        if other != rel:
            simple = os.path.splitext(os.path.basename(other))[0]
            if re.search(r"\b" + re.escape(simple) + r"\b", stripped):
                local.add(other)
    return local, external


# ---------------------------------------------------------------- graph helpers

def tarjan_scc(nodes, edges):
    index, low, on_stack, stack, result = {}, {}, set(), [], []
    counter = [0]
    sys.setrecursionlimit(max(10000, len(nodes) * 4))

    def strong(v):
        index[v] = low[v] = counter[0]
        counter[0] += 1
        stack.append(v)
        on_stack.add(v)
        for w in edges.get(v, ()):
            if w not in index:
                strong(w)
                low[v] = min(low[v], low[w])
            elif w in on_stack:
                low[v] = min(low[v], index[w])
        if low[v] == index[v]:
            comp = []
            while True:
                w = stack.pop()
                on_stack.discard(w)
                comp.append(w)
                if w == v:
                    break
            result.append(sorted(comp))

    for v in sorted(nodes):
        if v not in index:
            strong(v)
    # Tarjan emits SCCs in reverse topological order of the condensation:
    # a component is emitted only after everything it depends on → leaves first.
    return result


def unit_key(rel: str, lang: str) -> str:
    """Group C/C++ header+source pairs, and Go packages (directories), into one unit."""
    if lang in ("c", "cpp", "c-header"):
        return os.path.splitext(rel)[0]
    if lang == "go":
        return (os.path.dirname(rel) or ".") + "/"
    return rel


# ---------------------------------------------------------------- main analysis

def analyze(root: str, extra_excludes: list, include_aux: bool = False) -> dict:
    root = os.path.abspath(root)
    skip = SKIP_DIRS | set(extra_excludes)
    files = {}
    build_systems = defaultdict(list)
    other_sources = defaultdict(lambda: {"files": 0, "loc": 0})
    other_test_files = []
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = sorted(d for d in dirnames if d not in skip and not d.startswith(".") or d in (".github",))
        for d in dirnames:
            if os.path.splitext(d)[1] in BUILD_SUFFIXES:  # Xcode bundles are directories
                build_systems[BUILD_SUFFIXES[os.path.splitext(d)[1]]].append(
                    os.path.relpath(os.path.join(dirpath, d), root).replace("\\", "/"))
        dirnames[:] = [d for d in dirnames if os.path.splitext(d)[1] not in BUILD_SUFFIXES]
        for fn in sorted(filenames):
            full = os.path.join(dirpath, fn)
            rel = os.path.relpath(full, root).replace("\\", "/")
            ext = os.path.splitext(fn)[1].lower()
            if fn in BUILD_FILES:
                build_systems[BUILD_FILES[fn]].append(rel)
            elif os.path.splitext(fn)[1] in BUILD_SUFFIXES and not (
                    ext == ".pro" and not re.search(r"^\s*(SOURCES|TEMPLATE|QT)\s*[+]?=", read_text(full), re.M)):
                build_systems[BUILD_SUFFIXES[os.path.splitext(fn)[1]]].append(rel)
            if fn.endswith(".d.ts"):
                continue
            lang = LANG_BY_EXT.get(ext)
            if lang:
                files[rel] = {"lang": lang}
            elif ext in OTHER_SOURCE_EXT:
                o = other_sources[OTHER_SOURCE_EXT[ext]]
                o["files"] += 1
                o["loc"] += sum(1 for line in read_text(full).splitlines() if line.strip())
            if not lang and is_test_path(rel) and ext not in (".md", ".rst", ".png", ".jpg", ".gif"):
                other_test_files.append(rel)  # pg_regress SQL, TAP .t, shell, expected output

    langs_present = {f["lang"] for f in files.values()}
    for rel, info in files.items():
        if info["lang"] == "c-header":
            if "cpp" not in langs_present:
                info["lang"] = "c"
            elif "c" not in langs_present:
                info["lang"] = "cpp"
            else:  # mixed project: decide per header from its content
                info["lang"] = "cpp" if CPP_HEADER_RE.search(read_text(os.path.join(root, rel))) else "c"

    all_files = set(files)
    by_basename = defaultdict(list)
    py_index = {}
    for rel, info in files.items():
        by_basename[os.path.basename(rel)].append(rel)
        if info["lang"] == "python":
            mod = py_module_name(rel)
            parts = mod.split(".")
            for i in range(len(parts)):  # register suffixes to tolerate src/ layouts
                py_index.setdefault(".".join(parts[i:]), rel)

    go_mods = go_module_roots(root, build_systems)
    go_dirs = {}  # package directory -> one non-test file in it (graph uses unit_key)
    java_index, java_pkgs = {}, defaultdict(list)
    for rel, info in files.items():
        if info["lang"] == "go" and not rel.endswith("_test.go"):
            go_dirs.setdefault(os.path.dirname(rel), rel)
        elif info["lang"] == "java":
            m = JAVA_PACKAGE_RE.search(read_text(os.path.join(root, rel)))
            pkg = m.group(1) if m else ""
            java_pkgs[pkg].append(rel)
            cls = os.path.splitext(os.path.basename(rel))[0]
            java_index[f"{pkg}.{cls}" if pkg else cls] = rel

    external_deps = defaultdict(Counter)
    for rel, info in files.items():
        text = read_text(os.path.join(root, rel))
        lang = info["lang"]
        info["loc"] = count_loc(text, lang)
        info["test"] = is_test_path(rel)
        info["aux"] = None if (info["test"] or include_aux) else aux_role(rel, lang)
        risks = {}
        for name, pat in RISK_PATTERNS.get(lang, {}).items():
            c = len(re.findall(pat, text, re.M))
            if c:
                risks[name] = c
        info["risks"] = risks
        if lang == "python":
            local, ext = resolve_python(rel, text, py_index)
        elif lang in ("typescript", "javascript"):
            local, ext = resolve_js(rel, text, all_files)
        elif lang in ("c", "cpp"):
            local, ext = resolve_c(rel, text, by_basename, all_files)
        elif lang == "go":
            local, ext = resolve_go(rel, text, go_mods, go_dirs)
        elif lang == "java":
            local, ext = resolve_java(rel, text, java_index, java_pkgs)
        else:
            local, ext = set(), set()
        info["imports"] = sorted(local)
        for e in ext:
            external_deps[lang][e] += 1

    # Declared dependencies from manifests
    declared = {}
    rn = False
    for rel in build_systems.get("npm", []):
        try:
            pkg = json.loads(read_text(os.path.join(root, rel)) or "{}")
        except json.JSONDecodeError:
            continue
        deps = {}
        for key in ("dependencies", "devDependencies", "peerDependencies"):
            for k, v in (pkg.get(key) or {}).items():
                deps[k] = f"{v} ({key})"
        declared[rel] = deps
        if "react-native" in deps or "expo" in deps:
            rn = True
    for rel in build_systems.get("pip", []):
        lines = [l.strip() for l in read_text(os.path.join(root, rel)).splitlines()]
        declared[rel] = {re.split(r"[<>=!~\[; ]", l, maxsplit=1)[0]: l for l in lines if l and not l.startswith(("#", "-"))}
    for rel in build_systems.get("pyproject", []):
        text = read_text(os.path.join(root, rel))
        deps = {}
        try:
            import tomllib  # Python 3.11+
            data = tomllib.loads(text)
            for d in (data.get("project", {}).get("dependencies") or []):
                deps[re.split(r"[<>=!~\[; ]", d, 1)[0]] = d
            for k, v in (data.get("tool", {}).get("poetry", {}).get("dependencies") or {}).items():
                deps[k] = str(v)
        except Exception:  # noqa: BLE001 - best effort on older Pythons / odd files
            for m in re.finditer(r'^\s*"([A-Za-z0-9_.\-]+)[^"]*"\s*,?\s*$', text, re.M):
                deps[m.group(1)] = m.group(0).strip()
        declared[rel] = deps
    for rel in build_systems.get("cmake", []):
        text = read_text(os.path.join(root, rel))
        found = re.findall(r"find_package\s*\(\s*(\w+)", text, re.I)
        found += re.findall(r"pkg_check_modules\s*\(\s*\w+\s+(?:REQUIRED\s+)?([\w\-]+)", text, re.I)
        if found:
            declared[rel] = {f: "find_package/pkg_check_modules" for f in found}

    for rel in build_systems.get("go-modules", []):
        if rel.endswith("go.mod"):
            text = read_text(os.path.join(root, rel))
            deps = {}
            for block in re.findall(r"^require\s*\(([^)]*)\)", text, re.M):
                for line in block.splitlines():
                    parts = line.split("//")[0].split()
                    if len(parts) >= 2:
                        deps[parts[0]] = parts[1] + (" (indirect)" if "indirect" in line else "")
            for mod, ver in re.findall(r"^require\s+([^\s(]\S*)\s+(\S+)", text, re.M):
                deps[mod] = ver
            declared[rel] = deps
    for rel in build_systems.get("maven", []):
        text = read_text(os.path.join(root, rel))
        deps = {}
        for block in re.findall(r"<dependency>(.*?)</dependency>", text, re.S):
            g = re.search(r"<groupId>([^<]+)</groupId>", block)
            a = re.search(r"<artifactId>([^<]+)</artifactId>", block)
            v = re.search(r"<version>([^<]+)</version>", block)
            sc = re.search(r"<scope>([^<]+)</scope>", block)
            if g and a:
                deps[f"{g.group(1).strip()}:{a.group(1).strip()}"] = (
                    (v.group(1).strip() if v else "managed") + (f" ({sc.group(1).strip()})" if sc else ""))
        declared[rel] = deps
    for rel in build_systems.get("gradle", []):
        if "settings.gradle" in rel:
            continue
        text = read_text(os.path.join(root, rel))
        deps = {}
        for conf, coord in re.findall(
                r"^\s*(implementation|api|compileOnly|runtimeOnly|testImplementation|testRuntimeOnly|annotationProcessor)"
                r"\s*\(?\s*['\"]([^'\"]+)['\"]", text, re.M):
            parts = coord.split(":")
            if len(parts) >= 2:
                deps[":".join(parts[:2])] = (parts[2] if len(parts) > 2 else "managed") + f" ({conf})"
        declared[rel] = deps

    # Module graph on porting units (production code only)
    unit_lang, unit_files = {}, defaultdict(list)
    for rel, info in files.items():
        if info["test"] or info["aux"] or info["lang"] == "rust":
            continue
        u = unit_key(rel, info["lang"])
        unit_files[u].append(rel)
        unit_lang[u] = info["lang"]
    edges = defaultdict(set)
    for u, rels in unit_files.items():
        for rel in rels:
            for dep in files[rel]["imports"]:
                du = unit_key(dep, files[dep]["lang"])
                if du in unit_files and du != u:
                    edges[u].add(du)
    sccs = tarjan_scc(list(unit_files), edges)
    fan_in = Counter(d for u in edges for d in edges[u])

    order = []
    for comp in sccs:
        loc = sum(files[f]["loc"] for u in comp for f in unit_files[u])
        risk = sum(sum(files[f]["risks"].values()) for u in comp for f in unit_files[u])
        order.append({
            "units": comp,
            "files": sorted(f for u in comp for f in unit_files[u]),
            "cycle": len(comp) > 1,
            "loc": loc,
            "risk_markers": risk,
            "depends_on": sorted({d for u in comp for d in edges.get(u, ()) if d not in comp}),
            "fan_in": sum(fan_in[u] for u in comp),
        })

    lang_stats = defaultdict(lambda: {"files": 0, "loc": 0, "test_files": 0, "test_loc": 0,
                                      "aux_files": 0, "aux_loc": 0})
    for info in files.values():
        s = lang_stats[info["lang"]]
        if info["test"]:
            s["test_files"] += 1
            s["test_loc"] += info["loc"]
        elif info["aux"]:
            s["aux_files"] += 1
            s["aux_loc"] += info["loc"]
        else:
            s["files"] += 1
            s["loc"] += info["loc"]

    risk_totals = defaultdict(Counter)
    for info in files.values():
        if not info["test"] and not info["aux"]:
            risk_totals[info["lang"]].update(info["risks"])

    total_prod_loc = sum(s["loc"] for l, s in lang_stats.items() if l != "rust")
    return {
        "root": root,
        "languages": dict(lang_stats),
        "react_native": rn,
        "build_systems": {k: sorted(v) for k, v in build_systems.items()},
        "other_sources": {k: dict(v) for k, v in sorted(other_sources.items())},
        "other_test_files": sorted(other_test_files),
        "declared_dependencies": declared,
        "imported_external": {l: dict(c.most_common()) for l, c in external_deps.items()},
        "risk_totals": {l: dict(c.most_common()) for l, c in risk_totals.items()},
        "porting_order": order,
        "files": files,
        "suggested_strategy": "big-bang rewrite" if total_prod_loc < 5000 else "incremental (strangler fig via FFI/bindings)",
        "total_production_loc": total_prod_loc,
    }


def to_markdown(a: dict, top: int) -> str:
    out = []
    w = out.append
    w("# Migration Analysis\n")
    w(f"Project root: `{a['root']}`\n")
    w(f"Total production LOC (approx.): **{a['total_production_loc']}**  ")
    w(f"Suggested strategy: **{a['suggested_strategy']}**  ")
    if a["react_native"]:
        w("React Native detected: **yes** — port logic into a Rust core; UI stays in RN (see `references/lang/react-native.md`).  ")
    w("")
    w("## Languages\n")
    w("| Language | Files | LOC | Test files | Test LOC | Non-production files | Non-production LOC |")
    w("|---|---:|---:|---:|---:|---:|---:|")
    for lang, s in sorted(a["languages"].items(), key=lambda kv: -kv[1]["loc"]):
        w(f"| {lang} | {s['files']} | {s['loc']} | {s['test_files']} | {s['test_loc']} "
          f"| {s['aux_files']} | {s['aux_loc']} |")
    w("")
    if a.get("other_sources"):
        w("Also present, counted but not parsed (no import graph or risk markers): "
          + ", ".join(f"{k} ({v['files']} files, {v['loc']} lines)" for k, v in a["other_sources"].items())
          + ". Decide in the plan whether they stay, are ported, or sit behind FFI.\n")
    if a.get("other_test_files"):
        ex = ", ".join(f"`{p}`" for p in a["other_test_files"][:5])
        w(f"Non-source test files: **{len(a['other_test_files'])}** (for example {ex}). "
          "These are existing tests too (SQL regression, TAP, shell, expected output); "
          "use them in Phase 1.\n")
    w("## Build systems / manifests\n")
    if a["build_systems"]:
        for k, v in sorted(a["build_systems"].items()):
            w(f"- **{k}**: " + ", ".join(f"`{p}`" for p in v[:10]) + (" …" if len(v) > 10 else ""))
    else:
        w("- none detected")
    w("")
    w("## Declared dependencies\n")
    if not a["declared_dependencies"]:
        w("- none detected\n")
    for manifest, deps in a["declared_dependencies"].items():
        w(f"### `{manifest}`\n")
        for name, spec in sorted(deps.items()):
            w(f"- `{name}` — {spec}")
        w("")
    w("## Externally imported modules (by usage count)\n")
    for lang, deps in a["imported_external"].items():
        items = list(deps.items())[:top]
        w(f"- **{lang}**: " + ", ".join(f"`{k}` ({v})" for k, v in items))
    w("")
    w("## Risk markers (production code)\n")
    w("Each marker points to a section of `references/semantic-pitfalls.md` or a language guide.\n")
    for lang, risks in a["risk_totals"].items():
        if risks:
            w(f"- **{lang}**: " + ", ".join(f"{k} ×{v}" for k, v in risks.items()))
    w("")
    w("## Suggested porting order (leaves first)\n")
    w("Cycles must be ported together as one unit.\n")
    w("| # | Unit(s) | LOC | Risk markers | Fan-in | Depends on |")
    w("|---:|---|---:|---:|---:|---|")
    for i, step in enumerate(a["porting_order"], 1):
        units = "<br>".join(f"`{f}`" for f in step["files"])
        if step["cycle"]:
            units = "**cycle:** " + units
        deps = ", ".join(f"`{d}`" for d in step["depends_on"][:6]) + (" …" if len(step["depends_on"]) > 6 else "")
        w(f"| {i} | {units} | {step['loc']} | {step['risk_markers']} | {step['fan_in']} | {deps or '—'} |")
    w("")
    risky = sorted(
        ((rel, info) for rel, info in a["files"].items()
         if not info["test"] and not info["aux"] and info["risks"]),
        key=lambda kv: -sum(kv[1]["risks"].values()),
    )[:top]
    if risky:
        w(f"## Highest-risk files (top {top})\n")
        for rel, info in risky:
            w(f"- `{rel}` ({info['loc']} LOC): " + ", ".join(f"{k} ×{v}" for k, v in info["risks"].items()))
        w("")
    aux = sorted((rel, info["aux"]) for rel, info in a["files"].items() if info["aux"])
    if aux:
        w("## Non-production code (not in the porting order)\n")
        w("Config, examples, fuzzing drivers, benchmarks and docs. Port them only if the plan "
          "says so; fuzzing drivers and benchmarks are often reused as harnesses. "
          "Use `--include-aux` to treat them as production.\n")
        for rel, role in aux[: top * 2]:
            w(f"- `{rel}` ({role})")
        if len(aux) > top * 2:
            w(f"- … {len(aux) - top * 2} more")
        w("")
    tests = [rel for rel, info in a["files"].items() if info["test"]]
    w("## Existing tests\n")
    if tests:
        w(f"{len(tests)} test files detected. Run them on the original to form the Phase 1 baseline.\n")
    else:
        w("**No test files detected.** Phase 1 (characterization tests) is mandatory before porting.\n")
    w("## Next steps\n")
    w("1. Confirm the original builds and its tests pass (baseline).")
    w("2. Read the language guides and `semantic-pitfalls.md` for every risk marker above.")
    w("3. Write characterization/golden tests for the public surface.")
    w("4. Fill in `MIGRATION_PLAN.md` using the order above and get user approval.")
    return "\n".join(out) + "\n"


def main() -> int:
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("root", help="project root to analyze")
    p.add_argument("--out", help="write Markdown report to this file (default: stdout)")
    p.add_argument("--json", dest="json_out", help="also write machine-readable JSON here")
    p.add_argument("--exclude", nargs="*", default=[], help="extra directory names to skip")
    p.add_argument("--top", type=int, default=15, help="items to show in top-N lists")
    p.add_argument("--include-aux", action="store_true",
                   help="treat config, examples, fuzzing, benchmarks and docs as production code")
    args = p.parse_args()
    if not os.path.isdir(args.root):
        print(f"error: not a directory: {args.root}", file=sys.stderr)
        return 2
    analysis = analyze(args.root, args.exclude, args.include_aux)
    md = to_markdown(analysis, args.top)
    if args.out:
        with open(args.out, "w", encoding="utf-8") as fh:
            fh.write(md)
        print(f"wrote {args.out}", file=sys.stderr)
    else:
        sys.stdout.write(md)
    if args.json_out:
        with open(args.json_out, "w", encoding="utf-8") as fh:
            json.dump(analysis, fh, indent=2, sort_keys=True)
        print(f"wrote {args.json_out}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
