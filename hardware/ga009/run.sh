#!/bin/sh
set -eu
cd "$(dirname "$0")"
node verify.cjs generate
verilator --cc --exe --build --trace --top-module hotel -j 4 hotel.sv bench.cpp
./obj_dir/Vhotel > controls.json
node verify.cjs check
