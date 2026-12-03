#!/bin/sh
# Lite scanner for SK086-R01, SK086-R03 and SK086-R06.
# Prints file:line: RULE message. Exit 0 without findings, 1 with findings, 2 on a usage error.
if [ "$#" -ne 1 ]; then
  echo "usage: scan.sh <file.sol|dir>" >&2
  exit 2
fi
target=$1
if [ ! -e "$target" ]; then
  echo "error: path not found" >&2
  exit 2
fi
here=$(dirname "$0")
out=$(find "$target" -type f -name '*.sol' | sort | while IFS= read -r file; do
  awk -v file="$file" -f "$here/scan.awk" "$file" | sort -t: -k2,2n
done)
if [ -n "$out" ]; then
  printf '%s\n' "$out"
  exit 1
fi
exit 0
