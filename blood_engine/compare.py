import argparse
import itertools
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from dataclasses import dataclass, field
from pathlib import Path

HERE = Path(__file__).resolve().parent
BUILD = HERE / "build"
LOCAL = Path(os.environ["LOCALAPPDATA"])
LLVM = LOCAL / "Programs" / "LLVM-22.1.8" / "bin"
BLOOD = LOCAL / "Programs" / "Blood" / "bin" / "blood.exe"
OWN_ENV = {
    "BLOOD_CC": str(LLVM / "clang.exe"),
    "BLOOD_LLVM_DLL": str(LLVM / "LLVM-C.dll"),
    "BLOOD_PKG_CACHE": str(LOCAL / "blood" / "cache" / "v1" / "pkgs"),
    "PATH": os.pathsep.join([str(LLVM), os.environ["PATH"]]),
}
ENV = {**os.environ, **OWN_ENV}
CACHE = "{cache}"
WASM = "wasm32-unknown-unknown"
WASM_RUST = "-C target-feature=+simd128,-multivalue,-reference-types"
OLDEST_NODE = 26
FILES = ["stats", "gear", "columns", "totals"]
CHANGED = "whole(value + 1e-7)"
CHECKED = {"CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS": "true"}


@dataclass(frozen=True)
class Setting:
    cpu: str
    blood: list[str]
    profile: str = "release"
    rust: dict[str, str] = field(default_factory=dict)
    is_trained: bool = False

    def cargo_env(self) -> dict[str, str]:
        return {f"CARGO_PROFILE_RELEASE_{key}": value for key, value in self.rust.items()}


MAX = {"OPT_LEVEL": "3", "LTO": "fat", "CODEGEN_UNITS": "1", "PANIC": "abort"}
MAX_BLOOD = ["--opt", "3", "--lto", "full"]
SETTINGS = {
    "dev": Setting("x86-64-v3", ["--dev"], profile="dev"),
    "default": Setting("x86-64-v3", []),
    "engine": Setting("x86-64-v3", [], rust={"LTO": "off", "CODEGEN_UNITS": "1", "PANIC": "abort"}),
    "max": Setting("native", MAX_BLOOD, rust=MAX),
    "max+pgo": Setting("native", MAX_BLOOD, rust=MAX, is_trained=True),
}
TARGETS = ["native", "wasm"]


def call(command: list, env: dict | None = None, cwd: Path = HERE) -> str:
    done = subprocess.run([str(part) for part in command], cwd=cwd, env={**ENV, **(env or {})}, capture_output=True,
                          text=True, encoding="utf-8")
    if done.returncode:
        sys.exit(f"{' '.join(map(str, command))}\n{done.stdout}{done.stderr}")
    return done.stdout + done.stderr


def table(title: str, head: list[str], rows: list[list]) -> None:
    print(f"\n{title}\n")
    for row in [head, ["---"] * len(head), *rows]:
        print(f"| {' | '.join(str(cell) for cell in row)} |")
    sys.stdout.flush()


def cargo(verb: str, setting: Setting, target: str, folder: Path, flags: str = "") -> tuple[list, dict]:
    command = ["cargo", verb, "--profile", setting.profile, "--target-dir", folder]
    if target == "wasm":
        return [*command, "--target", WASM], {**setting.cargo_env(), "RUSTFLAGS": WASM_RUST}
    return command, {**setting.cargo_env(), "RUSTFLAGS": f"-C target-cpu={setting.cpu} {flags}".strip()}


def cargo_output(setting: Setting, target: str, folder: Path) -> Path:
    built = "debug" if setting.profile == "dev" else setting.profile
    return folder / WASM / built / "twin.wasm" if target == "wasm" else folder / built / "twin.exe"


def blood(setting: Setting, target: str, output: Path, flags: list | None = None) -> tuple[list, dict]:
    kind = [*setting.blood, *(flags or []), "-o", output]
    if target == "wasm":
        return [BLOOD, "build", "web.bench", "--target", WASM, "--emit", "cdylib", *kind], {}
    return [BLOOD, "build", "blood_engine.main", *kind], {"BLOOD_CPU": setting.cpu}


def trained(name: str, program: Path) -> Path:
    raw, merged = BUILD / "pgo" / name, BUILD / "pgo" / f"{name}.profdata"
    shutil.rmtree(raw, ignore_errors=True)
    raw.mkdir(parents=True)
    call([program], {"LLVM_PROFILE_FILE": str(raw / "%p.profraw")})
    call([LLVM / "llvm-profdata.exe", "merge", "-o", merged, *raw.iterdir()])
    return merged


def built_twin(name: str, target: str, is_checked: bool) -> Path:
    setting = SETTINGS[name]
    label = f"twin-{name}{'-checked' if is_checked else ''}"
    more = CHECKED if is_checked else {}

    def build(folder: Path, flags: str = "") -> Path:
        command, env = cargo("build", setting, target, folder, flags)
        call(command, {**env, **more}, HERE / "twin")
        return cargo_output(setting, target, folder)

    if not setting.is_trained:
        return build(BUILD / label)
    profile = trained(label, build(BUILD / f"{label}-training", f"-C profile-generate={BUILD / 'pgo'}"))
    return build(BUILD / label, f"-C profile-use={profile}")


def built_blood(name: str, target: str) -> Path:
    setting = SETTINGS[name]
    end = ".wasm" if target == "wasm" else ".exe"

    def build(label: str, flags: list) -> Path:
        output = BUILD / f"{label}{end}"
        command, env = blood(setting, target, output, flags)
        call(command, env)
        return output

    if not setting.is_trained:
        return build(f"blood-{name}", [])
    profile = trained(f"blood-{name}", build(f"blood-{name}-training", ["--pgo", "generate"]))
    return build(f"blood-{name}", ["--pgo", f"use={profile}"])


def built_engine() -> Path:
    folder = BUILD / "real-engine"
    call(["cargo", "build", "--release", "--target-dir", folder], {"RUSTFLAGS": "-C target-cpu=x86-64-v3"},
         HERE / "rust")
    return folder / "release" / "bench.exe"


def reports(text: str) -> list[tuple[dict, dict]]:
    found = []
    for line in text.splitlines():
        name, *fields = line.split()
        if name == "dealt":
            found.append(({}, {}))
        results, times = found[-1]
        values = dict(part.split("=") for part in fields)
        if "ns" in values:
            times[name] = [int(ns) / 1e6 for ns in values.pop("ns").split(",")]
        results[name] = values
    return found


class Runs:
    def __init__(self, node: str):
        self.node = node
        self.expected = None

    def run(self, program: Path) -> list[dict]:
        turns = 2
        is_wasm = program.suffix == ".wasm"
        text = call([self.node, HERE / "web" / "run.mjs", program, turns] if is_wasm else [program])
        found = reports(text)
        for results, _ in found:
            self.expected = self.expected or results
            if results != self.expected:
                sys.exit(f"RESULTS DIFFER\nexpected {self.expected}\n{program} {results}")
        return [times for _, times in found]


def rust_target(target: str, cpu: str) -> tuple[str, set[str]]:
    flags = [*WASM_RUST.split(), "--target", WASM] if target == "wasm" else ["-C", f"target-cpu={cpu}"]
    features = set(re.findall(r'target_feature="([^"]+)"', call(["rustc", "--print", "cfg", *flags])))
    with tempfile.TemporaryDirectory() as folder:
        source = Path(folder) / "one.rs"
        source.write_text("#[unsafe(no_mangle)]\npub fn one(x: f64) -> f64 { x + 1.0 }\n", encoding="utf-8")
        call(["rustc", "--crate-type", "lib", "--emit", "llvm-ir", "-O", *flags, "--out-dir", folder, source])
        return re.search(r'"target-cpu"="([^"]+)"', source.with_suffix(".ll").read_text(encoding="utf-8"))[1], features


def blood_target(target: str, cpu: str) -> tuple[str, set[str]]:
    with tempfile.TemporaryDirectory() as folder:
        command, env = blood(Setting(cpu, []), target, Path(folder) / "ir")
        command = [part for part in command if part not in ("--emit", "cdylib")]
        call([*command, "--emit", "ir"], env)
        files = [path for path in Path(folder).rglob("*") if path.is_file()]
        ir = "\n".join(path.read_text(encoding="utf-8", errors="replace") for path in files)
    cpus = set(re.findall(r'"target-cpu"="([^"]+)"', ir))
    assert len(cpus) == 1, f"Blood builds {target} for {cpus}"
    listed = re.search(r'"target-features"="([^"]+)"', ir)
    return cpus.pop(), set(re.findall(r"\+([\w.-]+)", listed[1])) if listed else set()


def same_target(name: str, target: str) -> tuple[str, set[str]]:
    cpu = SETTINGS[name].cpu
    (rust, features), (own, listed) = rust_target(target, cpu), blood_target(target, cpu)
    if rust != own or (target == "wasm" and features != listed):
        sys.exit(f"{name} on {target} is not built alike: Rust {rust} {features}, Blood {own} {listed}")
    return own, features


def best(turns: list[dict], workload: str) -> float:
    return min(itertools.chain.from_iterable(turn[workload] for turn in turns))


def speed(options: argparse.Namespace) -> None:
    runs = Runs(options.node)
    engine = built_engine()
    text = call([engine])
    [(runs.expected, _)] = reports(text)
    print(f"\nthe real engine, which every other result has to equal:\n\n```\n{text}```")
    for target in options.targets:
        if target == "wasm":
            check_node(options.node)
        names = [name for name in options.settings if target == "native" or not SETTINGS[name].is_trained]
        rows, first, cpus = [], [], {}
        for name in names:
            cpu, features = same_target(name, target)
            cpus[cpu] = features
            is_checked = SETTINGS[name].profile == "release"
            programs = {"Rust": built_twin(name, target, False), "Blood": built_blood(name, target)}
            if is_checked:
                programs["checked"] = built_twin(name, target, True)
            turns = {side: [] for side in programs}
            cold = {side: [] for side in programs}
            for _ in range(options.runs):
                for side, program in programs.items():
                    ran = runs.run(program)
                    cold[side].append({workload: times[:1] for workload, times in ran[0].items()})
                    turns[side].extend(ran[1:] or ran)
            sizes = [f"{programs[side].stat().st_size / 1024:.0f}" if side in programs else ""
                     for side in ("Rust", "checked", "Blood")]
            for workload in ("dealt", "totals"):
                for found, into in ((turns, rows), (cold, first)):
                    ms = {side: best(found[side], workload) for side in programs}
                    checked = ms.get("checked", ms["Rust"])
                    into.append([workload, name, cpu, f"{ms['Rust']:.1f}", f"{checked:.1f}", f"{ms['Blood']:.1f}",
                                 f"{ms['Blood'] / ms['Rust']:.2f}", f"{ms['Blood'] / checked:.2f}", *sizes])
        head = ["workload", "setting", "target-cpu", "Rust, ms", "Rust checked, ms", "Blood, ms", "Blood / Rust",
                "Blood / checked", "Rust KiB", "checked KiB", "Blood KiB"]
        order = {"dealt": 0, "totals": 1}
        table(f"{target}: best round of {options.runs} runs, warm", head, sorted(rows, key=lambda row: order[row[0]]))
        if target == "wasm":
            table("wasm: the first round after loading", head[:8],
                  [row[:8] for row in sorted(first, key=lambda row: order[row[0]])])
        for cpu, features in cpus.items():
            print(f"\n{target} {cpu}: {' '.join(sorted(features))}")
    print("\nevery checksum, digest and count equals the real engine's, in every run of every row")


def check_node(node: str) -> None:
    version, v8 = call([node, "-p", "process.versions.node + ' ' + process.versions.v8"]).split()
    if int(version.split(".")[0]) < OLDEST_NODE:
        sys.exit(f"{node} is Node {version}: the wasm rows need {OLDEST_NODE} or newer, as V8 is what runs them and an "
                 "older one says little of today's browsers. give another with --node")
    print(f"\nwasm runs in Node {version}, V8 {v8}")


def side(command: list, env: dict, steps: list[dict], folder: str) -> dict:
    return {"command": [str(part) for part in command], "env": {**OWN_ENV, **env}, "steps": steps, "folder": folder}


def rust_side(command: list, env: dict, steps: list[dict]) -> dict:
    return side(command, env, steps, "twin")


def blood_side(command: list, env: dict, steps: list[dict]) -> dict:
    return side(command, {**env, "LOCALAPPDATA": CACHE}, steps, ".")


CLEAN = {"is_clean": True}
ONE_LINE = {"is_changed": True}
AGAIN = {"env": {"BLOOD_NO_VERDICT_CACHE": "1"}}
VERDICTS_KEPT = {}


def compiling(options: argparse.Namespace) -> dict:
    steps = [CLEAN, ONE_LINE]
    rows = []
    for target in options.targets:
        for name in options.settings:
            setting = SETTINGS[name]
            if not setting.is_trained:
                output = Path(CACHE) / ("bench.wasm" if target == "wasm" else "bench.exe")
                sides = [rust_side(*cargo("build", setting, target, CACHE), steps),
                         blood_side(*blood(setting, target, output), steps)]
                rows.append({"cells": [f"build, {target}", name], "sides": sides})
    rows.append({"cells": ["check", ""], "sides": [rust_side(["cargo", "check", "--target-dir", CACHE], {}, steps),
                                                   blood_side([BLOOD, "check"], {}, steps)]})
    return {"title": "compiling", "rows": rows, "head": [
        "what", "setting", "Rust clean", "Blood clean", "Rust after one line", "Blood after one line"]}


def testing(_: argparse.Namespace) -> dict:
    kinds = [["cargo", "test"], ["cargo", "test", "--release"], [BLOOD, "test"], [BLOOD, "test", "--release"],
             [BLOOD, "test", "--engine", "vm"]]
    steps = [CLEAN, ONE_LINE, AGAIN, VERDICTS_KEPT]
    rows = []
    for command in kinds:
        of = blood_side(command, {}, steps) if command[0] == BLOOD else \
            rust_side([*command, "--target-dir", CACHE], {}, steps)
        rows.append({"cells": [" ".join([Path(command[0]).stem, *command[1:]])], "sides": [of]})
    return {"title": "testing", "rows": rows, "counted": r"(\d+) passed;|passed=(\d+)", "head": [
        "what", "tests", "clean", "after one line", "again", "again, verdicts kept"]}


def plan(options: argparse.Namespace) -> None:
    written = {
        "from": str(HERE), "left_out": ["build", "target", ".blood", "__pycache__"], "cache": CACHE,
        "changed": {"files": ["src/stats.blood", "twin/src/engine/stats.rs"], "line": CHANGED},
        "tables": [compiling(options), testing(options)],
    }
    (BUILD / "plan.json").write_text(json.dumps(written, indent=1), encoding="utf-8", newline="\n")
    print(f'\nfor the compile and test times, from a shell: "{options.node}" "{HERE / "stopwatch.mjs"}" [repetitions]')


def code(path: Path) -> list[str]:
    lines = path.read_text(encoding="utf-8").splitlines()
    return [line for line in lines if line.strip() and not line.lstrip().startswith("//")]


def length(_: argparse.Namespace) -> None:
    rust, own = HERE / "twin" / "src" / "engine", HERE / "src"
    pairs = [(name, rust / f"{name}.rs", own / f"{name}.blood") for name in FILES]
    tests = [(f"{name}_tests", rust / f"{name}_tests.rs", own / f"{name}_tests.blood") for name in FILES]
    benchmark = [("bench", HERE / "rust" / "src" / "bench.rs", own / "bench.blood")]

    def rows(files: list[tuple], total: str) -> list[list]:
        sized = [[name, *(size for path in paths for size in (len(code(path)), sum(
            len("".join(line.split())) for line in code(path))))] for name, *paths in files]
        return [*sized, [total, *(sum(column) for column in list(zip(*sized))[1:])]]

    table("code length: lines but blanks and comments, and their characters but spaces",
          ["file", "Rust lines", "Blood lines", "Rust characters", "Blood characters"],
          [[row[0], row[1], row[3], row[2], row[4]]
           for row in [*rows(pairs, "the port"), *rows(tests, "its tests"), *rows(benchmark, "the benchmark")[:1]]])


PARTS = {"speed": speed, "length": length, "plan": plan}


def main() -> None:
    args = argparse.ArgumentParser()
    args.add_argument("parts", nargs="*", metavar="part", help=f"of {', '.join(PARTS)}: all where none is named")
    args.add_argument("--targets", nargs="+", choices=TARGETS, default=TARGETS)
    args.add_argument("--settings", nargs="+", choices=SETTINGS, default=list(SETTINGS))
    args.add_argument("--runs", type=int, default=5, help="of each program, for its speed")
    args.add_argument("--node", default="node", help="the Node that runs the wasm")
    options = args.parse_args()
    if unknown := set(options.parts) - set(PARTS):
        args.error(f"no such part: {', '.join(unknown)}")
    BUILD.mkdir(exist_ok=True)
    for part in options.parts or PARTS:
        PARTS[part](options)


if __name__ == "__main__":
    main()
