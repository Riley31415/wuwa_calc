"""Private copies of the repo to work in, outside it, each named for its task.

    python tools/copies.py make <task> [commit]     # a copy at that commit (default: the last), and where it is
    python tools/copies.py make <task> --tree       # and with what the tree has uncommitted, new files too
    python tools/copies.py make <task> --patch a.patch b.patch   # and with these on it
    python tools/copies.py make <task> --all        # with assets/ too, which only the site needs
    python tools/copies.py list                     # each copy, how old it is, its commit and how many files it changed
    python tools/copies.py remove <task> ...        # ends its run, deletes it and all the tools made for it

A copy is a git clone that borrows this repo's objects, in %TEMP%/phrololab_copies: `git diff` there is the patch to bring
back, `git show HEAD:<path>` works, and it has no remote to push to. It has no build of its own to wait for: from inside it,
`tools/measure.py run --teams <whose> --states <which>` and `test` build in one of the few warm folders that all copies share, so several measure at once.
A `cargo` by hand compiles all of it anew."""
import argparse
import os
import shutil
import stat
import subprocess
import sys
import tempfile
import time
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
COPIES = Path(tempfile.gettempdir()) / "phrololab_copies"
MADE = ("solves", "count", "measure", "generated")
WITHOUT_ASSETS = ("engine", "data", "tools", "docs", "web", ".claude", ".github", ".vscode")


def git(where: Path, *args: str, **more) -> str:
    done = subprocess.run(["git", "-C", str(where), *args], stdout=subprocess.PIPE, stderr=subprocess.PIPE, encoding="utf-8", errors="surrogateescape", **more)
    if done.returncode:
        sys.exit(f"git {args[0]}: {done.stderr.strip()[-2000:]}")
    return done.stdout


def place(task: str) -> Path:
    if not task.replace("-", "").replace("_", "").isalnum():
        sys.exit(f"{task}: letters, digits, - and _ alone")
    return COPIES / task


def make(task: str, commit: str, tree: bool, patches: list[Path], everything: bool) -> None:
    copy = place(task)
    if copy.exists():
        sys.exit(f"{copy} is there already")
    start, patches = time.time(), [patch.resolve() for patch in patches]
    commit = git(ROOT, "rev-parse", "--verify", f"{commit}^{{commit}}").strip()
    COPIES.mkdir(exist_ok=True)
    try:
        git(ROOT, "clone", "-q", "--shared", "--no-checkout", str(ROOT), str(copy))
        if not everything:
            git(copy, "sparse-checkout", "init", "--cone")
            git(copy, "sparse-checkout", "set", *WITHOUT_ASSETS)
        git(copy, "checkout", "-q", "--detach", commit)
        git(copy, "remote", "remove", "origin")
        if tree:
            changed = subprocess.run(["git", "-C", str(ROOT), "diff", "--binary", commit], stdout=subprocess.PIPE, check=True).stdout
            if changed:
                subprocess.run(["git", "-C", str(copy), "apply", "--whitespace=nowarn"], input=changed, check=True)
            for name in filter(None, git(ROOT, "ls-files", "-z", "--others", "--exclude-standard").split("\0")):
                (copy / name).parent.mkdir(parents=True, exist_ok=True)
                shutil.copy(ROOT / name, copy / name)
        for patch in patches:
            git(copy, "apply", "--whitespace=nowarn", str(patch))
    except BaseException:
        gone(copy)
        raise
    print(f"{copy} at {commit[:7]}, {time.time() - start:.1f} s")


def gone(folder: Path) -> bool:
    def writable(function, path, _) -> None:
        # git writes its objects read-only, which Windows does not delete
        if not isinstance(_, FileNotFoundError):
            os.chmod(path, stat.S_IWRITE)
            function(path)

    for _ in range(6):
        try:
            shutil.rmtree(folder, onexc=writable)
        except OSError:
            time.sleep(0.5)
        if not folder.exists():
            return True
    return False


def scratch(copy: Path) -> list[Path]:
    name = f"{copy.name}_{zlib.crc32(str(copy.resolve()).encode()):08x}"
    return [folder for tool in MADE if (folder := COPIES.parent / f"phrololab_{tool}" / name).exists()]


def remove(task: str) -> bool:
    copy = place(task)
    if not copy.exists():
        print(f"{task}: no such copy")
        return False
    if (copy / "tools" / "measure.py").is_file():
        subprocess.run([sys.executable, "-X", "utf8", str(copy / "tools" / "measure.py"), "stop"], stdout=subprocess.DEVNULL)
    # the copy last: where the others are is known by its name
    left = [folder for folder in (*scratch(copy), copy) if not gone(folder)]
    print(f"{task}: " + (f"something still uses {', '.join(map(str, left))}" if left else "deleted"))
    return not left


def listed() -> None:
    for copy in sorted(git.parent for git in COPIES.glob("*/.git")):
        changed = len(git(copy, "status", "--porcelain").splitlines())
        print(f"{copy}  {(time.time() - copy.stat().st_ctime) / 3600:.1f} h, at {git(copy, 'rev-parse', '--short', 'HEAD').strip()}, {changed} files changed")


def main() -> None:
    sys.stdout.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("command", choices=("make", "list", "remove"))
    parser.add_argument("task", nargs="*")
    parser.add_argument("--tree", action="store_true")
    parser.add_argument("--patch", type=Path, nargs="+", default=[])
    parser.add_argument("--all", action="store_true")
    args = parser.parse_intermixed_args()
    if args.command == "list":
        listed()
    elif not args.task or args.command == "make" and len(args.task) > 2:
        parser.error("name the task")
    elif args.command == "make":
        make(args.task[0], (args.task[1:] or ["HEAD"])[0], args.tree, args.patch, args.all)
    else:
        sys.exit(not all([remove(task) for task in args.task]))


if __name__ == "__main__":
    main()
