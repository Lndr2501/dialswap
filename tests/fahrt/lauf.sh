#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"; t=$(mktemp -d); trap 'rm -rf "$t"' EXIT
cc -g -Wall -Wno-unused-result -fsanitize=address,undefined -D_GNU_SOURCE -I. -I../../firmware/auto-display/main test.c -lm -o "$t/t" && "$t/t"
