#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright © 2026 Aurélien Pierre
#
# Prepares a release: tools/release.sh 0.2.5 [--tag]
#
# Sioul's version lives in one place, [workspace.package] in Cargo.toml; every
# crate inherits it. This sets it there, lets Cargo rewrite the lock file's
# entries for Sioul's own crates (`cargo update --workspace` touches no
# dependency: never edit Cargo.lock by text, a dependency can share a number),
# checks that the lock still holds with --locked, and commits it. With --tag,
# the tag v0.2.5 is made too; pushing it (git push origin main v0.2.5) starts
# .github/workflows/release.yml, which takes its version from that tag.
set -euo pipefail
cd "$(dirname "$0")/.."
version=${1:-}
if ! [[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?$ ]]; then
    echo "Usage: tools/release.sh X.Y.Z[-pre] [--tag]" >&2
    exit 2
fi
if ! git diff --quiet || ! git diff --cached --quiet; then
    echo "Commit or stash your changes first: the release commit holds the version alone." >&2
    exit 1
fi
if git rev-parse -q --verify "refs/tags/v$version" > /dev/null; then
    echo "The tag v$version exists." >&2
    exit 1
fi
# Only the first `version =` line: [workspace.package]'s.
python3 - "$version" <<'PY'
import re, sys
text = open("Cargo.toml", encoding="utf-8").read()
text, n = re.subn(r'(?m)^(version = ")[^"]*(")', lambda m: m.group(1) + sys.argv[1] + m.group(2), text, count=1)
assert n == 1, "no version in Cargo.toml"
open("Cargo.toml", "w", encoding="utf-8").write(text)
PY
cargo update --workspace
cargo metadata --locked --format-version 1 > /dev/null
git --no-pager diff --stat
git commit -a -m "Release $version"
if [ "${2:-}" = "--tag" ]; then
    git tag -a "v$version" -m "Sioul $version"
    echo "Tagged v$version. Push with: git push origin HEAD v$version"
fi
