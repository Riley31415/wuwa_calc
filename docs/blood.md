# blood
`blood_engine/` tries out [Blood](https://blood-lang.org) (0.0.25, pre-alpha) on a slice of the engine: the damage math, ported
by hand, and timed against the same slice in Rust. nothing on the site uses it. measured on 2026-12-28.

# layout
in `blood_engine/`:

| path | what it holds |
| --- | --- |
| `src/` | the port, a `.blood` for each Rust file, its tests in `*_tests.blood`, and the benchmark (`bench.blood`, `main.blood`) |
| `web/` | the benchmark as wasm, a package of its own as its linker flag breaks a native build, and `run.mjs`, which runs either side's |
| `twin/` | the same slice in Rust, copied word for word, with the same tests: what Blood is timed against |
| `rust/` | the benchmark (`bench.rs`, the twin's too) on the real engine, and `cases.rs`, which prints the values the tests hold |
| `compare.py` | every setting and command: speed, code length, and the plan the stopwatch follows |
| `stopwatch.mjs` | times that plan's builds, checks and tests |

# what is ported
- `stats.rs`: `Stat`, `Tag`, `Row`, `Scaling`, `Factors`, `Dealt` and what they use. not the log, nor what a fight declares
- `gear.rs`: `Convert` without `when`, `each` and `by`
- `columns.rs`: `Added`, `Extra`, `each_bit`, `reaching`. not `Columns`
- `totals.rs`: all of it

names, order of operations and every constant are the engine's. the twin follows by copy: of its lines, only the imports
and two that built a `Row` with its log differ, which `diff engine/src/engine/<file> blood_engine/twin/src/engine/<file>` shows.
when the engine's slice changes, both are out of date, and nothing but the speed run (# results) says so.

# where the port is not one to one
| Rust | Blood | why |
| --- | --- | --- |
| `type Adds`, `Converts`, `StatLine`, `Light` | written out each time | no type aliases |
| `&'static Convert`, told apart by address | by value, told apart by an `id` | no address of a value; a struct that keeps views is refused where another of its fields is written |
| `impl Iterator` of `Extra`, of converts | a slice, a `Vec` | an iterator can't give out borrowed items |
| `on_stat::<const MV>` | a `bool`, `@inline(always)`, called with each literal | no const generics |
| `[f64; STATS]` | `[f64; 38]`, held to `STATS` by a test | an array's length is a literal |
| `macro_rules! tags` | a `const` each | no macros |
| the `own` closure of `Factors::new` | written out | a stored closure can't capture |
| `self` | a parameter named after its type | reserved word |
| `sum()` | a loop from `-0.0` | Rust's sum starts there, and it stays where nothing is added |

# tests
24 a side, with the same names: 19 fixed cases, their values from the real engine, and 5 properties with the same number of
trials. Blood's use its `verify` package, which shrinks a failure; the twin's are a seeded loop, which does not.
- `whole` is `floor` below 2^51; a tag laid over a word is on it; a row taken apart and put together is the same; converts
  left out change no hit, and those kept stay in order
- wherever hits stand (`Same`, `Each`, `On`), `Totals.add` comes to what each main stat does by itself

the last can't be exact: `on_stat` multiplies in another order. its bound is `ROUNDINGS`, 97, times half an epsilon times what
the hits deal before their half point. 97 is counted: at most 24 roundings in `Factors.total` and 28 in `on_stat`, 3 for the
Crit Rate being in both terms of a Crit, and 42 for up to 3 converts added into 6 sums on both sides. that holds
as every drawn value is 0 or more and Crit DMG at least 150%, so no term cancels another, and every drawn stat is a multiple
of 1/8, so no floor falls between the two. in 100000 trials the furthest apart was between 7 and 9.

# setting it up
Windows support is experimental. it needs `blood` and an LLVM of 16 or newer with `clang`, `lld-link`, `wasm-ld`,
`llvm-profdata` and `LLVM-C.dll`, here 22.1.8, in `%LOCALAPPDATA%\Programs\Blood` and `%LOCALAPPDATA%\Programs\LLVM-22.1.8`:
`compare.py` looks there and sets the rest for itself. for a `blood` by hand, in PowerShell:
```
$llvm = "$env:LOCALAPPDATA\Programs\LLVM-22.1.8\bin"
$env:BLOOD_CC = "$llvm\clang.exe"; $env:BLOOD_LLVM_DLL = "$llvm\LLVM-C.dll"
$env:Path = "$env:LOCALAPPDATA\Programs\Blood\bin;$llvm;$env:Path"
```
then in `blood_engine/`: `blood check`, `blood lint`, `blood test`, `blood build blood_engine.main -o build/bench.exe`.

# running it
```
python blood_engine/compare.py --node <node>        # all parts: speed, length, plan
python blood_engine/compare.py speed --targets native --settings default max --runs 3
<node> blood_engine/stopwatch.mjs 5                 # from a shell, after `plan`: each build and test 5 times
```
- `<node>` is Node 26 or newer, `node` on the PATH where none is given. older ones are refused for the wasm rows
- the speed run stops at the first checksum, digest or count that is not the real engine's, and at a CPU or feature
  set that is not the same on both sides
- the stopwatch works on a copy in the temp folder: the change it makes never touches the repo
- it is not in Python because on this machine every program started under `python.exe` takes 0.23 to 0.31 s longer, one after
  the other. why is not known: it is so for any program, every time, also through `py`. a clean build, s, by what started it:

| from | Blood | the twin |
| --- | --- | --- |
| Git Bash | 3.39, 3.32, 3.41 | 1.07, 1.17, 1.09 |
| Node | 3.34, 3.46, 3.36 | 1.05, 1.10, 1.06 |
| Python 3.14.0 | 32.56, 32.59, 31.11 | 5.22, 3.44, 3.39 |

# results
Ryzen 7 5800X3D, Windows 11, blood 0.0.25, rustc 1.98.1 (LLVM 22.1.8), clang 22.1.8.

`dealt` pays a row and works out one hit, 8192 hits 60 times over. `totals` stands and adds 512 blows, 4 ways each, on 12 to
240 main stats, 40 times over. the settings:

| setting | CPU | Rust | Blood |
| --- | --- | --- | --- |
| dev | x86-64-v3 | `cargo build` | `--dev` |
| default | x86-64-v3 | `cargo build --release` | none |
| engine | x86-64-v3 | the engine's own: `lto = "off"`, 1 codegen unit, `panic = "abort"` | none |
| max | this one's | `opt-level = 3`, `lto = "fat"`, 1 codegen unit, `panic = "abort"` | `--opt 3 --lto full` |
| max+pgo | this one's | max, trained on this benchmark | the same |

- the CPU is set to the same on both sides (`-C target-cpu`, `BLOOD_CPU`). on wasm both have the features listed below the tables
- Blood checks for overflow in every build, Rust only in dev: "checked" is Rust with `overflow-checks` on. both check bounds
- not made equal: Rust's default unwinds on a panic, where Blood stops; without LTO, Rust compiles the crate in up to
  16 units and Blood this program in 42

every result of every row is the real engine's, bit for bit, native and wasm: `dealt` checksum `417dbddcc0000000`, digest
`b9c0a3801ac431bd`; `totals` `42025701e34cf878`, `5062de1ad228d2b2`; hits stood `Same` 676 times, `Each` 774, `On` 598.

## native speed
the best round of 5 runs of 7. "this one's" CPU is `znver3` to both compilers.

| workload | setting | Rust, ms | Rust checked, ms | Blood, ms | Blood / Rust | Blood / checked | Rust KiB | Blood KiB |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| dealt | dev | 315.2 | 315.2 | 526.0 | 1.67 | 1.67 | 402 | 688 |
| dealt | default | 52.4 | 50.9 | 53.0 | 1.01 | 1.04 | 210 | 196 |
| dealt | engine | 49.1 | 52.9 | 53.0 | 1.08 | 1.00 | 196 | 196 |
| dealt | max | 46.9 | 46.8 | 52.0 | 1.11 | 1.11 | 192 | 222 |
| dealt | max+pgo | 44.5 | 47.3 | 50.4 | 1.13 | 1.07 | 198 | 195 |
| totals | dev | 1828.0 | 1828.0 | 2410.8 | 1.32 | 1.32 | 402 | 688 |
| totals | default | 141.1 | 141.0 | 146.5 | 1.04 | 1.04 | 210 | 196 |
| totals | engine | 136.0 | 140.3 | 146.4 | 1.08 | 1.04 | 196 | 196 |
| totals | max | 135.0 | 137.5 | 145.7 | 1.08 | 1.06 | 192 | 222 |
| totals | max+pgo | 125.9 | 128.3 | 132.3 | 1.05 | 1.03 | 198 | 195 |

- the real engine takes 84.9 ms for `dealt` and 141.3 for `totals`, in its own profile. `dealt` is slower than the twin's as
  its rows have a log, and as nothing is inlined from one crate into another without LTO
- dev: time goes to many small functions on both sides, none of them most of it
- PGO is trained on what it is then timed on: the most it could give, not what a page would see

## wasm speed
Node 26.15.1, V8 14.6.202.34. warm is the best round after the whole benchmark has run once. V8 compiles a function at its
first call, so the first round is given too, the best of 5 loads. features, both sides: bulk-memory, mutable-globals,
nontrapping-fptoint, sign-ext, simd128.

| workload | setting | Rust, ms | Rust checked, ms | Blood, ms | Blood / Rust | Blood / checked | Rust KiB | Blood KiB |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| dealt | dev | 366.5 | 366.5 | 526.4 | 1.44 | 1.44 | 3825 | 453 |
| dealt | default | 70.7 | 70.3 | 74.8 | 1.06 | 1.06 | 87 | 86 |
| dealt | engine | 70.6 | 69.7 | 75.0 | 1.06 | 1.08 | 87 | 86 |
| dealt | max | 71.1 | 70.7 | 74.0 | 1.04 | 1.05 | 85 | 93 |
| totals | dev | 2507.3 | 2507.3 | 2066.2 | 0.82 | 0.82 | 3825 | 453 |
| totals | default | 195.0 | 199.8 | 288.1 | 1.48 | 1.44 | 87 | 86 |
| totals | engine | 189.5 | 194.0 | 288.5 | 1.52 | 1.49 | 87 | 86 |
| totals | max | 188.9 | 194.1 | 208.7 | 1.10 | 1.08 | 85 | 93 |

the first round:

| workload | setting | Rust, ms | Rust checked, ms | Blood, ms | Blood / Rust | Blood / checked |
| --- | --- | --- | --- | --- | --- | --- |
| dealt | dev | 374.9 | 374.9 | 545.6 | 1.46 | 1.46 |
| dealt | default | 97.2 | 97.4 | 102.8 | 1.06 | 1.06 |
| dealt | engine | 97.2 | 96.4 | 102.8 | 1.06 | 1.07 |
| dealt | max | 96.8 | 97.8 | 104.6 | 1.08 | 1.07 |
| totals | dev | 2568.9 | 2568.9 | 2086.2 | 0.81 | 0.81 |
| totals | default | 207.3 | 210.7 | 289.4 | 1.40 | 1.37 |
| totals | engine | 205.0 | 208.4 | 289.6 | 1.41 | 1.39 |
| totals | max | 203.5 | 208.0 | 214.9 | 1.06 | 1.03 |

- Blood's default is slow on `totals` for `one_by_one`, which it leaves a function of its own. `--lto full` inlines it. forced
  inline in a copy, without LTO, `totals` takes 233 ms. why it is slower by itself is not known

## compiling
seconds, least / median of 5.

| what | setting | Rust clean | Blood clean | Rust after one line | Blood after one line |
| --- | --- | --- | --- | --- | --- |
| build, native | dev | 0.75 / 0.76 | 2.89 / 3.07 | 0.47 / 0.50 | 0.48 / 0.48 |
| build, native | default | 1.00 / 1.01 | 3.34 / 4.10 | 0.96 / 0.99 | 1.15 / 1.16 |
| build, native | engine | 2.32 / 2.34 | 3.18 / 3.37 | 2.26 / 2.27 | 1.15 / 1.16 |
| build, native | max | 3.66 / 3.68 | 4.48 / 4.64 | 3.59 / 3.63 | 2.40 / 2.42 |
| build, wasm | dev | 0.98 / 1.01 | 9.65 / 9.86 | 0.48 / 0.54 | 0.45 / 0.45 |
| build, wasm | default | 1.02 / 1.04 | 10.14 / 10.32 | 0.92 / 0.94 | 0.80 / 0.81 |
| build, wasm | engine | 2.05 / 2.07 | 9.82 / 9.90 | 1.96 / 1.98 | 0.78 / 0.80 |
| build, wasm | max | 2.42 / 2.43 | 10.53 / 10.88 | 2.33 / 2.34 | 1.64 / 1.65 |
| check |  | 0.30 / 0.31 | 1.64 / 1.67 | 0.15 / 0.15 | 0.16 / 0.17 |

- clean: Rust with a new `--target-dir`, Blood with a new cache root (its store, objects and verdicts). kept on both sides:
  the standard library as shipped and downloaded packages, and what Windows has of any file in memory
- one line: the `1e-7` of `floored`, to another number each time, in the cache of the last clean build
- a clean build for any other system than this one spends 7 s in Blood's `select` stage, against 0.04 s: seen for wasm and
  for Linux. likely the library it ships ready-made is for the one it runs on

## testing
seconds, least / median of 5.

| what | tests | clean | after one line | again | again, verdicts kept |
| --- | --- | --- | --- | --- | --- |
| cargo test | 24 | 1.04 / 1.16 | 0.65 / 0.68 | 0.12 / 0.12 | 0.12 / 0.12 |
| cargo test --release | 24 | 1.15 / 1.21 | 1.05 / 1.18 | 0.07 / 0.07 | 0.07 / 0.07 |
| blood test | 24 | 3.38 / 4.29 | 1.13 / 1.15 | 0.88 / 0.90 | 0.93 / 0.93 |
| blood test --release | 24 | 3.19 / 3.26 | 1.36 / 1.44 | 0.73 / 0.76 | 0.74 / 0.74 |
| blood test --engine vm | 24 | 15.22 / 15.51 | 14.26 / 14.28 | 14.21 / 14.22 | 14.21 / 14.26 |

"again" runs every test with nothing changed. with its verdicts kept, Blood skips 15 of the 24, and takes as long.

## code length
lines but blanks and comments, and their characters but spaces. `cases.rs`, `main` and `web/` are left out.

| file | Rust lines | Blood lines | Rust characters | Blood characters |
| --- | --- | --- | --- | --- |
| stats | 388 | 392 | 8916 | 8717 |
| gear | 36 | 37 | 635 | 734 |
| columns | 53 | 52 | 1273 | 1181 |
| totals | 189 | 260 | 6351 | 6129 |
| the port | 666 | 741 | 17175 | 16761 |
| stats_tests | 146 | 134 | 4149 | 3635 |
| gear_tests | 19 | 17 | 661 | 541 |
| columns_tests | 74 | 67 | 2899 | 2513 |
| totals_tests | 206 | 180 | 6422 | 5768 |
| its tests | 445 | 398 | 14131 | 12457 |
| bench | 378 | 362 | 9773 | 9517 |

`totals` is longer in Blood for loops where Rust chains iterators, and for one field, argument or variable a line.

# what it was like
- `blood check` can pass what `blood test` refuses: ownership is only checked when code is made. it refused
  `[layer.extra() for layer in layers if ..]` in a test and took the same by index
- `blood profile` on Windows neither samples nor shows assembly. a wasm build run with Node's `--cpu-prof` does the first
- `--lto thin` does nothing on wasm: the file is the same
- a property that fails on many draws shrinks poorly within the default 256 replays: one of 112 draws took 1208 to get to
  97, most of them 0. its `replay:` token played the failure back
