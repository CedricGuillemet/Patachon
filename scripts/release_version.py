"""Choose a numbered release, reusing the tag when rerunning the same revision."""

import argparse
from pathlib import Path
import re


def release_version(releases, revision):
    versions = []
    for tag, target in releases:
        match = re.fullmatch(r"0\.([1-9]\d*)\.0", tag)
        if match:
            if target == revision:
                return tag
            versions.append(int(match[1]))
    return f"0.{max(versions, default=0) + 1}.0"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--releases", type=Path, required=True)
    parser.add_argument("--revision", required=True)
    args = parser.parse_args()
    rows = [line.split("\t", 1) for line in args.releases.read_text().splitlines() if line]
    print(release_version(rows, args.revision))
