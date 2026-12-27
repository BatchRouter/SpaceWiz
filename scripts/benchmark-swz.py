#!/usr/bin/env python3
"""Compare swz and GNU du on a disposable directory tree."""

import argparse
from pathlib import Path
import shutil
import statistics
import subprocess
import tempfile
import time


def positive(value):
    count = int(value)
    if count < 1:
        raise argparse.ArgumentTypeError("must be greater than zero")
    return count


def executable(value):
    path = shutil.which(value)
    if path is None:
        raise argparse.ArgumentTypeError(f"executable not found: {value}")
    return str(Path(path).resolve())


def populate(tree, directories, files_per_directory):
    tree.mkdir()
    for index in range(directories):
        directory = tree / str(index)
        directory.mkdir()
        for file in range(files_per_directory):
            (directory / str(file)).write_bytes(b"x")


def measure(tools, flags, directory, repetitions):
    reports = [
        subprocess.check_output([binary, *flags, "tree"], cwd=directory)
        for binary in tools.values()
    ]
    if any(report != reports[0] for report in reports[1:]):
        raise SystemExit(f"{' '.join(flags)} totals differ: {dict(zip(tools, reports))}")
    print(f"{' '.join(flags)} equal totals: {reports[0].decode().strip()}", flush=True)

    for _ in range(2):
        for binary in tools.values():
            subprocess.run(
                [binary, *flags, "tree"], cwd=directory, stdout=subprocess.DEVNULL, check=True
            )

    samples = {label: [] for label in tools}
    for repeat in range(repetitions):
        labels = list(tools)
        if repeat % 2:
            labels.reverse()
        for label in labels:
            start = time.perf_counter_ns()
            subprocess.run(
                [tools[label], *flags, "tree"],
                cwd=directory,
                stdout=subprocess.DEVNULL,
                check=True,
            )
            samples[label].append((time.perf_counter_ns() - start) / 1e6)

    for label, times in samples.items():
        print(
            f"{label}: median {statistics.median(times):.2f} ms "
            f"(min {min(times):.2f}, max {max(times):.2f})",
            flush=True,
        )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--swz", required=True, type=executable, help="release binary to compare")
    parser.add_argument("--du", type=executable, default="du", help="GNU du executable")
    parser.add_argument("--baseline-swz", type=executable, help="optional previous release binary")
    parser.add_argument("--directories", type=positive, default=100)
    parser.add_argument("--files-per-directory", type=positive, default=500)
    parser.add_argument("--repetitions", type=positive, default=7)
    args = parser.parse_args()
    tools = {"GNU du": args.du}
    if args.baseline_swz:
        tools["baseline swz"] = args.baseline_swz
    tools["swz"] = args.swz
    count = args.directories * args.files_per_directory
    print(
        f"{count:,} one-byte files across {args.directories:,} subdirectories, "
        f"{args.repetitions} repetitions",
        flush=True,
    )
    with tempfile.TemporaryDirectory(prefix="swz-benchmark-") as directory:
        populate(Path(directory) / "tree", args.directories, args.files_per_directory)
        measure(tools, ["-sB1"], directory, args.repetitions)
        measure(tools, ["-sb"], directory, args.repetitions)


if __name__ == "__main__":
    main()
