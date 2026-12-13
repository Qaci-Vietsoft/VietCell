"""Run the pinned MIT-licensed actionlint binary after verifying its release digest."""
import hashlib
import io
import os
from pathlib import Path
import platform
import subprocess
import tarfile
import urllib.request
import zipfile

VERSION = "1.7.12"
RELEASES = {
    "Linux": ("linux_amd64.tar.gz", "8aca8db96f1b94770f1b0d72b6dddcb1ebb8123cb3712530b08cc387b349a3d8"),
    "Windows": ("windows_amd64.zip", "6e7241b51e6817ea6a047693d8e6fed13b31819c9a0dd6c5a726e1592d22f6e9"),
}


def main():
    if platform.machine().lower() not in ("amd64", "x86_64"):
        raise RuntimeError("actionlint bootstrap supports x64 runners")
    archive, digest = RELEASES[platform.system()]
    root = Path(os.environ.get("RUNNER_TEMP", "plan")) / "vietcell-ci-tools"
    root.mkdir(parents=True, exist_ok=True)
    executable = root / ("actionlint.exe" if platform.system() == "Windows" else "actionlint")
    # Always verify the archive; a previously present executable is not trusted.
    url = f"https://github.com/rhysd/actionlint/releases/download/v{VERSION}/actionlint_{VERSION}_{archive}"
    with urllib.request.urlopen(url, timeout=60) as response:
        data = response.read(32 * 1024 * 1024 + 1)
    if len(data) > 32 * 1024 * 1024 or hashlib.sha256(data).hexdigest() != digest:
        raise RuntimeError("actionlint release digest mismatch")
    if archive.endswith(".zip"):
        with zipfile.ZipFile(io.BytesIO(data)) as package:
            binary = package.read("actionlint.exe")
    else:
        with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as package:
            member = package.getmember("actionlint")
            if not member.isfile():
                raise RuntimeError("actionlint archive does not contain a regular executable")
            binary = package.extractfile(member).read()
    executable.write_bytes(binary)
    executable.chmod(0o755)
    subprocess.run([str(executable.resolve()), "-color"], check=True)


if __name__ == "__main__":
    main()
