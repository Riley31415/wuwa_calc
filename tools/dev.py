"""The dev server: compiles, serves and hot-reloads the site at http://127.0.0.1:8731/index.html.

    python tools/dev.py [port]             # restarts itself when this file is saved
    python tools/dev.py --serve-only       # no compilers
    python tools/dev.py --detach           # in the background, its output in web/dist/logs/dev.log

Writes web/dist/bundle/, tools/, wasm/ and logs/, assets/webp/ and engine/target/. When it builds what: docs/site.md."""
import os
import subprocess
import sys
import time

FAILED_SECONDS = 3
RESTART = 75  # the server's exit code when dev.py was saved


def supervise() -> int:
    me = os.path.abspath(__file__)
    while True:
        seen, began = os.stat(me).st_mtime_ns, time.monotonic()
        child = subprocess.Popen([sys.executable, me, *sys.argv[1:], "--child"])
        try:
            code = child.wait()
            if code == 0:
                return 0
            if code == RESTART:
                print("dev.py changed: restarting", flush=True)
            elif time.monotonic() - began < FAILED_SECONDS:
                print(f"the server ended at once (code {code}): waiting for dev.py to change", flush=True)
                while os.stat(me).st_mtime_ns == seen:
                    time.sleep(1)
            else:
                print(f"the server ended (code {code}): starting it again", flush=True)
        except KeyboardInterrupt:
            child.wait()
            return 0


# before the other imports, so that the process that only waits loads none of them
if __name__ == "__main__" and not {"--child", "--detach"} & {*sys.argv} and "pythonw" not in sys.executable.lower():
    raise SystemExit(supervise())

import ctypes
import ctypes.wintypes as wintypes
import json
import select
import shutil
import socket
import threading
import zlib
from collections.abc import Callable
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from stat import S_ISREG

ROOT = Path(__file__).resolve().parent.parent
from assets import all_jobs, is_stale

WEB = ROOT / "web"
CRATE = ROOT / "engine"
SITE = WEB / "dist"
BUNDLE = SITE / "bundle"
LOGS = SITE / "logs"
WASM = SITE / "wasm" / "phrololab.wasm"
CATALOG = WASM.with_name("catalog.json")
TSC = WEB / "node_modules" / "typescript" / "bin" / "tsc"
ESBUILD = WEB / "node_modules" / "esbuild" / "bin" / "esbuild"
DEFAULT_PORT = 8731

CARGO_ARGS = [
    "rustc", "--profile", "quick", "--target", "wasm32-unknown-unknown",
    "--lib", "--crate-type", "cdylib", "--", "-Zthreads=8", "-Cstrip=symbols",
]
# lets the stable compiler take -Zthreads, which reads the crate on several cores
CARGO_ENV = {**os.environ, "RUSTC_BOOTSTRAP": "1"}
CARGO_WASM = CRATE / "target" / "wasm32-unknown-unknown" / "quick" / WASM.name
CARGO_LOG = CRATE / "target" / "cargo.log"
ESBUILD_ARGS = [
    "src/index.ts", "src/team.ts", "src/tierlist.ts", "src/resonators.ts", "src/account.ts",
    "src/insights.ts", "src/state/rustworker.ts", "--bundle", "--splitting", "--format=esm",
    "--outdir=dist/bundle", "--entry-names=[name]", "--log-level=warning",
    "--minify", "--sourcemap",
]
# the modules the pages under tools/ load
TOOLS_ARGS = [
    "src/detail/backdropanim.ts", "src/model.ts", "src/game/catalog.ts", "src/ui/banners.ts",
    "src/ui/theme.ts", "src/state/rustworker.ts", "--bundle", "--splitting", "--format=esm",
    "--outdir=dist/tools", "--entry-names=[name]", "--log-level=warning",
]

POLL_SECONDS = 2.0
SETTLE_SECONDS = 0.15
RUST_STILL_SECONDS = 2.0
HEARTBEAT_SECONDS = 30  # finds the event streams whose tab is gone

_pages, _scripts, _rust, _assets = (threading.Event() for _ in range(4))
PAGE_FOLDERS = ("web/src", "web/dist/bundle", "web/dist/wasm", "tools", "assets")
PAGE_EXTS = {".html", ".css", ".js", ".wasm"}
RUST_FOLDERS = ("engine", "engine/src", "engine/build", "data")
RUST_EXTS = {".rs", ".toml", ".lock", ".json"}
KINDS = (
    (_pages, PAGE_FOLDERS, PAGE_EXTS),
    (_scripts, ("web/src",), {".ts", ".json"}),
    (_rust, RUST_FOLDERS, RUST_EXTS),
    (_assets, ("assets",), {".png", ".webp", ".gif", ".jpg"}),
)
# never all of engine/: a build writes thousands of files in its target/
WATCHED = {"web/src": True, "web/dist": True, "tools": True, "data": True, "assets": True,
           "engine": False, "engine/src": True, "engine/build": True}

_saved = threading.Event()

# the event streams' sockets: a page keeps one only while its tab is in front
_fronts = set()

# a checksum, not a counter, so it survives a restart
_stamp = "0"
_moved = threading.Condition()


# what reads the game is not in this repo: with none found, only the banner test page's full-size textures are missing
def data_export() -> Path | None:
    named = os.environ.get("DATA_EXPORT")
    folders = [Path(named)] if named else []
    return next((folder for folder in [*folders, ROOT.parent] if (folder / "calc_export").is_dir()), None)


def full_pages() -> Callable[[str], Path] | None:
    export = data_export()
    if not export:
        return None
    os.environ["WUWA_CALC"] = str(ROOT)
    sys.path.append(str(export / "calc_export" / "banners"))
    from client import full_page
    return full_page


full_page = full_pages()


def _gone(front: socket.socket) -> bool:
    try:
        return bool(select.select([front], [], [], 0)[0]) and not front.recv(1, socket.MSG_PEEK)
    except (OSError, ValueError):
        return True


def _looking() -> bool:
    return any(not _gone(front) for front in list(_fronts))


def _heard(path: str) -> None:
    if path == "tools/dev.py":
        _saved.set()
    for event, folders, exts in KINDS:
        if Path(path).suffix.lower() in exts and any(path.startswith(f"{folder}/") for folder in folders):
            event.set()


def _heard_any(watched: str) -> None:
    _saved.set()
    for event, folders, _ in KINDS:
        if any(f"{folder}/".startswith(f"{watched}/") or f"{watched}/".startswith(f"{folder}/") for folder in folders):
            event.set()


def _files(folder: str, exts: set[str] | None = None, deep: bool = True) -> dict[str, int]:
    found = {}
    for at, dirs, files in os.walk(ROOT / folder):
        dirs[:] = [d for d in dirs if deep and d != "__pycache__"]
        for f in files:
            if exts and Path(f).suffix.lower() not in exts:
                continue
            path = os.path.join(at, f)
            try:
                found[os.path.relpath(path, ROOT).replace("\\", "/")] = os.stat(path).st_mtime_ns
            except OSError:
                pass
    return found


def _snapshot() -> dict[str, int]:
    return {path: edited for folder in PAGE_FOLDERS for path, edited in _files(folder, PAGE_EXTS).items()}


def _scan(folder: str, deep: bool) -> None:
    last = _files(folder, deep=deep)
    while True:
        time.sleep(POLL_SECONDS)
        now = _files(folder, deep=deep)
        for path, _ in now.items() ^ last.items():
            _heard(path)
        last = now


def _listen(folder: str, deep: bool) -> None:
    if os.name != "nt":
        return _scan(folder, deep)
    k32 = ctypes.WinDLL("kernel32", use_last_error=True)
    k32.CreateFileW.restype = ctypes.c_void_p
    k32.CreateFileW.argtypes = [ctypes.c_wchar_p, ctypes.c_uint32, ctypes.c_uint32, ctypes.c_void_p,
                                ctypes.c_uint32, ctypes.c_uint32, ctypes.c_void_p]
    k32.ReadDirectoryChangesW.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_uint32, ctypes.c_int,
                                          ctypes.c_uint32, ctypes.POINTER(ctypes.c_uint32), ctypes.c_void_p,
                                          ctypes.c_void_p]
    # FILE_LIST_DIRECTORY, share all, OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS (needed to open a folder)
    handle = k32.CreateFileW(str(ROOT / folder), 1, 7, None, 3, 0x02000000, None)
    if not handle or handle == ctypes.c_void_p(-1).value:
        print(f"no change watcher on {folder}: scanning it every {POLL_SECONDS:g} s", flush=True)
        return _scan(folder, deep)
    notify = 0x1 | 0x2 | 0x8 | 0x10 | 0x100  # file name, dir name, size, last write, creation
    buf = ctypes.create_string_buffer(64 * 1024)
    got = ctypes.c_uint32()
    while True:
        if not k32.ReadDirectoryChangesW(handle, buf, len(buf), deep, notify, ctypes.byref(got), None, None):
            time.sleep(POLL_SECONDS)
            _heard_any(folder)
            continue
        if got.value == 0:  # buffer overflow: something changed, no names
            _heard_any(folder)
            continue
        off = 0
        while True:  # FILE_NOTIFY_INFORMATION: next offset, action, name bytes, name (UTF-16)
            nxt, _, size = ctypes.cast(ctypes.byref(buf, off), ctypes.POINTER(ctypes.c_uint32 * 3)).contents
            name = ctypes.wstring_at(ctypes.byref(buf, off + 12), size // 2)
            _heard(f"{folder}/{name}".replace("\\", "/"))
            if not nxt:
                break
            off += nxt


def _still(changed: threading.Event, seconds: float) -> None:
    changed.wait()
    changed.clear()
    while changed.wait(seconds):
        changed.clear()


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
        subprocess.run(["node", str(WEB / "build" / "stamp.mjs"), "dist"], cwd=ROOT, capture_output=True, timeout=30,
                       creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0))
    except (OSError, subprocess.SubprocessError):
        pass


def _pages_loop() -> None:
    global _stamp
    last = None
    while True:
        cur = _snapshot()
        if cur != last:
            if last is not None:
                # before the stamp, so the deletions are already in the snapshot the page reloads onto
                _sweep_chunks()
                _stamp_pages()
                cur = _snapshot()
            with _moved:
                _stamp = str(zlib.crc32(repr(sorted(cur.items())).encode()))
                _moved.notify_all()
            last = cur
        _still(_pages, SETTLE_SECONDS)


class NoCacheHandler(SimpleHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    timeout = 30  # an idle connection, and its thread, ends after this
    disable_nagle_algorithm = True  # headers and body are two writes
    tag = None

    def send_head(self):
        self.tag = None
        path = Path(self.translate_path(self.path))
        try:
            status = (path / "index.html" if self.path.split("?")[0].endswith("/") else path).stat()
            if S_ISREG(status.st_mode):
                self.tag = f'"{status.st_size:x}-{status.st_mtime_ns:x}"'
        except (OSError, ValueError):
            pass  # missing: super() answers
        if self.tag and self.headers.get("If-None-Match") == self.tag:
            self.send_response(304)
            self.end_headers()
            return None
        return super().send_head()

    # the browser asks at every load, and what it has already is not sent again
    def end_headers(self):
        if self.tag:
            self.send_header("ETag", self.tag)
        self.send_header("Cache-Control", "no-cache")
        self.tag = None
        super().end_headers()

    # what isn't in the built site is served off the repo: assets, tools, export.
    # spine/<id>.png is a banner set's full-size page, for tools/banners/
    def translate_path(self, path):
        built = super().translate_path(path)
        within = Path(built).relative_to(SITE)
        if within.parts[:1] == ("spine",) and full_page:
            return str(full_page(within.stem))
        return str(SITE / within if (SITE / within).exists() else ROOT / within)

    def send_events(self):
        self.close_connection = True
        self.send_response(200)
        self.send_header("Content-Type", "text/event-stream")
        self.end_headers()
        sent = None
        with _moved:
            _fronts.add(self.connection)
            _moved.notify_all()
        try:
            while True:
                with _moved:
                    _moved.wait_for(lambda: _stamp != sent, HEARTBEAT_SECONDS)
                    now = _stamp
                self.wfile.write(b":\n\n" if now == sent else f"data: {now}\n\n".encode())
                sent = now
        except OSError:
            pass  # the tab closed, was hidden or reloaded
        finally:
            _fronts.discard(self.connection)

    def do_GET(self):
        if self.path == "/__reload":
            self.send_events()
            return
        page = self.path.split("?")[0].split("#")[0]
        if not page.endswith("/") and Path(super().translate_path(page) + ".html").is_file():
            self.path = page + ".html" + self.path[len(page):]
        super().do_GET()

    def log_request(self, code="-", size="-"):
        if code == "-" or int(code) >= 400:
            super().log_request(code, size)

    def log_error(self, fmt, *args):
        pass  # log_request has it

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
            LOGS.mkdir(parents=True, exist_ok=True)
            with open(LOGS / "access.log", "a", encoding="utf-8") as fh:
                fh.write(line)
        except Exception:
            pass


class Server(ThreadingHTTPServer):
    allow_reuse_address = os.name != "nt"  # on Windows it lets a second server share the port
    request_queue_size = 128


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


class _JobLimits(ctypes.Structure):
    _fields_ = [("PerProcessUserTimeLimit", ctypes.c_int64), ("PerJobUserTimeLimit", ctypes.c_int64),
                ("LimitFlags", wintypes.DWORD), ("MinimumWorkingSetSize", ctypes.c_size_t),
                ("MaximumWorkingSetSize", ctypes.c_size_t), ("ActiveProcessLimit", wintypes.DWORD),
                ("Affinity", ctypes.c_size_t), ("PriorityClass", wintypes.DWORD), ("SchedulingClass", wintypes.DWORD),
                ("IoInfo", ctypes.c_uint64 * 6), ("Memory", ctypes.c_size_t * 4)]


_jobs = []


def join_job() -> None:
    """Puts this process in a job that ends what it started when it ends."""
    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel.CreateJobObjectW.restype = kernel.GetCurrentProcess.restype = wintypes.HANDLE
    kernel.CreateJobObjectW.argtypes = [ctypes.c_void_p, wintypes.LPCWSTR]
    kernel.AssignProcessToJobObject.argtypes = [wintypes.HANDLE, wintypes.HANDLE]
    kernel.SetInformationJobObject.argtypes = [wintypes.HANDLE, ctypes.c_int, ctypes.c_void_p, wintypes.DWORD]
    job, limits = kernel.CreateJobObjectW(None, None), _JobLimits(LimitFlags=0x2000)  # kill on close
    if not (job and kernel.SetInformationJobObject(job, 9, ctypes.byref(limits), ctypes.sizeof(limits))
            and kernel.AssignProcessToJobObject(job, kernel.GetCurrentProcess())):
        raise ctypes.WinError(ctypes.get_last_error())
    _jobs.append(job)  # the handle stays open for the life of the process


def reap_orphans() -> list[int]:
    # a dev.py killed hard may leave its watchers running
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

    mine = str(WEB / "node_modules").lower()
    orphans = [pid for pid, (_, cmd, name) in procs.items()
               if ("node" in name or "esbuild" in name) and mine in cmd and "--watch" in cmd and not owned(pid)]
    for pid in orphans:
        subprocess.run(["taskkill", "/F", "/T", "/PID", str(pid)], capture_output=True)
    return orphans


def installed(name: str, bin_path: Path) -> bool:
    if not bin_path.exists():
        print(f"no web/node_modules/{name}: run `npm install` in web/; serving without it")
    return bin_path.exists()


def start_tsc() -> subprocess.Popen:
    LOGS.mkdir(parents=True, exist_ok=True)
    log = open(LOGS / "tsc.log", "w", encoding="utf-8", buffering=1)
    return subprocess.Popen(["node", str(TSC), "--watch", "--preserveWatchOutput"], cwd=WEB, stdout=log,
                            stderr=subprocess.STDOUT, creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0))


def _run(command: list[str], log: Path, cwd: Path = ROOT, env: dict | None = None) -> bool:
    log.parent.mkdir(parents=True, exist_ok=True)
    with open(log, "w", encoding="utf-8", buffering=1) as out:
        return not subprocess.run(command, cwd=cwd, env=env, stdout=out, stderr=subprocess.STDOUT,
                                  creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0)).returncode


def _scripts_loop() -> None:
    while True:
        # not esbuild's own --watch: it scans its files all day, and a whole bundle takes a tenth of a second
        for name, args in (("esbuild", ESBUILD_ARGS), ("tools", TOOLS_ARGS)):
            if not _run(["node", str(ESBUILD), *args], LOGS / f"{name}.log", WEB):
                print(f"web/src/ does not bundle, the pages keep the last: web/dist/logs/{name}.log", flush=True)
        _still(_scripts, SETTLE_SECONDS)


def _rust_edited() -> int:
    return max(edited for folder in RUST_FOLDERS for edited in _files(folder, RUST_EXTS, WATCHED[folder]).values())


def _build_wasm() -> None:
    began = time.monotonic()
    if _run(["cargo", *CARGO_ARGS], CARGO_LOG, CRATE, CARGO_ENV):
        if not _run(["node", str(WEB / "build" / "solved.mjs"), "catalog", str(CARGO_WASM)], LOGS / "catalog.log"):
            print("the new WASM gives no catalog, the pages keep the last: web/dist/logs/catalog.log", flush=True)
            return
        shutil.copyfile(CARGO_WASM, WASM)
        print(f"WASM built in {time.monotonic() - began:.0f} s", flush=True)
    else:
        print("engine/ does not build, the pages keep the last WASM: engine/target/cargo.log", flush=True)


def _wasm_loop() -> None:
    if not (WASM.exists() and CATALOG.exists()) or _rust_edited() > WASM.stat().st_mtime_ns:
        _rust.set()
    while True:
        _still(_rust, RUST_STILL_SECONDS)
        if not _looking():
            print("engine/ or data/ changed and no page is open: a WASM build is owed, for when one is", flush=True)
            with _moved:
                _moved.wait_for(_looking)
            if _rust.is_set():
                continue
        _build_wasm()


def _assets_loop() -> None:
    while True:
        try:
            if any(is_stale(job) for job in all_jobs()):
                if not _run([sys.executable, str(ROOT / "tools" / "assets.py")], LOGS / "assets.log"):
                    print("an asset cannot be made: web/dist/logs/assets.log", flush=True)
        except OSError:
            pass
        _still(_assets, SETTLE_SECONDS)


def pythonw() -> Path:
    exe = Path(sys.executable)
    beside = exe.with_name("pythonw.exe")
    return beside if beside.exists() else exe


def detach() -> None:
    LOGS.mkdir(parents=True, exist_ok=True)
    log = open(LOGS / "dev.log", "w", encoding="utf-8", buffering=1)
    rest = [a for a in sys.argv[1:] if a != "--detach"]
    subprocess.Popen(
        [str(pythonw()), str(Path(__file__).resolve()), *rest], cwd=ROOT,
        stdout=log, stderr=subprocess.STDOUT,
        creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0) | getattr(subprocess, "DETACHED_PROCESS", 0),
    )


def _restart_when_saved() -> None:
    me = Path(__file__).resolve()
    seen = me.stat().st_mtime_ns
    while True:
        _saved.wait()
        time.sleep(SETTLE_SECONDS)
        _saved.clear()
        try:
            now = me.stat().st_mtime_ns
            if now == seen:
                continue
            seen = now
            compile(me.read_text(encoding="utf-8"), str(me), "exec")
        except (OSError, SyntaxError, ValueError) as e:
            print(f"dev.py changed but does not compile, the running server stays: {e}", flush=True)
            continue
        os._exit(RESTART)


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
        print(f"serving http://127.0.0.1:{port}/index.html in the background (web/dist/logs/dev.log)")
        return 0

    if reaped := reap_orphans():
        print(f"stopped orphaned watchers: {reaped}")
    _sweep_chunks()
    if os.name == "nt":
        join_job()  # what it started ends with it, however it ends

    for made in ("bundle", "wasm"):
        (SITE / made).mkdir(parents=True, exist_ok=True)
    for folder, deep in WATCHED.items():
        threading.Thread(target=_listen, args=(folder, deep), daemon=True).start()

    if "--child" in args:
        threading.Thread(target=_restart_when_saved, daemon=True).start()

    if not full_page:
        print("no data export (DATA_EXPORT names its folder): tools/banners/animtest.html without the full-size textures")

    tsc = None
    if not serve_only:
        threading.Thread(target=_assets_loop, daemon=True).start()
        tsc = start_tsc() if installed("typescript", TSC) else None
        if installed("esbuild", ESBUILD):
            threading.Thread(target=_scripts_loop, daemon=True).start()
        if shutil.which("cargo"):
            threading.Thread(target=_wasm_loop, daemon=True).start()
        else:
            print("no cargo: serving without rebuilding the WASM")

    threading.Thread(target=_pages_loop, daemon=True).start()
    httpd = Server(("127.0.0.1", port), partial(NoCacheHandler, directory=str(SITE)))
    what = "hot reload" if serve_only else "tsc --watch + esbuild + cargo + hot reload"
    print(f"serving http://127.0.0.1:{port}/index.html  ({what}; ctrl-c to stop)")
    try:
        httpd.serve_forever()
    except KeyboardInterrupt:
        print("\nstopping")
    finally:
        httpd.server_close()
        if tsc and tsc.poll() is None:
            # /T: node is a child of the wrapper's
            subprocess.run(["taskkill", "/F", "/T", "/PID", str(tsc.pid)], capture_output=True)
    return 0


if __name__ == "__main__":
    if Path(sys.executable).name.lower() == "pythonw.exe":
        LOGS.mkdir(parents=True, exist_ok=True)
        sys.stdout = sys.stderr = open(LOGS / "dev.log", "w", encoding="utf-8", buffering=1)
        raise SystemExit(main())
    raise SystemExit(main())
