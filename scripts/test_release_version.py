import unittest

from release_version import release_version


class ReleaseVersionTests(unittest.TestCase):
    def test_first_release_ignores_legacy_build_tags(self):
        self.assertEqual(release_version([("build-abc", "abc")], "def"), "0.1.0")

    def test_increments_release_component_numerically(self):
        releases = [("0.9.0", "a"), ("0.10.0", "b"), ("0.2.0", "c")]
        self.assertEqual(release_version(releases, "d"), "0.11.0")

    def test_reruns_reuse_the_same_revision(self):
        self.assertEqual(release_version([("0.1.0", "a"), ("0.2.0", "b")], "a"), "0.1.0")


if __name__ == "__main__":
    unittest.main()
