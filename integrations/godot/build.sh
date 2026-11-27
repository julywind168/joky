#!/usr/bin/env bash
set -euo pipefail
adapter_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
case "$(uname -s)" in
    Darwin) library=libjoky_godot.dylib ;;
    Linux) library=libjoky_godot.so ;;
    *) echo 'Use Cargo and copy the platform library to demo/bin on this platform.' >&2; exit 1 ;;
esac
# Read the artifact from this build so custom Cargo output directories work too.
artifact=$(cargo build --locked --manifest-path "$adapter_dir/Cargo.toml" --message-format=json-render-diagnostics |
    python3 -c '
import json, sys
from pathlib import Path
library = sys.argv[1]
for line in sys.stdin:
    message = json.loads(line)
    if message.get("reason") == "compiler-artifact" and message["target"]["name"] == "joky_godot":
        for filename in message["filenames"]:
            if Path(filename).name == library:
                print(filename)
' "$library")
if [[ ! -f "$artifact" ]]; then
    echo "Cargo did not produce $library for this platform." >&2
    exit 1
fi
mkdir -p "$adapter_dir/demo/bin"
cp "$artifact" "$adapter_dir/demo/bin/$library"
