import re
import sys

from look import game

LINES, CHARS, WIDTH, FOLD = 150, 12000, 600, 240
PREFIX = re.compile(r"角色\.(\w+Md\d+\.)?")


def depth(line):
    return len(line) - len(line.lstrip())


class Page:
    def __init__(self, everything=False, wide=False, shipped=False, short=False, width=WIDTH, most=LINES, grep="", drop=""):
        self.everything, self.shipped, self.short = everything, shipped, short
        self.width, self.most = None if wide else width, most
        self.grep, self.drop = (re.compile(of, re.I) if of else None for of in (grep, drop))
        self.lines, self.narrow = [], "name fewer ids or a narrower regex"

    def add(self, *lines):
        for line in lines:
            line = str(line).rstrip()
            if not self.shipped and "." in line:
                line = game.names().text(line)
            self.lines.append(PREFIX.sub("", line) if self.short else line)

    def row(self, head, parts):
        line = head
        for part in (p for p in parts if p):
            if len(line) + len(part) > FOLD and line != head:
                self.add(line)
                line = "   "
            line += (" " if line in (head, "   ") else " | ") + part
        self.add(line)

    def kept(self):
        """The lines that match, under those they stand under; of a line that matches and has none that do beneath it, all beneath it."""
        lines = [line for line in self.lines if not (self.drop and self.drop.search(line))]
        if not self.grep:
            return lines
        hits, out = {n for n, line in enumerate(lines) if self.grep.search(line)}, set()
        for n in hits:
            end = next((k for k in range(n + 1, len(lines)) if depth(lines[k]) <= depth(lines[n])), len(lines))
            beneath = range(n + 1, end)
            out.update([n], beneath if hits.isdisjoint(beneath) else [])
            at = depth(lines[n])
            for k in range(n - 1, -1, -1):
                if depth(lines[k]) < at:
                    out.add(k)
                    at = depth(lines[k])
        return [lines[n] for n in sorted(out)]

    def cut(self, line):
        return line if self.width is None or len(line) <= self.width else f"{line[:self.width]}... (+{len(line) - self.width}, --wide)"

    def show(self):
        shown, size, kept = [], 0, self.kept()
        for line in map(self.cut, kept):
            if not self.everything and (len(shown) >= self.most or size + len(line) + 1 > CHARS):
                break
            shown.append(line)
            size += len(line) + 1
        if left := len(kept) - len(shown):
            shown.append(f"... {left} more of {len(kept)} lines: {self.narrow}, or --all")
        if not kept:
            shown.append(f"none of the {len(self.lines)} lines is left by --grep and --drop")
        sys.stdout.write("\n".join(shown) + "\n")
