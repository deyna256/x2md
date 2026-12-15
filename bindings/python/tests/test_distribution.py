from importlib.metadata import distribution
from unittest import TestCase


class DistributionTests(TestCase):
    def test_wheel_carries_bindings_types_and_notices(self):
        package = distribution("x2md")
        files = {str(path): path for path in package.files or ()}
        notices = (
            "licenses/MIT.txt",
            "licenses/Apache-2.0.txt",
            "licenses/python.txt",
            "licenses/third-party.txt",
        )
        self.assertCountEqual(package.metadata.get_all("License-File", []), notices)
        for name in notices:
            (path,) = (f for key, f in files.items() if key.endswith(".dist-info/licenses/" + name))
            self.assertTrue(path.read_text(encoding="utf-8").strip())
        self.assertIn("x2md/_native.pyi", files)
        self.assertIn("x2md/py.typed", files)
        self.assertNotIn("License-Expression", package.metadata)
