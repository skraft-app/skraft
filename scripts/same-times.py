#!/usr/bin/env python3
"""Gives the files of a fresh worktree the modification times of main's, where they are the
same, so that Cargo takes the build cache cloned from main as fresh (scripts/new-worktree.sh):

    same-times.py <main> <worktree>

A file takes main's time when its bytes are main's; a folder (Cargo looks at those a build
script watches) when all it holds is, and main has nothing more in it. The rest keeps its
own time, newer than the cache: built again. So are the sources naming CARGO_MANIFEST_DIR,
whose build in main holds main's path.
"""

import filecmp
import os
import subprocess
import sys


def files(root, *options):
    out = subprocess.run(["git", "-C", root, "ls-files", "-z", *options], check=True, capture_output=True).stdout
    return {os.fsdecode(f) for f in out.split(b"\0") if f}


def parents(path):
    while path := os.path.dirname(path):
        yield path


def main(source, dest):
    ours = files(dest)
    # Main's files not tracked count too: its build may have read them.
    theirs = files(source, "--cached", "--others", "--exclude-standard")
    differing = theirs - ours
    same = []
    for f in ours:
        a, b = os.path.join(source, f), os.path.join(dest, f)
        if os.path.islink(b) or not os.path.isfile(b):
            continue
        if not os.path.isfile(a) or not filecmp.cmp(a, b, shallow=False):
            differing.add(f)
        elif f.endswith(".rs") and b"CARGO_MANIFEST_DIR" in open(b, "rb").read():
            os.utime(b)
        else:
            same.append(f)
    changed = {d for f in differing for d in parents(f)}
    folders = {d for f in ours for d in parents(f)} - changed
    for path in [*same, *folders]:
        s = os.stat(os.path.join(source, path))
        os.utime(os.path.join(dest, path), ns=(s.st_atime_ns, s.st_mtime_ns))
    print(f"{len(same)} files as in main, {len(differing)} not")


main(*sys.argv[1:])
