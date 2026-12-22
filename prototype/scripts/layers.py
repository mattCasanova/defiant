#!/usr/bin/env python3
"""Enforce Defiant's crate layer order and third-party dependency ownership.

Reads `cargo metadata --format-version 1 --no-deps` and fails, naming each
offending arrow, when:
1. A workspace crate depends on a workspace crate not above it in LAYERS.
2. A crate names an outside crate it does not own (OUTSIDE_OWNERS).
3. An outside crate is not listed in OUTSIDE_OWNERS at all.
4. A test-only crate (TEST_CRATES) is a normal or build dependency anywhere.
5. A workspace crate is missing from LAYERS (or TEST_CRATES).

Normal, build, and target-specific dependencies follow rules 1-4; dev-dependencies
follow rules 2-3 and may also name TEST_CRATES (or workspace crates above).
"""

from __future__ import annotations

import json
import subprocess
import sys
from typing import Any

# Ordered top-to-bottom: a crate may name only workspace crates earlier in this list.
LAYERS: tuple[str, ...] = (
    "defiant-random",
    "defiant-math",
    "defiant-log",
    "defiant-texture",
    "defiant-fetch",
    "defiant-storage",
    "defiant-router",
    "defiant-scheduler",
    "defiant-behavior",
    "defiant-input",
    "defiant-camera",
    "defiant-entity",
    "defiant-ballistics",
    "defiant-mirror",
    "defiant-content",
    "defiant-collision",
    "defiant-gpu",
    "defiant-text",
    "defiant-renderer",
    "defiant-shaders",
    "defiant-text-shader",
    "defiant-particles",
    "defiant-lighting",
    "defiant-ui",
    "defiant-ui-render",
    "defiant-scenes",
    "defiant-engine",
    "defiant-web",
    "defiant",
    "demo-ripple",
    "demo",
)

TEST_CRATES: frozenset[str] = frozenset({"defiant-testgpu", "defiant-testlog"})

# Outside crate -> allowed owning workspace crates (None = any crate may name it).
OUTSIDE_OWNERS: dict[str, frozenset[str] | None] = {
    "log": None,
    "wgpu": frozenset({"defiant-gpu"}),
    "pollster": frozenset({"defiant-testgpu"}),
    # web-sys is owned by defiant-web; defiant-gpu names it (wasm32 only) solely
    # for the sealed IntoCanvas impl so no web-sys type appears in defiant-gpu's API (Q3).
    "web-sys": frozenset({"defiant-web", "defiant-gpu"}),
    "wasm-bindgen": frozenset({"defiant-web"}),
    "wasm-bindgen-futures": frozenset({"defiant-web"}),
    "js-sys": frozenset({"defiant-web"}),
    "glam": frozenset({"defiant-math"}),
}


def check_metadata(metadata: dict[str, Any]) -> list[str]:
    """Return a list of violation descriptions; empty means clean."""
    errors: list[str] = []
    rank = {name: idx for idx, name in enumerate(LAYERS)}
    workspace_ids = set(metadata.get("workspace_members", []))
    packages = [p for p in metadata.get("packages", []) if p.get("id") in workspace_ids]
    workspace_names = {p["name"] for p in packages}

    for pkg in sorted(packages, key=lambda p: p["name"]):
        src = pkg["name"]
        if src not in rank and src not in TEST_CRATES:
            errors.append(f"workspace crate {src!r} is missing from LAYERS")
            continue

        for dep in pkg.get("dependencies", []):
            dst = dep["name"]
            kind = dep.get("kind")  # None (normal), "dev", or "build"
            is_dev = kind == "dev"

            if dst in TEST_CRATES:
                if not is_dev:
                    errors.append(f"{src} -> {dst}: test crate used as {kind or 'normal'} dependency")
                elif src in TEST_CRATES:
                    errors.append(f"{src} -> {dst}: test crate may not depend on another test crate")
                continue

            if dst in workspace_names:
                if src in TEST_CRATES:
                    errors.append(f"{src} -> {dst}: test crate may not depend on workspace crate")
                    continue
                if dst not in rank:
                    continue  # already reported as missing from LAYERS
                if not is_dev and rank[dst] >= rank[src]:
                    errors.append(
                        f"{src} -> {dst}: layer violation ({dst} is not above {src})"
                    )
                continue

            # Outside crate
            if dst not in OUTSIDE_OWNERS:
                errors.append(f"{src} -> {dst}: outside crate has no owner in OUTSIDE_OWNERS")
                continue
            owners = OUTSIDE_OWNERS[dst]
            if owners is not None and src not in owners:
                allowed = ", ".join(sorted(owners))
                errors.append(
                    f"{src} -> {dst}: outside crate owned by [{allowed}], not {src}"
                )

    return errors


def main() -> int:
    proc = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--no-deps"],
        check=False,
        capture_output=True,
        text=True,
    )
    if proc.returncode != 0:
        sys.stderr.write(proc.stderr)
        return proc.returncode
    metadata = json.loads(proc.stdout)
    violations = check_metadata(metadata)
    if violations:
        for line in violations:
            print(f"layer error: {line}", file=sys.stderr)
        return 1
    print("layers: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
