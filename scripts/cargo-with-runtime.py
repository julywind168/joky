#!/usr/bin/env python3
"""Run a Joky cargo test or bench command with its matching static runtime."""
import json
import os
from pathlib import Path
import subprocess
import sys


def main(args):
    if not args or args[0] not in ("test", "bench"):
        sys.exit("Usage: scripts/cargo-with-runtime.py {test|bench} [Cargo arguments] [-- harness arguments]")
    build = args[:args.index("--")] if "--" in args else args.copy()
    # A library unit-test harness alone does not produce the linkable library.
    # Building the CLI alongside it makes Cargo emit the staticlib in this profile.
    if "--lib" in build or "--doc" in build:
        if "--doc" in build:
            build.remove("--doc")
        build.extend(["--bin", "joky"])
    if "--no-run" not in build:
        build.append("--no-run")
    result = subprocess.run(
        ["cargo", *build, "--message-format=json-render-diagnostics"], stdout=subprocess.PIPE,
    )
    if result.returncode:
        return result.returncode

    manifest = Path(__file__).resolve().parents[1] / "Cargo.toml"
    archives = set()
    for line in result.stdout.splitlines():
        artifact = json.loads(line)
        if (artifact["reason"] == "compiler-artifact"
                and Path(artifact["manifest_path"]) == manifest
                and "staticlib" in artifact["target"]["crate_types"]):
            archives.update(Path(name) for name in artifact["filenames"] if name.endswith(".a"))
    if len(archives) != 1:
        sys.exit(f"Expected one Joky static runtime in Cargo's build output, found {sorted(archives)}")
    archive = archives.pop()
    if not archive.is_file():
        sys.exit(f"Cargo reported a missing runtime archive: {archive}")
    os.environ["JOKY_RUNTIME"] = str(archive)
    os.execvp("cargo", ["cargo", *args])


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
