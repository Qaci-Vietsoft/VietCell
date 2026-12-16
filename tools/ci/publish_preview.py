"""Publish a verified preview build as a single rolling GitHub Release.

Unlike `release.yml`'s SemVer-tagged releases, this is a best-effort "latest main" build:
always `latest`, always prerelease, always replaced by the next successful main build. It
carries no update history or stability guarantee, so there is no manifest to verify and no
version to match against `Cargo.toml` -- only "is this still the current tip of main" matters.
"""
import json
import os
from pathlib import Path
import subprocess

TAG = "latest"


def api(endpoint, missing=False):
    result = subprocess.run(["gh", "api", endpoint], capture_output=True, text=True,
                            encoding="utf-8", timeout=120)
    if result.returncode:
        if missing and "(HTTP 404)" in result.stderr:
            return None
        raise RuntimeError(result.stderr.strip() or "GitHub API request failed")
    return json.loads(result.stdout) if result.stdout.strip() else None


def command(arguments):
    subprocess.run(arguments, check=True, timeout=300)


def deliver(repository, directory, revision, request=api, run_command=command):
    # A slower, older build must not overwrite a newer one that already published.
    current = request(f"repos/{repository}/branches/main")["commit"]["sha"]
    if current != revision:
        return {"published": False, "reason": "main advanced past this build"}
    files = sorted(str(path) for path in directory.iterdir() if path.is_file())
    if not files:
        raise ValueError("No preview files to publish")
    body = (
        "Automatically rebuilt from every successful `main` run.\n\n"
        f"Source: [`{revision}`](https://github.com/{repository}/commit/{revision})\n\n"
        "This is a rolling build, not a numbered release: it is replaced by the next "
        "successful main build and carries no update history or stability guarantee."
    )
    if request(f"repos/{repository}/releases/tags/{TAG}", missing=True) is not None:
        run_command(["gh", "release", "delete", TAG, "--yes", "--cleanup-tag", "--repo", repository])
    run_command([
        "gh", "release", "create", TAG, *files,
        "--repo", repository,
        "--target", revision,
        "--prerelease",
        "--title", "VietCell - latest main build",
        "--notes", body,
    ])
    release = request(f"repos/{repository}/releases/tags/{TAG}")
    return {"published": True, "url": release["html_url"]}


def main():
    result = deliver(os.environ["GITHUB_REPOSITORY"], Path(os.environ["PREVIEW_DIRECTORY"]),
                     os.environ["PREVIEW_REVISION"])
    print(json.dumps(result, indent=2))
    with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as output:
        output.write(f"Preview release updated: {result['url']}\n" if result["published"]
                     else f"Preview not published: {result['reason']}\n")


if __name__ == "__main__":
    main()
