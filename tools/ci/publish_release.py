"""Deliver a verified artifact through a draft; never replace published release assets."""
import json
import os
from pathlib import Path
import subprocess
from urllib.parse import quote

from release_package import digest, verify
from release_policy import api, ci_evidence, manifest_name, marker, names, resolve, tag_revision


def command(arguments):
    subprocess.run(arguments, check=True, timeout=300)


def expected_assets(directory, tag):
    return {name: {"digest": "sha256:" + digest(directory / name), "size": (directory / name).stat().st_size}
            for name in names(tag)}


def check_assets(release, expected, require_all=False):
    assets = {asset["name"]: asset for asset in release.get("assets", [])}
    for name, metadata in expected.items():
        if name not in assets:
            if require_all:
                raise ValueError("Release asset missing: " + name)
            continue
        asset = assets[name]
        if asset.get("state") != "uploaded" or any(asset.get(key) != value for key, value in metadata.items()):
            raise ValueError("Existing release asset differs; refusing overwrite: " + name)
    return assets


def deliver(repository, directory, tag, revision, dry_run, request=api, run_command=command):
    plan = resolve(repository, tag, dry_run, request, candidate_revision=revision if dry_run else None)
    if plan["revision"] != revision:
        raise ValueError("The resolved tag/current main changed after the build.")
    manifest = json.loads((directory / manifest_name(tag)).read_text(encoding="utf-8"))
    if manifest != verify(directory, tag, revision, manifest["ci_run_id"]):
        raise ValueError("Manifest does not match the downloaded release package.")
    if not ci_evidence(repository, revision, manifest["ci_run_id"], request):
        raise ValueError("The artifact's recorded CI run does not validate its source commit.")
    expected = expected_assets(directory, tag)
    checksums = "".join(f"- `{package['archive']}`: `{package['archive_sha256']}`\n"
                        for package in manifest["packages"])
    body = (f"{marker(revision)}\n\nPortable Windows x64, macOS arm64 and Linux x64 builds "
            "using Cargo `release` profile.\n\n"
            f"Source: [`{revision}`](https://github.com/{repository}/commit/{revision})\n\n"
            f"Verified CI: https://github.com/{repository}/actions/runs/{manifest['ci_run_id']}\n\n"
            f"ZIP SHA-256:\n\n{checksums}\n"
            "MVP work is still in progress. See the included demo-progress.md for validated scope. "
            "This portable package does not include code signing, an installer or automatic updates.\n")
    (directory / "RELEASE-NOTES.md").write_text(body, encoding="utf-8")
    if dry_run:
        return {"dry_run": True, "tag": tag, "revision": revision, "assets": list(expected)}
    endpoint = f"repos/{repository}/releases/tags/{quote(tag, safe='')}"
    release = request(endpoint, missing=True)
    if release and marker(revision) not in (release.get("body") or ""):
        raise ValueError("This release was not created for this source by this workflow; refusing modification.")
    if release and not release.get("draft"):
        check_assets(release, expected, require_all=True)
        return {"dry_run": False, "already_published": True, "url": release["html_url"]}
    if tag_revision(repository, tag, request) != revision:
        raise ValueError("The tag moved before draft creation.")
    if release is None:
        release = request(f"repos/{repository}/releases", method="POST", data={
            "tag_name": tag, "target_commitish": revision, "name": "VietCell " + tag,
            "body": body, "draft": True, "prerelease": plan["prerelease"], "generate_release_notes": True})
    existing = check_assets(release, expected)
    for name in expected:
        if name not in existing:
            run_command(["gh", "release", "upload", tag, str(directory / name), "--repo", repository])
    release = request(f"repos/{repository}/releases/{release['id']}")
    check_assets(release, expected, require_all=True)
    # Check again after uploads: a moved/deleted tag must leave a draft, not publish.
    if tag_revision(repository, tag, request) != revision or not ci_evidence(repository, revision, manifest["ci_run_id"], request):
        raise ValueError("Release source or CI evidence changed during upload; leaving the draft unpublished.")
    result = request(f"repos/{repository}/releases/{release['id']}", method="PATCH", data={
        "draft": False, "prerelease": plan["prerelease"], "make_latest": "false" if plan["prerelease"] else "legacy"})
    return {"dry_run": False, "already_published": False, "url": result["html_url"]}


def main():
    result = deliver(os.environ["GITHUB_REPOSITORY"], Path(os.environ["RELEASE_DIRECTORY"]),
                     os.environ["RELEASE_TAG"], os.environ["RELEASE_REVISION"], os.environ["DRY_RUN"] == "true")
    print(json.dumps(result, indent=2))
    with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as output:
        output.write("Release rehearsal passed; no tag or release was created.\n" if result["dry_run"]
                     else f"Release ready: {result['url']}\n")


if __name__ == "__main__":
    main()
