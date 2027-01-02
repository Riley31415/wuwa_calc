"""The stack frames of two built programs, function by function: which grew over a page, where a count says that `chkstk` did
(docs/engine/speed.md # counted).

    python tools/frames.py <before> <after>             # two programs with their .pdb beside them, or folders of
                                                        # %TEMP%/phrololab_measure/programs, whose `count.exe` is taken
    python tools/frames.py <before> <after> --top 40    # more of them (default 20)
    python tools/frames.py <before> <after> --over 0    # small frames too (default: from 600 bytes on, on either side)

It prints a line for each function of the engine whose frame differs, the largest difference first: its bytes before and after,
with a `*` where one side is over a page and the other is not. 0 is a function that side does not have, as it is inlined there.
The sizes are of the unwind data, so nothing runs and nothing is written. It needs Windows, whose dbghelp reads the names."""
import argparse
import ctypes
import re
import struct
import sys
from ctypes import wintypes
from pathlib import Path

PAGE = 4096
NAME = 1900
PROGRAM = Path("target", "solve", "examples", "count.exe")


class Symbol(ctypes.Structure):
    _fields_ = [("size_of", wintypes.ULONG), ("type", wintypes.ULONG), ("reserved", ctypes.c_ulonglong * 2), ("index", wintypes.ULONG),
                ("size", wintypes.ULONG), ("module", ctypes.c_ulonglong), ("flags", wintypes.ULONG), ("value", ctypes.c_ulonglong),
                ("address", ctypes.c_ulonglong), ("register", wintypes.ULONG), ("scope", wintypes.ULONG), ("tag", wintypes.ULONG),
                ("length", wintypes.ULONG), ("longest", wintypes.ULONG), ("name", ctypes.c_char * (NAME + 100))]


def named(exe: Path, session: int, base: int):
    """What gives the name of the function at an address."""
    dbghelp = ctypes.WinDLL("dbghelp")
    dbghelp.SymInitialize.argtypes = [ctypes.c_void_p, ctypes.c_char_p, wintypes.BOOL]
    dbghelp.SymLoadModuleEx.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_char_p, ctypes.c_char_p, ctypes.c_ulonglong,
                                        wintypes.DWORD, ctypes.c_void_p, wintypes.DWORD]
    dbghelp.SymLoadModuleEx.restype = ctypes.c_ulonglong
    dbghelp.SymFromAddr.argtypes = [ctypes.c_void_p, ctypes.c_ulonglong, ctypes.c_void_p, ctypes.POINTER(Symbol)]
    dbghelp.SymInitialize(session, str(exe.parent).encode(), False)
    if not dbghelp.SymLoadModuleEx(session, None, str(exe).encode(), None, base, 0, None, 0):
        sys.exit(f"no names for {exe}: its .pdb has to be beside it")

    def name(at: int) -> str:
        symbol = Symbol(size_of=88, longest=NAME)
        if not dbghelp.SymFromAddr(session, base + at, None, ctypes.byref(symbol)):
            return hex(at)
        return re.sub(r"::h[0-9a-f]{16}$", "", symbol.name.decode(errors="replace"))
    return name


def frame(data: bytes, at: int) -> int:
    """The bytes of stack that the unwind codes there give back."""
    codes, nth, size = data[at + 2], 0, 0
    while nth < codes:
        here = at + 4 + 2 * nth
        op, info = data[here + 1] & 15, data[here + 1] >> 4
        if op == 0:  # a register pushed
            size, nth = size + 8, nth + 1
        elif op == 1 and info == 0:  # a large frame, in eights
            size, nth = size + 8 * struct.unpack_from("<H", data, here + 2)[0], nth + 2
        elif op == 1:  # and one larger still
            size, nth = size + struct.unpack_from("<I", data, here + 2)[0], nth + 3
        elif op == 2:  # a small one
            size, nth = size + 8 * info + 8, nth + 1
        else:  # registers saved into it
            nth += {4: 2, 8: 2, 5: 3, 9: 3}.get(op, 1)
    return size


def frames(exe: Path, session: int) -> dict[str, int]:
    data = exe.read_bytes()
    header = struct.unpack_from("<I", data, 60)[0]
    sections, optional = struct.unpack_from("<H", data, header + 6)[0], struct.unpack_from("<H", data, header + 20)[0]
    base = struct.unpack_from("<Q", data, header + 48)[0]
    table, length = struct.unpack_from("<II", data, header + 24 + 112 + 8 * 3)
    parts = [struct.unpack_from("<8sIIII", data, header + 24 + optional + 40 * nth) for nth in range(sections)]

    def offset(at: int) -> int:
        return next(at - start + raw for _, size, start, held, raw in parts if start <= at < start + max(size, held))

    name, found = named(exe, session, base), {}
    for entry in range(offset(table), offset(table) + length, 12):
        start, _, unwind = struct.unpack_from("<III", data, entry)
        unwind = offset(unwind)
        if not data[unwind] >> 3 & 4:  # not the rest of another function
            of = name(start)
            found[of] = max(found.get(of, 0), frame(data, unwind))
    return found


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("before", type=Path)
    parser.add_argument("after", type=Path)
    parser.add_argument("--top", type=int, default=20)
    parser.add_argument("--over", type=int, default=600)
    asked = parser.parse_args()
    exes = [path / PROGRAM if path.is_dir() else path for path in (asked.before, asked.after)]
    before, after = (frames(exe.resolve(), session) for session, exe in enumerate(exes, 1))
    sizes = {of: (before.get(of, 0), after.get(of, 0)) for of in before.keys() | after.keys() if "phrololab" in of}
    moved = [(of, a, b) for of, (a, b) in sizes.items() if a != b and max(a, b) >= asked.over]
    moved.sort(key=lambda of: (-abs(of[2] - of[1]), of[0]))
    for of, a, b in moved[:asked.top]:
        print(f"{a:7d} {b:7d} {'*' if (a >= PAGE) != (b >= PAGE) else ' '} {of[:140]}")
    print(f"{len(moved)} functions have another frame" + (f", {len(moved) - asked.top} more: --top" if len(moved) > asked.top else ""))


if __name__ == "__main__":
    main()
