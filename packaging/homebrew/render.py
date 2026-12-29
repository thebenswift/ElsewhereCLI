"""Render a tap formula from the exact archives attached to a GitHub release."""

import hashlib
import json
import os
from pathlib import Path
import re
from string import Template
import subprocess
import sys


def main():
    dist = Path(sys.argv[1])
    tag = os.environ["GITHUB_REF_NAME"]
    if not re.fullmatch(r"v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)", tag):
        sys.exit(f"Expected a release tag such as v0.1.0, got {tag!r}")

    metadata = subprocess.check_output(
        ["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"]
    )
    version = next(
        package["version"] for package in json.loads(metadata)["packages"]
        if package["name"] == "elsewhere"
    )
    if tag != f"v{version}":
        sys.exit(f"Release tag {tag} does not match Cargo.toml version {version}")

    homepage = f'{os.environ["GITHUB_SERVER_URL"]}/{os.environ["GITHUB_REPOSITORY"]}'
    values = {"homepage": homepage, "version": version}
    for key, target in (("arm", "aarch64-apple-darwin"), ("intel", "x86_64-apple-darwin")):
        archive = dist / f"elsewhere-{target}.tar.gz"
        try:
            checksum = hashlib.sha256(archive.read_bytes()).hexdigest()
        except FileNotFoundError:
            sys.exit(f"Missing release archive: {archive}")
        values[f"{key}_url"] = f"{homepage}/releases/download/{tag}/{archive.name}"
        values[f"{key}_sha256"] = checksum

    template = Path(__file__).with_name("elsewhere.rb.in").read_text(encoding="utf-8")
    (dist / "elsewhere.rb").write_text(Template(template).substitute(values), encoding="utf-8")


if __name__ == "__main__":
    main()
