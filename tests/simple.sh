#!/bin/bash

cargo run -- searchstring tests/fixtures/example-filename.txt > tests/fixtures/simple.actual

diff tests/fixtures/simple.actual tests/fixtures/simple.expected

rm tests/fixtures/simple.actual
