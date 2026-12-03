# Benchmark

Two tiers measure the skill on public code it has never seen.

| Tier | What | Scale | Runs project code? |
|------|------|-------|--------------------|
| **A** | `analyze_project.py` on popular repositories, picked mechanically | 140 repos, 7 languages, 3.2M LOC | no (read-only) |
| **B** | Full ports with the skill: original tests against Rust, differential testing, mutation check, benchmarks | 2 projects per language | yes |

## Tier A: analyzer on 140 repositories

**Selection** ([`build_corpus.py`](build_corpus.py)): GitHub search per language, sorted by stars,
size under 20 MB, not archived, not a fork; a keyword blocklist drops lists, tutorials and
books, and 15 more are excluded by hand with a stated reason (in `corpus.json`). The first 20
per language are kept, each pinned to a commit. The sample is "what people actually star",
not hand-picked easy cases: apps, CLIs, drivers, game engines and libraries.

**Run** ([`run_tier_a.py`](run_tier_a.py)): fetch each repo at its pinned commit and run the
analyzer. Results: [`results/tier-a.json`](results/tier-a.json).

```bash
python3 benchmark/run_tier_a.py /tmp/corpus --jobs 8
```

### Results (v1.3.0 analyzer)

| | C | C++ | Python | TS/JS | React Native | Go | Java | **All** |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Repos | 20 | 20 | 20 | 20 | 20 | 20 | 20 | **140** |
| Analyzed without error | 20 | 20 | 20 | 20 | 20 | 20 | 20 | **140** |
| Main language agrees with GitHub | 20 | 18 | 19 | 20 | 19 | 20 | 20 | **136** |
| Build system found | 20 | 20 | 19 | 20 | 20 | 20 | 20 | **139** |
| Median time (s) | 0.50 | 0.49 | 0.43 | 0.43 | 0.17 | 0.34 | 0.67 | |

Every disagreement was checked by hand:

- **Language, 4 cases.** None is an analyzer error.
  - `id-Software/DOOM` is C code; GitHub labels it C++.
  - `microsoft/BitNet` has more Python than C++ lines.
  - `abi/screenshot-to-code` has a larger TypeScript frontend than Python backend.
  - `react-native-maps` is mostly native iOS/Android code. The analyzer now reports its
    Objective-C, Swift and Kotlin files separately.
- **Build system, 1 case.** `karpathy/nanoGPT` has no build files.
- **Tests.** The 26 repos where no source-language tests were found were audited:
  - 21 have no tests.
  - 5 have tests in other forms. pgvector has SQL regression and Perl TAP tests;
    trojan, gpu-unlock and smartknob have shell tests; BackgroundMusic has
    Objective-C++ tests. The analyzer now lists these as "non-source test files" so
    Phase 1 uses them.
- **React Native.** The topic search also returned 3 tools that are not RN apps:
  create-react-native-app, svgr and transform. The analyzer correctly does not flag them
  as React Native. It flags all 17 real RN projects.

### Analyzer bugs found by Tier A, fixed in v1.3.0

| Bug | Seen in | Fix |
|-----|---------|-----|
| `.h` headers counted as C in C++ projects that contain any `.c` file | fmtlib/fmt, uWebSockets | per-header C++ detection in mixed projects |
| Visual Studio solutions not recognized as a build system | ExplorerPatcher, TrafficMonitor, TranslucentTB | `.sln`/`.vcxproj` → msbuild |
| Xcode projects not recognized | BlackHole, BackgroundMusic, RN apps | `.xcodeproj`/`.xcworkspace` → xcode |
| Xcode/.NET test targets (`FooTests/`) missed | BlackHole | CamelCase `*Tests/` directories are tests |
| `proto-ssl-test.c`-style test files missed | masscan | `-test`/`test-` C/C++ names |
| SQL / TAP / shell tests invisible | pgvector, trojan | reported as non-source test files |
| Objective-C, Swift, Kotlin silently ignored | react-native-maps, yabai | counted and reported as "not parsed" |
| Plain `test.js` / `tests.py` files not counted as tests (found during Tier B) | microsoft/BitNet, vadimdemedes/ink | `^tests?\.(py\|js\|ts…)$` is a test file |
| (regression caught during the fix) ProGuard `.pro` files taken for qmake | 13 Android repos | `.pro` counts only with `SOURCES`/`TEMPLATE`/`QT` |

## Tier B: full ports

14 real libraries, 2 per language, ported end to end and checked against their originals.
Details per project: [`tier-b/`](tier-b/).

| | |
|---|---|
| Original test suites against Rust | **4,446 / 4,446** pass |
| Differential testing | **31M inputs, 0 diffs** |
| Injected porting bugs caught by the original suites | **18 / 56** (32%) |
| Injected porting bugs caught by differential testing | **56 / 56** |
| Speed vs the original | 0.4–57×; 3 of 14 are better left in the host language |

