#!/bin/bash
# build + touch: el bind mount de Windows trunca el mtime del .so al segundo (ver notas de la POC).
set -o pipefail
rust-anything build "$1" 2>&1 | tail -3 && touch "$1"/ruby/*.so
