"""Unit tests for scripts/layers.py."""

from __future__ import annotations

import unittest
from typing import Any

import layers


def _meta(specs: dict[str, list[tuple[str, str | None]]]) -> dict[str, Any]:
    packages = []
    members = []
    for name, deps in specs.items():
        pkg_id = f"{name} 0.1.0"
        members.append(pkg_id)
        packages.append(
            {
                "id": pkg_id,
                "name": name,
                "dependencies": [{"name": d, "kind": k} for d, k in deps],
            }
        )
    return {"workspace_members": members, "packages": packages}


class LayerCheckTests(unittest.TestCase):
    def test_allowed_arrow_passes(self) -> None:
        meta = _meta(
            {
                "defiant-math": [],
                "defiant-gpu": [("defiant-math", None), ("wgpu", None), ("log", None)],
            }
        )
        self.assertEqual(layers.check_metadata(meta), [])

    def test_arrow_to_lower_crate_fails(self) -> None:
        meta = _meta(
            {
                "defiant-math": [("defiant-gpu", None)],
                "defiant-gpu": [],
            }
        )
        errs = layers.check_metadata(meta)
        self.assertTrue(any("defiant-math -> defiant-gpu" in e for e in errs), errs)

    def test_wgpu_named_by_non_owner_fails(self) -> None:
        meta = _meta({"defiant-web": [("wgpu", None)]})
        errs = layers.check_metadata(meta)
        self.assertTrue(any("defiant-web -> wgpu" in e for e in errs), errs)

    def test_unknown_outside_crate_fails(self) -> None:
        meta = _meta({"defiant-math": [("some-random-crate", None)]})
        errs = layers.check_metadata(meta)
        self.assertTrue(any("some-random-crate" in e for e in errs), errs)

    def test_test_crate_as_normal_dependency_fails(self) -> None:
        meta = _meta(
            {
                "defiant-testgpu": [],
                "defiant-gpu": [("defiant-testgpu", None)],
            }
        )
        errs = layers.check_metadata(meta)
        self.assertTrue(any("defiant-gpu -> defiant-testgpu" in e for e in errs), errs)

    def test_test_crate_depending_on_test_crate_fails(self) -> None:
        meta = _meta(
            {
                "defiant-testgpu": [("defiant-testlog", "dev")],
                "defiant-testlog": [],
            }
        )
        errs = layers.check_metadata(meta)
        self.assertTrue(any("defiant-testgpu -> defiant-testlog" in e for e in errs), errs)

    def test_unknown_workspace_crate_fails(self) -> None:
        meta = _meta({"defiant-mystery": []})
        errs = layers.check_metadata(meta)
        self.assertTrue(any("defiant-mystery" in e for e in errs), errs)


if __name__ == "__main__":
    unittest.main()
