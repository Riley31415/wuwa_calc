"""Runs a heavy command so that the owner of the PC never feels it: a build, the tests, a precompute.

    python tools/quiet.py -- cargo test --profile quick <name>
    python tools/quiet.py --cpus 2 -- npm --prefix web run wasm

The command and everything it starts stay on the last few logical processors whatever `-j` or thread count they pick, at
idle CPU priority and very low disk priority, and end when this does. Every quiet job gets the same processors, so that
two at once slow each other and not the owner. How many: --cpus, else QUIET_CPUS, else 4, in whole cores (an odd count is
rounded down). cargo and Rust's tests are told the same count unless CARGO_BUILD_JOBS or RUST_TEST_THREADS is set.
Exits with the command's code and writes nothing. From Python: `limit()` does it to the process that calls it."""
import argparse
import ctypes
import os
import shutil
import subprocess
import sys
from ctypes import wintypes

BUDGET = int(os.environ.get("QUIET_CPUS") or 4)
KILL_ON_CLOSE, AFFINITY, PRIORITY = 0x2000, 0x10, 0x20
EXTENDED_LIMITS, IO_PRIORITY, VERY_LOW = 9, 33, 0
_jobs = []


class Basic(ctypes.Structure):
    _fields_ = [("PerProcessUserTimeLimit", ctypes.c_int64), ("PerJobUserTimeLimit", ctypes.c_int64),
                ("LimitFlags", wintypes.DWORD), ("MinimumWorkingSetSize", ctypes.c_size_t),
                ("MaximumWorkingSetSize", ctypes.c_size_t), ("ActiveProcessLimit", wintypes.DWORD),
                ("Affinity", ctypes.c_size_t), ("PriorityClass", wintypes.DWORD), ("SchedulingClass", wintypes.DWORD)]


class Extended(ctypes.Structure):
    _fields_ = [("Basic", Basic), ("IoInfo", ctypes.c_uint64 * 6), ("ProcessMemoryLimit", ctypes.c_size_t),
                ("JobMemoryLimit", ctypes.c_size_t), ("PeakProcessMemoryUsed", ctypes.c_size_t),
                ("PeakJobMemoryUsed", ctypes.c_size_t)]


def _kernel() -> ctypes.WinDLL:
    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel.CreateJobObjectW.restype = kernel.GetCurrentProcess.restype = wintypes.HANDLE
    kernel.CreateJobObjectW.argtypes = [ctypes.c_void_p, wintypes.LPCWSTR]
    kernel.AssignProcessToJobObject.argtypes = [wintypes.HANDLE, wintypes.HANDLE]
    kernel.SetInformationJobObject.argtypes = [wintypes.HANDLE, ctypes.c_int, ctypes.c_void_p, wintypes.DWORD]
    kernel.GetProcessAffinityMask.argtypes = [wintypes.HANDLE, *[ctypes.POINTER(ctypes.c_size_t)] * 2]
    return kernel


def join_job(mask: int = 0) -> None:
    """Puts this process in a job that ends what it started when it ends; with a mask, on those processors at idle priority."""
    kernel = _kernel()
    job, info = kernel.CreateJobObjectW(None, None), Extended()
    info.Basic.LimitFlags = KILL_ON_CLOSE | (AFFINITY | PRIORITY if mask else 0)
    info.Basic.Affinity, info.Basic.PriorityClass = mask, subprocess.IDLE_PRIORITY_CLASS if mask else 0
    if not (job and kernel.SetInformationJobObject(job, EXTENDED_LIMITS, ctypes.byref(info), ctypes.sizeof(info))
            and kernel.AssignProcessToJobObject(job, kernel.GetCurrentProcess())):
        raise ctypes.WinError(ctypes.get_last_error())
    _jobs.append(job)  # the handle stays open for the life of the process


def last_processors(count: int) -> int:
    kernel, mine, all_there_are = _kernel(), ctypes.c_size_t(), ctypes.c_size_t()
    kernel.GetProcessAffinityMask(kernel.GetCurrentProcess(), ctypes.byref(mine), ctypes.byref(all_there_are))
    allowed = [at for at in range(mine.value.bit_length()) if mine.value >> at & 1]
    return sum(1 << at for at in allowed[-count:])


def limit(cpus: int = BUDGET) -> None:
    """This process and all it starts from now on, for good."""
    cpus = max(1, cpus - cpus % 2)
    os.environ.setdefault("CARGO_BUILD_JOBS", str(cpus))
    os.environ.setdefault("RUST_TEST_THREADS", str(cpus))
    if os.name != "nt":
        os.nice(19)
        return
    join_job(last_processors(cpus))
    # no job limit does this; a child takes it from its parent
    level = ctypes.c_ulong(VERY_LOW)
    ctypes.WinDLL("ntdll").NtSetInformationProcess(wintypes.HANDLE(-1), IO_PRIORITY, ctypes.byref(level), ctypes.sizeof(level))


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--cpus", type=int, default=BUDGET)
    parser.add_argument("command", nargs=argparse.REMAINDER)
    args = parser.parse_args()
    command = args.command[1:] if args.command[:1] == ["--"] else args.command
    if not command:
        parser.error("no command: python tools/quiet.py -- <command ...>")
    limit(args.cpus)
    # by its full path: `npm` is a .cmd, which Windows does not find by its bare name
    program = shutil.which(command[0])
    if not program:
        sys.exit(f"{command[0]}: no such command")
    try:
        return subprocess.run([program, *command[1:]]).returncode
    except KeyboardInterrupt:
        return 130


if __name__ == "__main__":
    raise SystemExit(main())
