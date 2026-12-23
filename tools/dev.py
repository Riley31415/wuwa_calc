import ctypes
import hashlib
import json
import os
import re
import shutil
import socket
import subprocess
import sys
import threading
import time
import zlib
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SITE = ROOT / "dist" / "site"
SHIPPED = ROOT / "shipped"
BUNDLE = SITE / "bundle"
LOGS = ROOT / "dist"
WASM = SITE / "wasm" / "phrololab.wasm"
TSC = ROOT / "node_modules" / "typescript" / "bin" / "tsc"
ESBUILD = ROOT / "node_modules" / "esbuild" / "bin" / "esbuild"
DEFAULT_PORT = 8731

CARGO_ARGS = [
    "rustc", "--manifest-path", "src_rust/Cargo.toml", "--profile", "quick", "--target", "wasm32-unknown-unknown",
    "--lib", "--crate-type", "cdylib", "--", "-Zthreads=8", "-Cstrip=symbols",
]
# lets the stable compiler take -Zthreads, which reads the crate on several cores
CARGO_ENV = {**os.environ, "RUSTC_BOOTSTRAP": "1"}
CARGO_WASM = ROOT / "src_rust" / "target" / "wasm32-unknown-unknown" / "quick" / WASM.name
CARGO_LOG = ROOT / "src_rust" / "target" / "cargo.log"
ESBUILD_ARGS = [
    "src/page/index.ts", "src/page/team.ts", "src/page/tierlist.ts", "src/page/resonators.ts", "src/page/account.ts",
    "src/page/insights.ts", "src/page/state/rustworker.ts", "src/solve/solver.ts", "--bundle", "--splitting", "--format=esm",
    "--outdir=dist/site/bundle", "--entry-names=[name]", "--log-level=warning",
    "--minify", "--sourcemap",
]
# the modules the pages under tools/ load
TOOLS_ARGS = [
    "src/page/detail/backdropanim.ts", "src/page/model.ts", "src/page/ui/banners.ts", "src/page/ui/theme.ts", "src/resonators/teams.ts",
    "--bundle", "--splitting", "--format=esm", "--outbase=src", "--outdir=dist/tools", "--log-level=warning",
]

WATCH_EXTS = {".html", ".css", ".js", ".wasm"}
SKIP_DIRS = {"node_modules", ".git", "target", "__pycache__"}
BUILT = (("dist", "site", "bundle"), ("dist", "site", "wasm"))
POLL_SECONDS = 2.0
RUST_POLL_SECONDS = 0.5
SETTLE_SECONDS = 0.15
RESCAN_SECONDS = 30
FAILED_SECONDS = 3
_changed = threading.Event()

# a checksum, not a counter: pages key their solve cache on it, so it must survive a restart
_stamp = "0"
_lock = threading.Lock()

_solve_stamp = b'{"global":"0","kits":{}}'
SOLVER_ROOT = ROOT / "src" / "solve" / "solver.ts"
KITS_DIR = ROOT / "src" / "resonators"
_IMPORT = re.compile(r'(?:\bfrom\s*|\bimport\s*\(?\s*)"(\.{1,2}/[^"]+)"')
_KIT_NAME = re.compile(r'new Resonator\(\{.{0,400}?\bname:\s*"([^"]+)"', re.S)
_code_cache: dict[str, str] = {}


def _code_of(text: str) -> str:
    if (hit := _code_cache.get(text)) is not None:
        return hit
    out, i, n = [], 0, len(text)
    braces = []  # per open `${`: the brace depth its code started at
    depth, prev = 0, ""  # prev: the last code char, to tell a regex `/` from division

    def template_end(i: int) -> int:
        while i < n:
            if text[i] == "\\":
                i += 2
            elif text[i] == "`":
                return i + 1
            elif text.startswith("${", i):
                braces.append(depth)
                return i + 2
            else:
                i += 1
        return i

    while i < n:
        c = text[i]
        if text.startswith("//", i):
            j = text.find("\n", i)
            i = n if j < 0 else j
        elif text.startswith("/*", i):
            j = text.find("*/", i + 2)
            i = n if j < 0 else j + 2
        elif c.isspace():
            while i < n and text[i].isspace():
                i += 1
            out.append(" ")
        elif c in "'\"":
            j = i + 1
            while j < n and text[j] != c and text[j] != "\n":
                j += 2 if text[j] == "\\" else 1
            out.append(text[i:j + 1])
            i, prev = j + 1, c
        elif c == "`" or (c == "}" and braces and depth == braces[-1]):
            if c == "}":
                braces.pop()
            j = template_end(i + 1)
            out.append(text[i:j])
            i, prev = j, "`"
        elif c == "/" and (prev == "" or prev in "(,=:[!&|?{};+-*%<>~^"):
            j, klass = i + 1, False
            while j < n and text[j] != "\n" and (klass or text[j] != "/"):
                if text[j] == "\\":
                    j += 1
                elif text[j] == "[":
                    klass = True
                elif text[j] == "]":
                    klass = False
                j += 1
            out.append(text[i:j + 1])
            i, prev = j + 1, "/"
        else:
            depth += (c == "{") - (c == "}")
            out.append(c)
            i, prev = i + 1, c
    code = "".join(out)
    if len(_code_cache) > 4000:
        _code_cache.clear()
    _code_cache[text] = code
    return code


def _solve_stamps() -> bytes:
    texts, deps, todo = {}, {}, [SOLVER_ROOT]
    while todo:
        p = todo.pop()
        if p in texts:
            continue
        try:
            texts[p] = _code_of(p.read_text(encoding="utf-8"))
        except OSError:
            continue
        deps[p] = [(p.parent / re.sub(r"\.js$", ".ts", m)).resolve() for m in _IMPORT.findall(texts[p])]
        todo.extend(deps[p])
    kit_files = {p for p in texts if p.parent.parent == KITS_DIR}
    kits = {p: m.group(1) for p in kit_files if (m := _KIT_NAME.search(texts[p]))}
    importers = {}
    for p in kit_files:
        for d in deps.get(p, []):
            importers.setdefault(d, []).append(p)
    digest = lambda files: hashlib.sha1("".join(hashlib.sha1(texts[f].encode()).hexdigest() for f in sorted(files)).encode()).hexdigest()[:12]
    stamps = {}
    for p, name in kits.items():
        seen, todo = set(), [p]
        while todo:
            q = todo.pop()
            if q in seen or q not in kit_files:
                continue
            seen.add(q)
            todo.extend(deps.get(q, []))
            # the kit's own extra files import it, not the other way round
            todo.extend(f for f in importers.get(q, []) if f not in kits)
        stamps[name] = digest(seen)
    out = {"global": digest(f for f in texts if f not in kit_files), "kits": stamps}
    return json.dumps(out, sort_keys=True).encode()

def _wanted(rel: str) -> bool:
    # of dist/ only what a page loads
    parts = rel.replace("\\", "/").split("/")
    if Path(parts[-1]).suffix not in WATCH_EXTS or SKIP_DIRS.intersection(parts):
        return False
    return parts[0] != "dist" or tuple(parts[:3]) in BUILT


def _snapshot() -> dict:
    state = {}
    for folder, dirs, files in os.walk(ROOT):
        at = Path(folder).relative_to(ROOT).parts
        dirs[:] = [d for d in dirs if d not in SKIP_DIRS
                   and (at[:1] != ("dist",) or (*at, d)[:3] in BUILT or (*at, d) == BUILT[0][:2])]
        for f in files:
            p = os.path.join(folder, f)
            if _wanted(os.path.relpath(p, ROOT)):
                try:
                    state[p] = os.stat(p).st_mtime
                except OSError:
                    pass
    return state


def _watch_folder(folder: Path) -> bool:
    if os.name != "nt":
        return False
    k32 = ctypes.WinDLL("kernel32", use_last_error=True)
    k32.CreateFileW.restype = ctypes.c_void_p
    k32.CreateFileW.argtypes = [ctypes.c_wchar_p, ctypes.c_uint32, ctypes.c_uint32, ctypes.c_void_p,
                                ctypes.c_uint32, ctypes.c_uint32, ctypes.c_void_p]
    k32.ReadDirectoryChangesW.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_uint32, ctypes.c_int,
                                          ctypes.c_uint32, ctypes.POINTER(ctypes.c_uint32), ctypes.c_void_p,
                                          ctypes.c_void_p]
    # FILE_LIST_DIRECTORY, share all, OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS (needed to open a folder)
    handle = k32.CreateFileW(str(folder), 1, 7, None, 3, 0x02000000, None)
    if not handle or handle == ctypes.c_void_p(-1).value:
        return False
    notify = 0x1 | 0x2 | 0x8 | 0x10 | 0x100  # file name, dir name, size, last write, creation

    def run():
        buf = ctypes.create_string_buffer(256 * 1024)
        got = ctypes.c_uint32()
        while True:
            if not k32.ReadDirectoryChangesW(handle, buf, len(buf), True, notify, ctypes.byref(got), None, None):
                time.sleep(POLL_SECONDS)
                _changed.set()
                continue
            if got.value == 0:  # buffer overflow: something changed, no names
                _changed.set()
                continue
            off = 0
            while True:  # FILE_NOTIFY_INFORMATION: next offset, action, name bytes, name (UTF-16)
                nxt, _, size = ctypes.cast(ctypes.byref(buf, off), ctypes.POINTER(ctypes.c_uint32 * 3)).contents
                if _wanted(ctypes.wstring_at(ctypes.byref(buf, off + 12), size // 2)):
                    _changed.set()
                    break
                if not nxt:
                    break
                off += nxt

    threading.Thread(target=run, daemon=True).start()
    return True


def _sweep_chunks() -> None:
    # a chunk newer than the entries is an incoming one, written before the index.js that names it
    entries = [BUNDLE / f"{Path(a).stem}.js" for a in ESBUILD_ARGS if a.endswith(".ts")]
    try:
        named = "".join(e.read_text(encoding="utf-8") for e in entries)
        newest = max(e.stat().st_mtime for e in entries)
    except OSError:
        return
    for p in BUNDLE.glob("chunk-*.js"):
        try:
            if p.name not in named and p.stat().st_mtime <= newest:
                p.unlink()
                p.with_name(p.name + ".map").unlink(missing_ok=True)
        except OSError:
            pass


def _stamp_pages() -> None:
    try:
        subprocess.run(["node", str(ROOT / "tools" / "build" / "stamp.mjs")], cwd=ROOT, capture_output=True, timeout=30,
                       creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0))
    except (OSError, subprocess.SubprocessError):
        pass


def _watch_loop() -> None:
    global _stamp, _solve_stamp
    last = _snapshot()
    with _lock:
        _stamp = str(zlib.crc32(repr(sorted(last.items())).encode()))
        _solve_stamp = _solve_stamps()
    polling = not _watch_folder(ROOT)
    if polling:
        print(f"hot reload by scanning every {POLL_SECONDS:g} s (no change watcher)")
    while True:
        if polling:
            time.sleep(POLL_SECONDS)
        else:
            _changed.wait(RESCAN_SECONDS)
            time.sleep(SETTLE_SECONDS)
            _changed.clear()
        cur = _snapshot()
        if cur != last:
            # before the stamp, so the deletions are already in the snapshot the page reloads onto
            _sweep_chunks()
            _stamp_pages()
            cur = _snapshot()
            solve = _solve_stamps()
            with _lock:
                _stamp = str(zlib.crc32(repr(sorted(cur.items())).encode()))
                _solve_stamp = solve
            last = cur


class NoCacheHandler(SimpleHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    # what isn't in the built site is served from what is shipped, then off the repo: assets, vendor, tools
    def translate_path(self, path):
        built = super().translate_path(path)
        within = Path(built).relative_to(SITE)
        return next((str(p) for p in (SITE / within, SHIPPED / within) if p.exists()), str(ROOT / within))

    def end_headers(self):
        self.send_header("Cache-Control", "no-store, must-revalidate")
        self.send_header("Pragma", "no-cache")
        self.send_header("Expires", "0")
        super().end_headers()

    def do_GET(self):
        if self.path == "/__livereload":
            with _lock:
                body = _stamp.encode()
            self.send_response(200)
            self.send_header("Content-Type", "text/plain")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)
            return
        if self.path == "/__solvestamp":
            with _lock:
                body = _solve_stamp
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)
            return
        page = self.path.split("?")[0].split("#")[0]
        if not page.endswith("/") and Path(super().translate_path(page) + ".html").is_file():
            self.path = page + ".html" + self.path[len(page):]
        super().do_GET()

    def log_message(self, fmt, *args):
        # never onto an inherited pipe: once its reader is gone a write blocks, wedging every request
        line = "%s\n" % (fmt % args)
        try:
            if sys.stderr is not None and sys.stderr.isatty():
                sys.stderr.write(line)
                return
        except Exception:
            pass
        try:
            LOGS.mkdir(exist_ok=True)
            with open(LOGS / "access.log", "a", encoding="utf-8") as fh:
                fh.write(line)
        except Exception:
            pass


def port_taken(port: int) -> bool:
    with socket.socket() as s:
        return s.connect_ex(("127.0.0.1", port)) == 0


def responding(port: int, timeout: float = 3.0) -> bool:
    # a wedged server still accepts connections, so only a reply counts
    try:
        with socket.create_connection(("127.0.0.1", port), timeout) as s:
            s.settimeout(timeout)
            s.sendall(b"HEAD / HTTP/1.0\r\n\r\n")
            return s.recv(12).startswith(b"HTTP/")
    except OSError:
        return False


def listener_pid(port: int) -> int | None:
    try:
        out = subprocess.run(["netstat", "-ano"], capture_output=True, text=True, timeout=15).stdout
    except (OSError, subprocess.SubprocessError):
        return None
    for line in out.splitlines():
        parts = line.split()
        if len(parts) >= 5 and parts[0] == "TCP" and parts[1].endswith(f":{port}") and parts[3] == "LISTENING":
            return int(parts[4])
    return None


def reap_orphans() -> list[int]:
    # a dev.py killed hard leaves its watchers running, and two esbuild watchers race on one bundle
    try:
        out = subprocess.run(
            ["powershell", "-NoProfile", "-Command",
             "Get-CimInstance Win32_Process | Select-Object ProcessId,ParentProcessId,Name,CommandLine | ConvertTo-Json -Compress"],
            capture_output=True, text=True, timeout=30, creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
        ).stdout
        procs = {p["ProcessId"]: (p["ParentProcessId"], (p["CommandLine"] or "").lower(), (p["Name"] or "").lower()) for p in json.loads(out)}
    except (OSError, subprocess.SubprocessError, ValueError):
        return []

    def owned(pid: int) -> bool:
        seen = set()
        while pid in procs and pid not in seen:
            seen.add(pid)
            pid = procs[pid][0]
            _, cmd, name = procs.get(pid, (0, "", ""))
            if name.startswith("python") and "dev.py" in cmd:
                return True
        return False

    mine = str(ROOT / "node_modules").lower()
    orphans = [pid for pid, (_, cmd, name) in procs.items()
               if ("node" in name or "esbuild" in name) and mine in cmd and "--watch" in cmd and not owned(pid)]
    for pid in orphans:
        subprocess.run(["taskkill", "/F", "/T", "/PID", str(pid)], capture_output=True)
    return orphans


def kill_with_me() -> None:
    if os.name != "nt":
        return
    try:
        import ctypes
        from ctypes import wintypes

        class Basic(ctypes.Structure):
            _fields_ = [("PerProcessUserTimeLimit", ctypes.c_int64), ("PerJobUserTimeLimit", ctypes.c_int64),
                        ("LimitFlags", wintypes.DWORD), ("MinimumWorkingSetSize", ctypes.c_size_t),
                        ("MaximumWorkingSetSize", ctypes.c_size_t), ("ActiveProcessLimit", wintypes.DWORD),
                        ("Affinity", ctypes.c_size_t), ("PriorityClass", wintypes.DWORD), ("SchedulingClass", wintypes.DWORD)]

        class Extended(ctypes.Structure):
            _fields_ = [("Basic", Basic), ("IoInfo", ctypes.c_uint64 * 6), ("ProcessMemoryLimit", ctypes.c_size_t),
                        ("JobMemoryLimit", ctypes.c_size_t), ("PeakProcessMemoryUsed", ctypes.c_size_t),
                        ("PeakJobMemoryUsed", ctypes.c_size_t)]

        k32 = ctypes.WinDLL("kernel32", use_last_error=True)
        k32.CreateJobObjectW.restype = wintypes.HANDLE
        k32.CreateJobObjectW.argtypes = [ctypes.c_void_p, wintypes.LPCWSTR]
        k32.GetCurrentProcess.restype = wintypes.HANDLE
        k32.AssignProcessToJobObject.argtypes = [wintypes.HANDLE, wintypes.HANDLE]
        k32.SetInformationJobObject.argtypes = [wintypes.HANDLE, ctypes.c_int, ctypes.c_void_p, wintypes.DWORD]
        job = k32.CreateJobObjectW(None, None)
        info = Extended()
        info.Basic.LimitFlags = 0x2000  # JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
        if job and k32.SetInformationJobObject(job, 9, ctypes.byref(info), ctypes.sizeof(info)):
            k32.AssignProcessToJobObject(job, k32.GetCurrentProcess())
            globals()["_job"] = job  # the handle must stay open for the life of the process
    except Exception:
        pass


def start_watcher(name: str, bin_path: Path, args: list[str]) -> subprocess.Popen | None:
    if not bin_path.exists():
        print(f"no node_modules/{name} — run `npm install`; serving without it")
        return None
    LOGS.mkdir(exist_ok=True)
    log = open(LOGS / f"{name}.log", "w", encoding="utf-8", buffering=1)
    return subprocess.Popen(
        ["node", str(bin_path), *args], cwd=ROOT, stdout=log, stderr=subprocess.STDOUT,
        creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
    )


def _rust_edited() -> float:
    crate = ROOT / "src_rust"
    sources = [crate / "build.rs", crate / "Cargo.toml", *(crate / "src").rglob("*.rs"), *(ROOT / "import").rglob("*.json")]
    try:
        return max(p.stat().st_mtime for p in sources)
    except OSError:
        return 0.0


def _build_wasm() -> None:
    CARGO_LOG.parent.mkdir(exist_ok=True)
    with open(CARGO_LOG, "w", encoding="utf-8", buffering=1) as log:
        built = subprocess.run(
            ["cargo", *CARGO_ARGS], cwd=ROOT, env=CARGO_ENV, stdout=log, stderr=subprocess.STDOUT,
            creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
        )
    if built.returncode == 0:
        WASM.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(CARGO_WASM, WASM)
    else:
        print("src_rust does not build, the pages keep the last WASM: src_rust/target/cargo.log", flush=True)


def _wasm_loop() -> None:
    built = WASM.stat().st_mtime if WASM.exists() else 0.0
    if _rust_edited() <= built:
        built = _rust_edited()
    while True:
        edited = _rust_edited()
        if edited and edited != built:
            built = edited
            _build_wasm()
        time.sleep(RUST_POLL_SECONDS)


def pythonw() -> Path:
    exe = Path(sys.executable)
    beside = exe.with_name("pythonw.exe")
    return beside if beside.exists() else exe


def detach() -> None:
    LOGS.mkdir(exist_ok=True)
    log = open(LOGS / "dev.log", "w", encoding="utf-8", buffering=1)
    rest = [a for a in sys.argv[1:] if a != "--detach"]
    subprocess.Popen(
        [str(pythonw()), str(Path(__file__).resolve()), *rest], cwd=ROOT,
        stdout=log, stderr=subprocess.STDOUT,
        creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0) | getattr(subprocess, "DETACHED_PROCESS", 0),
    )


def compiles() -> bool:
    try:
        compile(Path(__file__).read_text(encoding="utf-8"), __file__, "exec")
        return True
    except (OSError, SyntaxError, ValueError) as e:
        print(f"dev.py changed but does not compile, the running server stays: {e}", flush=True)
        return False


def supervise() -> int:
    me = Path(__file__).resolve()
    seen = me.stat().st_mtime_ns
    while True:
        began, child = time.monotonic(), subprocess.Popen([sys.executable, str(me), *sys.argv[1:], "--child"])
        try:
            while child.poll() is None:
                time.sleep(0.5)
                if me.stat().st_mtime_ns != seen:
                    seen = me.stat().st_mtime_ns
                    if compiles():
                        print("dev.py changed: restarting", flush=True)
                        child.terminate()
                        child.wait()
                        began = 0.0
            if child.returncode == 0:
                return 0
            if time.monotonic() - began < FAILED_SECONDS:
                print(f"the server ended at once (code {child.returncode}): waiting for dev.py to change", flush=True)
                while me.stat().st_mtime_ns == seen:
                    time.sleep(0.5)
                seen = me.stat().st_mtime_ns
            elif began:
                print(f"the server ended (code {child.returncode}): starting it again", flush=True)
        except KeyboardInterrupt:
            child.wait()
            return 0


def main() -> int:
    args = sys.argv[1:]
    serve_only = "--serve-only" in args
    positional = [a for a in args if not a.startswith("--")]
    port = int(positional[0]) if positional else DEFAULT_PORT

    if responding(port):
        print(f"already serving on http://127.0.0.1:{port}/ - nothing to do")
        if reaped := reap_orphans():
            print(f"stopped orphaned watchers: {reaped}")
        return 0

    if port_taken(port):
        pid = listener_pid(port)
        print(f"port {port} held by an unresponsive server (pid {pid}) - replacing it")
        if pid:
            subprocess.run(["taskkill", "/F", "/T", "/PID", str(pid)], capture_output=True)
        for _ in range(20):
            if not port_taken(port):
                break
            time.sleep(0.25)
        else:
            print(f"could not free port {port}")
            return 1

    if "--detach" in args:
        detach()
        print(f"serving http://127.0.0.1:{port}/index.html in the background (dist/dev.log)")
        return 0

    if reaped := reap_orphans():
        print(f"stopped orphaned watchers: {reaped}")
    _sweep_chunks()
    kill_with_me()

    children = []
    if not serve_only:
        # `--watch=forever`: plain --watch stops as its stdin closes, and pythonw has none
        children = [
            start_watcher("tsc", TSC, ["--watch", "--preserveWatchOutput"]),
            start_watcher("esbuild", ESBUILD, [*ESBUILD_ARGS, "--watch=forever"]),
            start_watcher("tools", ESBUILD, [*TOOLS_ARGS, "--watch=forever"]),
        ]

        if shutil.which("cargo"):
            threading.Thread(target=_wasm_loop, daemon=True).start()
        else:
            print("no cargo: serving without rebuilding the WASM")

    threading.Thread(target=_watch_loop, daemon=True).start()
    httpd = ThreadingHTTPServer(("127.0.0.1", port), partial(NoCacheHandler, directory=str(SITE)))
    what = "hot reload" if serve_only else "tsc --watch + esbuild --watch + cargo + hot reload"
    print(f"serving http://127.0.0.1:{port}/index.html  ({what}; ctrl-c to stop)")
    try:
        httpd.serve_forever()
    except KeyboardInterrupt:
        print("\nstopping")
    finally:
        httpd.server_close()
        for child in children:
            if child and child.poll() is None:
                # /T: esbuild's native binary is a grandchild that terminate() leaves running
                subprocess.run(["taskkill", "/F", "/T", "/PID", str(child.pid)], capture_output=True)
    return 0


if __name__ == "__main__":
    if Path(sys.executable).name.lower() == "pythonw.exe":
        LOGS.mkdir(exist_ok=True)
        sys.stdout = sys.stderr = open(LOGS / "dev.log", "w", encoding="utf-8", buffering=1)
        raise SystemExit(main())
    raise SystemExit(main() if "--child" in sys.argv or "--detach" in sys.argv else supervise())
