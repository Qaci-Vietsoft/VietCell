"""Verify the portable release archives, then produce/check their external manifest."""
import argparse
import hashlib
import io
import json
from pathlib import Path, PurePosixPath
import zipfile

from release_policy import PLATFORMS, archive_name, manifest_name


def digest(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


def binary_names(platform):
    suffix = ".exe" if platform.startswith("windows-") else ""
    return {"vietcell" + suffix, "vietcell-cli" + suffix}


def verify_platform(directory, tag, revision, platform):
    """Check one platform's archive against its checksum, source, profile, demo and notices."""
    name = archive_name(tag, platform)
    archive = directory / name
    checksum = (directory / (name + ".sha256")).read_text(encoding="utf-8-sig").strip()
    archive_hash = digest(archive)
    if checksum != f"{archive_hash}  {name}":
        raise ValueError("Release ZIP checksum or filename does not match: " + name)
    if not 0 < archive.stat().st_size <= 256 * 1024**2:
        raise ValueError("Unexpected release archive size: " + name)
    with zipfile.ZipFile(archive) as package:
        entries = package.infolist()
        if (len(entries) > 1000 or len({entry.filename for entry in entries}) != len(entries)
                or sum(entry.file_size for entry in entries) > 1024**3):
            raise ValueError("Unexpected or duplicate archive members.")
        for entry in entries:
            path = PurePosixPath(entry.filename)
            if ("\\" in entry.filename or path.is_absolute() or ".." in path.parts
                    or not path.parts or path.parts[0] != "VietCell"
                    or ((entry.external_attr >> 16) & 0o170000) == 0o120000):
                raise ValueError("Unsafe archive member.")
        if package.testzip() is not None:
            raise ValueError("Release ZIP is corrupt: " + name)
        info = json.loads(package.read("VietCell/BUILD-INFO.json"))
        if (info.get("commit") != revision or info.get("version") != tag
                or info.get("channel") != "release" or info.get("platform") != platform
                or info.get("build_profile") != "release"
                or info.get("dirty_worktree") is not False or info.get("mvp_complete") is not False
                or info.get("demo_cli_scenario_passed") is not True):
            raise ValueError("Release BUILD-INFO does not match the verified source/profile/platform/demo.")
        binaries = info.get("binaries", {})
        if set(binaries) != binary_names(platform):
            raise ValueError("Both desktop and CLI binaries are required for " + platform)
        for binary, expected in binaries.items():
            member = "VietCell/" + binary
            if hashlib.sha256(package.read(member)).hexdigest() != expected:
                raise ValueError("Binary checksum mismatch: " + binary)
            # A Unix binary without its executable bit cannot be started after extraction.
            if not platform.startswith("windows-") and not (package.getinfo(member).external_attr >> 16) & 0o111:
                raise ValueError("Binary is not executable in the archive: " + binary)
        for required in ("ATTRIBUTION.md", "Cargo.lock", "licences.toml", "README.md",
                         "demo-progress.md", "third_party/be-vietnam-pro/OFL.txt"):
            if not package.read("VietCell/" + required):
                raise ValueError("Missing release notices or documentation.")
        with zipfile.ZipFile(io.BytesIO(package.read("VietCell/Demo.xlsx"))) as workbook:
            workbook.getinfo("[Content_Types].xml")
            workbook.getinfo("xl/workbook.xml")
    return {"platform": platform, "archive": name, "archive_sha256": archive_hash,
            "archive_bytes": archive.stat().st_size, "binaries": binaries}


def verify(directory, tag, revision, ci_run_id):
    """Every default platform must verify before a manifest exists for the release."""
    packages = [verify_platform(directory, tag, revision, platform) for platform in PLATFORMS]
    return {"schema_version": 2, "tag": tag, "version": tag[1:], "source_revision": revision,
            "ci_run_id": int(ci_run_id), "build_profile": "release", "packages": packages,
            "demo_cli_scenario_passed": True, "mvp_complete": False}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--directory", type=Path, required=True)
    parser.add_argument("--tag", required=True)
    parser.add_argument("--revision", required=True)
    parser.add_argument("--ci-run-id", type=int)
    parser.add_argument("--platform", choices=PLATFORMS,
                        help="verify only this platform's archive, without writing a manifest")
    parser.add_argument("--check-manifest", action="store_true")
    args = parser.parse_args()
    if args.platform:
        print(json.dumps(verify_platform(args.directory, args.tag, args.revision, args.platform), indent=2))
        return
    path = args.directory / manifest_name(args.tag)
    if args.check_manifest:
        expected = json.loads(path.read_text(encoding="utf-8"))
        manifest = verify(args.directory, args.tag, args.revision, expected["ci_run_id"])
        if expected != manifest:
            raise SystemExit("Release manifest differs from the verified artifact.")
    else:
        if not args.ci_run_id or args.ci_run_id < 1:
            parser.error("--ci-run-id is required when creating a manifest")
        manifest = verify(args.directory, args.tag, args.revision, args.ci_run_id)
        path.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(manifest, indent=2))


if __name__ == "__main__":
    main()
