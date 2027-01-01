#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
out=../../target/direct-256
mkdir -p "$out"
cc=x86_64-w64-mingw32-gcc
"$cc" -O2 -s -Wall -Wextra -Werror weather.c -o "$out/Watch-ACC-Weather.exe" -lws2_32
"$cc" -O2 -s -Wall -Wextra -Wno-cast-function-type -Werror console-test.c -o "$out/Test-Console.exe"
