import hashlib
import io
import json
import tarfile
import tempfile
import unittest
import urllib.error
import zipfile
from email.message import Message
from pathlib import Path
from unittest.mock import patch

from release import artifacts, published_files, remove_published


class ReleaseTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.directory = Path(temporary.name)
        self.distributions()

    def distributions(self, rust_version="0.1.4", python_version="0.1.4"):
        prefix = f"x2md-{python_version}"
        with tarfile.open(self.directory / f"{prefix}.tar.gz", "w:gz") as archive:
            for name, text in {
                "Cargo.toml": f'[workspace.package]\nversion = "{rust_version}"\n',
                "PKG-INFO": f"Name: x2md\nVersion: {python_version}\n",
            }.items():
                data = text.encode()
                item = tarfile.TarInfo(f"{prefix}/{name}")
                item.size = len(data)
                archive.addfile(item, io.BytesIO(data))
        for platform in ["manylinux_2_28_x86_64", "win_amd64", "macosx_11_0_arm64"]:
            with zipfile.ZipFile(
                self.directory / f"{prefix}-cp310-abi3-{platform}.whl", "w"
            ) as archive:
                archive.writestr(
                    f"{prefix}.dist-info/METADATA", f"Name: x2md\nVersion: {python_version}\n"
                )

    def uploaded(self, paths):
        return [
            {
                "filename": path.name,
                "digests": {"sha256": hashlib.sha256(path.read_bytes()).hexdigest()},
            }
            for path in paths
        ]

    def test_absent_release_keeps_every_file(self):
        version, files = artifacts(self.directory, "0.1.4")
        self.assertEqual(version, "0.1.4")
        self.assertTrue(remove_published(files, []))
        self.assertTrue(all(path.exists() for path in files.values()))

    def test_partial_release_keeps_only_missing_files(self):
        _, files = artifacts(self.directory, "0.1.4")
        uploaded = list(files.values())[:2]
        self.assertTrue(remove_published(files, self.uploaded(uploaded)))
        self.assertEqual(set(self.directory.iterdir()), set(files.values()) - set(uploaded))

    def test_complete_matching_release_needs_no_upload(self):
        _, files = artifacts(self.directory, "0.1.4")
        self.assertFalse(remove_published(files, self.uploaded(files.values())))
        self.assertEqual(list(self.directory.iterdir()), [])

    def test_conflict_does_not_remove_any_file(self):
        _, files = artifacts(self.directory, "0.1.4")
        uploaded = self.uploaded(files.values())
        uploaded[-1]["digests"]["sha256"] = "different"
        with self.assertRaisesRegex(ValueError, "differs"):
            remove_published(files, uploaded)
        self.assertTrue(all(path.exists() for path in files.values()))

    def test_unexpected_published_file_is_rejected(self):
        _, files = artifacts(self.directory, "0.1.4")
        with self.assertRaisesRegex(ValueError, "differs"):
            remove_published(files, [{"filename": "unexpected", "digests": {"sha256": "unused"}}])

    def test_missing_platform_and_wrong_versions_are_rejected(self):
        with self.assertRaisesRegex(ValueError, "Rust release version"):
            artifacts(self.directory, "0.1.5")
        wheel = next(self.directory.glob("*.whl"))
        with zipfile.ZipFile(wheel, "w") as archive:
            archive.writestr("x2md.dist-info/METADATA", "Name: x2md\nVersion: 0.1.5\n")
        with self.assertRaisesRegex(ValueError, "source distribution"):
            artifacts(self.directory, "0.1.4")
        wheel.unlink()
        with self.assertRaisesRegex(ValueError, "three platform wheels"):
            artifacts(self.directory, "0.1.4")

    def test_prerelease_uses_the_built_python_version(self):
        for path in self.directory.iterdir():
            path.unlink()
        self.distributions("0.1.4-rc.1", "0.1.4rc1")
        self.assertEqual(artifacts(self.directory, "0.1.4-rc.1")[0], "0.1.4rc1")

    def test_consistent_python_metadata_with_a_different_version_is_rejected(self):
        for path in self.directory.iterdir():
            path.unlink()
        self.distributions("0.1.4", "0.9.9")
        with self.assertRaisesRegex(ValueError, "Python metadata"):
            artifacts(self.directory, "0.1.4")

    def test_registry_errors_are_not_treated_as_an_absent_version(self):
        with patch(
            "urllib.request.urlopen",
            side_effect=urllib.error.HTTPError("url", 404, "", Message(), None),
        ):
            self.assertEqual(published_files("0.1.4"), [])
        with (
            patch(
                "urllib.request.urlopen",
                side_effect=urllib.error.HTTPError("url", 503, "", Message(), None),
            ),
            self.assertRaises(urllib.error.HTTPError),
        ):
            published_files("0.1.4")
        response = io.BytesIO(json.dumps({"urls": [{"filename": "file"}]}).encode())
        with patch("urllib.request.urlopen", return_value=response):
            self.assertEqual(published_files("0.1.4"), [{"filename": "file"}])
