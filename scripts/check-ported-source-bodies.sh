#!/bin/sh
exec python3 "$(dirname "$0")/check-ported-source-bodies.py" "$@"
