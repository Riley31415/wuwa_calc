import sys

from look import game

LINES, CHARS, WIDTH, FOLD = 150, 12000, 600, 240


class Page:
    def __init__(self, everything=False, wide=False, shipped=False):
        self.everything, self.wide, self.shipped = everything, wide, shipped
        self.lines, self.narrow = [], "name fewer ids or a narrower regex"

    def add(self, *lines):
        for line in lines:
            line = str(line).rstrip()
            if not self.shipped and "." in line:
                line = game.names().text(line)
            if not self.wide and len(line) > WIDTH:
                line = f"{line[:WIDTH]}... (+{len(line) - WIDTH}, --wide)"
            self.lines.append(line)

    def row(self, head, parts):
        line = head
        for part in (p for p in parts if p):
            if len(line) + len(part) > FOLD and line != head:
                self.add(line)
                line = "   "
            line += (" " if line in (head, "   ") else " | ") + part
        self.add(line)

    def show(self):
        shown, size = [], 0
        for line in self.lines:
            if not self.everything and (len(shown) >= LINES or size + len(line) + 1 > CHARS):
                break
            shown.append(line)
            size += len(line) + 1
        if left := len(self.lines) - len(shown):
            shown.append(f"... {left} more of {len(self.lines)} lines: {self.narrow}, or --all")
        sys.stdout.write("\n".join(shown) + "\n")
