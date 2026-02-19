#!/usr/bin/env bash

set -euo pipefail

EXAMPLES_DIR="$(dirname "$0")/examples"

for dir in "$EXAMPLES_DIR"/*/; do
    subdir=$(basename "$dir")
    bad_file="$dir${subdir}_bad.sql"
    good_file="$dir${subdir}_good.sql"

    if [[ -f "$bad_file" && ! -f "$good_file" ]]; then
        cp "$bad_file" "$good_file"
        echo "Created: $good_file"
    fi
done
