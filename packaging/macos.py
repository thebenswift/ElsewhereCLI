"""Build a signed macOS release archive without host-specific metadata."""

import gzip
import io
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tarfile
import tempfile


ARCHITECTURES = {"aarch64-apple-darwin": "arm64", "x86_64-apple-darwin": "x86_64"}


def main():
    target, dist = sys.argv[1:]
    arch = ARCHITECTURES[target]
    project = Path.cwd()
    home = Path.home()
    cargo_home = Path(os.environ.get("CARGO_HOME") or home / ".cargo").resolve()
    build_paths = {
        str(home): "/build/user",
        tempfile.gettempdir(): "/build/temp",
        str(project): "/build/elsewhere",
        str(cargo_home): "/build/cargo",
    }
    env = os.environ.copy()
    env["CARGO_ENCODED_RUSTFLAGS"] = "\x1f".join(
        f"--remap-path-prefix={path}={replacement}" for path, replacement in build_paths.items()
    )
    subprocess.run(
        ["cargo", "+stable", "build", "--locked", "--release", "--target", target,
         "--target-dir", "target"],
        check=True,
        env=env,
    )

    dist = Path(dist)
    dist.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as work:
        executable = Path(work) / "elsewhere"
        shutil.copyfile(project / "target" / target / "release" / "elsewhere", executable)
        executable.chmod(0o755)
        subprocess.run(["xcrun", "strip", "-x", executable], check=True)
        subprocess.run(
            ["codesign", "--force", "--sign", "-", "--timestamp=none",
             "--identifier", "elsewhere", executable],
            check=True,
        )
        actual_arch = subprocess.check_output(
            ["xcrun", "lipo", "-archs", executable], text=True
        ).strip()
        if actual_arch != arch:
            sys.exit(f"Expected {arch} executable, got {actual_arch!r}")
        subprocess.run(["codesign", "--verify", executable], check=True)
        if platform.machine() == arch:
            subprocess.run([executable, "--help"], check=True)

        contents = executable.read_bytes()
        private_prefixes = (b"/Users/", b"/Volumes/", b"/var/folders/", b"/home/")
        if any(prefix in contents for prefix in private_prefixes) or any(
            os.fsencode(path.rstrip("/") + "/") in contents for path in build_paths
        ):
            sys.exit("Release executable contains a local path")

        entry = tarfile.TarInfo("elsewhere")
        entry.mode = 0o755
        entry.size = len(contents)
        archive_path = dist / f"elsewhere-{target}.tar.gz"
        with archive_path.open("wb") as output:
            with gzip.GzipFile(filename="", fileobj=output, mode="wb", mtime=0) as compressed:
                with tarfile.open(fileobj=compressed, mode="w", format=tarfile.USTAR_FORMAT) as archive:
                    archive.addfile(entry, io.BytesIO(contents))


if __name__ == "__main__":
    main()
