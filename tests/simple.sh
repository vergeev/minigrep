#!/bin/bash

cargo run -- searchstring example-filename.txt > tests/simple.actual

diff tests/simple.actual tests/simple.expected

rm tests/simple.actual
