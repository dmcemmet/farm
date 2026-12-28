#!/usr/bin/env bash
# What CHANGELOG.md says about a version: notes.sh VERSION
set -euo pipefail
awk -v v="## $1" '/^## /{on=($0==v); next} on && NF' "$(dirname "${BASH_SOURCE[0]}")/../CHANGELOG.md"
