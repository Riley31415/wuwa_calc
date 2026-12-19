"""The whole dev loop as one always-on process: a no-cache static server with hot reload, plus
the two compilers that produce what it serves (`tsc --watch` and `esbuild --watch`).

    python tools/dev.py              ->  run in the foreground, ctrl-c stops all three
    python tools/dev.py 9000         ->  ...on another port
    python tools/dev.py --serve-only ->  the server alone, no compilers
    python tools/dev.py --detach     ->  leave it running in the background and return at once

then http://127.0.0.1:8731/index.html.

Why not `python -m http.server`: it sends Last-Modified but no Cache-Control and no ETag, so
Chrome falls back to heuristic freshness and will happily serve a stale index.css or bundle on an
ordinary reload — indistinguishable from "the edit did nothing". This serves everything no-store,
and adds hot reload on top: a thread asleep in ReadDirectoryChangesW wakes when a watched
.html/.css/.js file changes and remakes a checksum of their mtimes, and the script index.html
loads polls `/__livereload` and reloads the page the moment it changes. No manual refresh after a
fix lands on disk. (It used to rescan every 0.4 s, walking .git and node_modules each time: 0.1 s a
scan, a quarter of a core all day. Off Windows it still scans, pruned, every 2 s.)

A .ts edit only reaches the browser once something has compiled it, which is why the compilers
live here too rather than in a second terminal — the site is simply always up and always current.

Use 127.0.0.1, not localhost: this binds IPv4 only, and on Windows "localhost" tries the IPv6
loopback (::1) first and falls back after a ~200ms stall, paid on every connection. Browsers keep
zoom per host, not port, so Wuwillion and wuwa_extract serve on 127.0.0.2 and 127.0.0.3.

Already-running is not an error: if the port is taken, this says so and exits 0, so the logon
entry firing while a terminal copy is up does nothing rather than crashing or double-compiling.

tsc and esbuild are launched as node + their local bin rather than through npx: npx on Windows is
a .cmd shim, which means a shell, an extra console window under pythonw, and a process tree that
does not reliably die with its parent. --preserveWatchOutput keeps the log readable — tsc's
default watch mode clears the screen on every rebuild, which through a pipe is a stream of escape
codes.
"""
import ctypes
import hashlib
import json
import os
import re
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
LOGS = ROOT / "logs"
TSC = ROOT / "node_modules" / "typescript" / "bin" / "tsc"
ESBUILD = ROOT / "node_modules" / "esbuild" / "bin" / "esbuild"
DEFAULT_PORT = 8731

# Concatenation only: tsc is still the compiler, this just folds its ~70 output modules into the
# two files the page actually loads (dist/bundle/index.js and the worker's dist/bundle/solver.js,
# plus a shared chunk) — unbundled, a cold load was ~600 module requests (eight workers each
# fetching the whole graph) and the workers came up staggered behind the browser's six-connection
# limit; bundled it is 18, and the search starts ~0.2s sooner. `--entry-names` keeps the worker at the
# same relative path index.js finds it by (`new URL("./solver.js", import.meta.url)`).
ESBUILD_ARGS = [
    "dist/src/page/index.js", "dist/src/page/team.js", "dist/src/page/tierlist.js", "dist/src/solve/solver.js", "--bundle", "--splitting", "--format=esm",
    "--outdir=dist/bundle", "--entry-names=[name]", "--log-level=warning",
    # what the site ships: minified (the worker chunk is parsed nine times a page), its maps left out of git
    "--minify", "--sourcemap",
]

WATCH_EXTS = {".html", ".css", ".js"}
SKIP_DIRS = {"node_modules", ".git", "logs", "__pycache__"}
POLL_SECONDS = 2.0  # the fallback scan, where no change watcher could be set up
SETTLE_SECONDS = 0.15  # after a change, the rest of the same save or rebuild before the scan
RESCAN_SECONDS = 30  # a scan anyway, should an event be lost
_changed = threading.Event()

# What /__livereload reports: a checksum of every watched file's path and mtime, not a counter — a
# counter restarts at 0 with the server, so two runs would repeat the same values, and the page
# keeps a cache of its own solved teams keyed on this (src/index.ts's own `loadSolves`), which has
# to survive a restart and still change the moment any source file does.
_stamp = "0"
_lock = threading.Lock()

# What /__solvestamp reports: which code each cached team solve depends on, so the page keeps every
# solve whose inputs did not change. Content hashes of tsc's output over the worker's import graph:
# a kit file (and the kits it imports) per resonator, and one hash for everything else it reaches
# (engine, echoes, weapons, teams.ts...). Page-only files, .html and .css are outside the graph.
_solve_stamp = b'{"global":"0","kits":{}}'
SOLVER_ROOT = ROOT / "dist" / "src" / "solve" / "solver.js"
KITS_DIR = ROOT / "dist" / "src" / "resonators"
_IMPORT = re.compile(r'(?:\bfrom\s*|\bimport\s*\(?\s*)"(\.{1,2}/[^"]+)"')
_KIT_NAME = re.compile(r'new Resonator\(\{.{0,400}?\bname:\s*"([^"]+)"', re.S)
_code_cache: dict[str, str] = {}


def _code_of(text: str) -> str:
    """`text` with comments dropped and whitespace outside strings collapsed, so a comment or
    formatting edit hashes the same. Strings, templates and regex literals are copied verbatim."""
    if (hit := _code_cache.get(text)) is not None:
        return hit
    out, i, n = [], 0, len(text)
    braces = []  # per open `${`: the brace depth its code started at
    depth, prev = 0, ""  # prev: the last code char, to tell a regex `/` from division

    def template_end(i: int) -> int:
        """From inside a template's text to just past its closing backtick or its next `${`."""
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
    """The import closure of the worker, each file's code (`_code_of`) hashed; a kit is a file one
    folder under resonators/ (an element) that builds a named Resonator."""
    texts, deps, todo = {}, {}, [SOLVER_ROOT]
    while todo:
        p = todo.pop()
        if p in texts:
            continue
        try:
            texts[p] = _code_of(p.read_text(encoding="utf-8"))
        except OSError:
            continue  # mid-rebuild or not built yet: hashed as absent, the next bundle change rehashes
        deps[p] = [(p.parent / m).resolve() for m in _IMPORT.findall(texts[p])]
        todo.extend(deps[p])
    # every file in an element folder is kit code; one that builds a Resonator names a kit, and a kit's
    # second file (its rotations) is stamped with every kit that reaches it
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
    """Whether a path under ROOT moves the checksum: a watched extension outside SKIP_DIRS, and of
    dist/ only the bundle: what the page loads is esbuild's re-bundle of tsc's output a moment
    later, and watching both meant two reloads per edit, the first onto a bundle not yet rebuilt."""
    parts = rel.replace("\\", "/").split("/")
    if Path(parts[-1]).suffix not in WATCH_EXTS or SKIP_DIRS.intersection(parts):
        return False
    return parts[0] != "dist" or (len(parts) > 2 and parts[1] == "bundle")


def _snapshot() -> dict:
    """path -> mtime for every watched file, the skipped folders not walked."""
    state = {}
    for folder, dirs, files in os.walk(ROOT):
        rel = os.path.relpath(folder, ROOT)
        dirs[:] = [d for d in dirs if d not in SKIP_DIRS and (rel != "dist" or d == "bundle")]
        for f in files:
            p = os.path.join(folder, f)
            if _wanted(os.path.relpath(p, ROOT)):
                try:
                    state[p] = os.stat(p).st_mtime
                except OSError:
                    pass  # deleted between the walk and the stat — treat as absent, not fatal
    return state


def _watch_folder(folder: Path) -> bool:
    """A thread asleep in ReadDirectoryChangesW on folder (subtree), _changed.set() when a wanted
    file changed. False where that is not available (not Windows): the caller scans on a timer."""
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
                time.sleep(POLL_SECONDS)  # the handle broke: say so and let the timed rescan carry on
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
    """Delete the chunks esbuild has stopped referencing. It content-hashes the shared chunk into a
    new `chunk-<hash>.js` on every rebuild and never removes the last one, so a long watch session
    piles up ~750KB per edit. A chunk newer than the entries is left alone: mid-rebuild that is the
    incoming one, written before the index.js that will name it."""
    bundle = ROOT / "dist" / "bundle"
    entries = [bundle / "index.js", bundle / "team.js", bundle / "tierlist.js", bundle / "solver.js"]
    try:
        named = "".join(e.read_text(encoding="utf-8") for e in entries)
        newest = max(e.stat().st_mtime for e in entries)
    except OSError:
        return  # no bundle yet, or a read lost to a rebuild — nothing safe to delete
    for p in bundle.glob("chunk-*.js"):
        try:
            if p.name not in named and p.stat().st_mtime <= newest:
                p.unlink()
                p.with_name(p.name + ".map").unlink(missing_ok=True)
        except OSError:
            pass  # raced with esbuild's own write; the next sweep gets it


def _stamp_pages() -> None:
    """Minify index.css and write the build id into the pages (tools/build/stamp.mjs), so the committed HTML always names the
    committed sheet and bundle.
    Before the snapshot the page reloads onto: its own write is part of that reload, not a second one."""
    try:
        subprocess.run(["node", str(ROOT / "tools" / "build" / "stamp.mjs")], cwd=ROOT, capture_output=True, timeout=30,
                       creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0))
    except (OSError, subprocess.SubprocessError):
        pass  # no bundle yet, or node missing: the pages keep the id they have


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
            # rehashed only as the bundle changes, so a page never pairs new hashes with an old bundle
            solve = _solve_stamps()
            with _lock:
                _stamp = str(zlib.crc32(repr(sorted(cur.items())).encode()))
                _solve_stamp = solve
            last = cur


class NoCacheHandler(SimpleHTTPRequestHandler):
    # HTTP/1.1 so the browser keeps one connection open across the whole request waterfall instead
    # of paying a fresh TCP handshake per file; SimpleHTTPRequestHandler defaults to 1.0.
    protocol_version = "HTTP/1.1"

    def end_headers(self):
        self.send_header("Cache-Control", "no-store, must-revalidate")
        self.send_header("Pragma", "no-cache")
        self.send_header("Expires", "0")
        super().end_headers()

    def do_GET(self):
        # polled by the reload script index.html loads — never touches the filesystem itself, just
        # reports whatever the watch thread last saw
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
        # a static host serves team.html at /team (and tierlist.html alike); so does this
        for page in ("/team", "/tierlist"):
            if self.path.split("?")[0].split("#")[0] == page:
                self.path = page + ".html" + self.path[len(page):]
        super().do_GET()

    def log_message(self, fmt, *args):
        """One line per request, without the timestamp noise — and never onto an inherited pipe.

        A pipe whose reader has gone (the terminal or agent session that launched this, once it
        ends) blocks on write rather than failing, and since this runs on the handler thread every
        request would wedge behind it: the port stays open, nothing is answered, and `dev.py` sees
        a live listener and declines to restart. A file cannot block that way; a tty is a real
        console someone is watching, so that still gets the line."""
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
    """Whether something on the port actually answers, not merely accepts.

    A wedged server still holds the socket open, so "is the port taken" cannot tell a healthy copy
    from one that will never reply — and that is the difference between "nothing to do" and "the
    page is down for no reason"."""
    try:
        with socket.create_connection(("127.0.0.1", port), timeout) as s:
            s.settimeout(timeout)
            s.sendall(b"HEAD / HTTP/1.0\r\n\r\n")
            return s.recv(12).startswith(b"HTTP/")
    except OSError:
        return False


def listener_pid(port: int) -> int | None:
    """The pid holding the port, off netstat — used only to clear a wedged copy of this server."""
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
    """Kill this checkout's tsc/esbuild watchers that no live dev.py owns, and return their pids.

    A dev.py that dies hard (taskkill /F, a closed session) never reaches its `finally`, so its
    watchers outlive it. Two esbuild watchers on one dist/bundle race: rival chunks, a bundle that
    lags minutes behind the edit, a page that dies on load. Owned = some ancestor is a dev.py."""
    try:
        out = subprocess.run(
            ["powershell", "-NoProfile", "-Command",
             "Get-CimInstance Win32_Process | Select-Object ProcessId,ParentProcessId,Name,CommandLine | ConvertTo-Json -Compress"],
            capture_output=True, text=True, timeout=30, creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
        ).stdout
        procs = {p["ProcessId"]: (p["ParentProcessId"], (p["CommandLine"] or "").lower(), (p["Name"] or "").lower()) for p in json.loads(out)}
    except (OSError, subprocess.SubprocessError, ValueError):
        return []  # no PowerShell or an unreadable listing: leave everything alone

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
    """Put this process in a Windows job that kills every member when it closes, so the watchers it
    starts (they inherit the job) die with it however it ends, a hard kill included. Best effort."""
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
    """One compiler in the background, output tee'd to logs/<name>.log so a compile error is still
    readable when this is running hidden off the logon entry.

    CREATE_NO_WINDOW: under pythonw there is no console to inherit, and without this Windows gives
    the child one of its own, which pops a black box on the desktop at every logon."""
    if not bin_path.exists():
        print(f"no node_modules/{name} — run `npm install`; serving without it")
        return None
    LOGS.mkdir(exist_ok=True)
    log = open(LOGS / f"{name}.log", "w", encoding="utf-8", buffering=1)
    return subprocess.Popen(
        ["node", str(bin_path), *args], cwd=ROOT, stdout=log, stderr=subprocess.STDOUT,
        creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
    )




def pythonw() -> Path:
    """The windowless interpreter beside this one, so a detached copy has no console to show."""
    exe = Path(sys.executable)
    beside = exe.with_name("pythonw.exe")
    return beside if beside.exists() else exe


def detach() -> None:
    """This same script again without --detach, windowless and off this process tree, so the caller
    returns at once and the watchers outlive the terminal that started them."""
    LOGS.mkdir(exist_ok=True)
    log = open(LOGS / "dev.log", "w", encoding="utf-8", buffering=1)
    rest = [a for a in sys.argv[1:] if a != "--detach"]
    subprocess.Popen(
        [str(pythonw()), str(Path(__file__).resolve()), *rest], cwd=ROOT,
        stdout=log, stderr=subprocess.STDOUT,
        creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0) | getattr(subprocess, "DETACHED_PROCESS", 0),
    )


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

    # Holding the socket without answering: a copy that wedged rather than exited. Left alone it
    # keeps the port and the page stays dark, so it is cleared and replaced rather than reported.
    if port_taken(port):
        pid = listener_pid(port)
        print(f"port {port} held by an unresponsive server (pid {pid}) - replacing it")
        if pid:
            # /T: its watchers go with it rather than being left to race the new ones
            subprocess.run(["taskkill", "/F", "/T", "/PID", str(pid)], capture_output=True)
        for _ in range(20):
            if not port_taken(port):
                break
            time.sleep(0.25)
        else:
            print(f"could not free port {port}")
            return 1

    # after the port check, so asking to detach onto a port already served is still a no-op
    if "--detach" in args:
        detach()
        print(f"serving http://127.0.0.1:{port}/index.html in the background (logs/dev.log)")
        return 0

    # clear whatever the last session left behind before the watch starts adding to it
    if reaped := reap_orphans():
        print(f"stopped orphaned watchers: {reaped}")
    _sweep_chunks()
    kill_with_me()

    children = []
    if not serve_only:
        # esbuild's inputs are tsc's outputs, so on a checkout with no dist/ yet it has nothing to
        # bundle until the first tsc pass lands; its watch picks that up on its own.
        # `--watch=forever`, not `--watch`: plain watch mode stops itself the moment its stdin
        # closes (esbuild's guard against outliving a parent), and under pythonw at logon there is
        # no stdin to inherit, so it quit before the first edit. This process terminates it below.
        children = [
            start_watcher("tsc", TSC, ["--watch", "--preserveWatchOutput"]),
            start_watcher("esbuild", ESBUILD, [*ESBUILD_ARGS, "--watch=forever"]),
        ]

    threading.Thread(target=_watch_loop, daemon=True).start()
    httpd = ThreadingHTTPServer(("127.0.0.1", port), partial(NoCacheHandler, directory=str(ROOT)))
    what = "hot reload" if serve_only else "tsc --watch + esbuild --watch + hot reload"
    print(f"serving http://127.0.0.1:{port}/index.html  ({what}; ctrl-c to stop)")
    try:
        httpd.serve_forever()
    except KeyboardInterrupt:
        print("\nstopping")
    finally:
        httpd.server_close()
        for child in children:
            if child and child.poll() is None:
                # the tree: esbuild's native binary is a grandchild that terminate() leaves running
                subprocess.run(["taskkill", "/F", "/T", "/PID", str(child.pid)], capture_output=True)
    return 0


if __name__ == "__main__":
    # under pythonw there is no console: send both streams to a log so a traceback is not lost
    if Path(sys.executable).name.lower() == "pythonw.exe":
        LOGS.mkdir(exist_ok=True)
        sys.stdout = sys.stderr = open(LOGS / "dev.log", "w", encoding="utf-8", buffering=1)
    raise SystemExit(main())
