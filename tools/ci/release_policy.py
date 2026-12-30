"""Resolve a versioned release from an existing tag and successful main CI evidence."""
import base64
import json
import os
from pathlib import Path
import re
import subprocess
import tomllib
from urllib.parse import quote, urlencode

from resolve_preview import eligible

VERSION = re.compile(r"v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(?:-([0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*))?")


def version(tag):
    match = VERSION.fullmatch(tag)
    if not match or (match[4] and any(part.isdigit() and len(part) > 1 and part[0] == "0"
                                   for part in match[4].split("."))):
        raise ValueError("Use a SemVer tag such as v0.1.0 or v0.1.0-rc.1 (without build metadata).")
    return ".".join(match.group(1, 2, 3)), bool(match[4])


APP_ID = "vietcell"
# Every versioned release carries one archive per default platform (DevOps naming contract).
PLATFORMS = ("windows-x64", "macos-arm64", "linux-x64")


def archive_name(tag, platform):
    version(tag)
    if platform not in PLATFORMS:
        raise ValueError("Unsupported release platform: " + platform)
    return f"{APP_ID}-{tag[1:]}-{platform}.zip"


def manifest_name(tag):
    version(tag)
    return f"{APP_ID}-{tag[1:]}-manifest.json"


def names(tag):
    """Every asset a complete release must carry: each archive, its checksum, then the manifest."""
    assets = []
    for platform in PLATFORMS:
        archive = archive_name(tag, platform)
        assets += [archive, archive + ".sha256"]
    return assets + [manifest_name(tag)]


def marker(revision):
    return f"<!-- vietcell-release:{revision} -->"


def api(endpoint, method="GET", data=None, missing=False):
    command = ["gh", "api", "--method", method, endpoint]
    if data is not None:
        command += ["--input", "-"]
    result = subprocess.run(command, input=json.dumps(data) if data is not None else None,
                            capture_output=True, text=True, encoding="utf-8", timeout=120)
    if result.returncode:
        if missing and "(HTTP 404)" in result.stderr:
            return None
        raise RuntimeError(result.stderr.strip() or "GitHub API request failed")
    return json.loads(result.stdout) if result.stdout.strip() else None


def tag_revision(repository, tag, request):
    ref = request(f"repos/{repository}/git/ref/tags/{quote(tag, safe='')}", missing=True)
    if ref is None:
        return None
    obj = ref["object"]
    for _ in range(8):
        if obj["type"] == "commit" and re.fullmatch(r"[0-9a-f]{40}", obj["sha"]):
            return obj["sha"]
        if obj["type"] != "tag":
            break
        obj = request(f"repos/{repository}/git/tags/{obj['sha']}")["object"]
    raise ValueError("The tag must resolve to a commit (at most eight annotated tag levels).")


def published(release, tag, revision):
    if not release or release.get("draft"):
        return False
    _, prerelease = version(tag)
    assets = {asset["name"]: asset for asset in release.get("assets", [])}
    if (release.get("tag_name") != tag or release.get("prerelease") != prerelease
            or marker(revision) not in (release.get("body") or "")
            or any(name not in assets or assets[name].get("state") != "uploaded"
                   or not re.fullmatch(r"sha256:[0-9a-f]{64}", assets[name].get("digest") or "")
                   or assets[name].get("size", 0) <= 0 for name in names(tag))):
        raise ValueError("An existing published release has different or incomplete evidence; it will not be overwritten.")
    return True


def reusable_package(repository, tag, revision, request):
    """Promote a successful main rehearsal's exact artifact; never rebuild it for the tag."""
    query = urlencode({"branch": "main", "head_sha": revision, "status": "success", "event": "workflow_dispatch", "per_page": 100})
    runs = request(f"repos/{repository}/actions/workflows/release.yml/runs?{query}")["workflow_runs"]
    for candidate in runs:
        run_id = int(candidate["id"])
        run = request(f"repos/{repository}/actions/runs/{run_id}")
        if (run.get("path") != ".github/workflows/release.yml" or run.get("head_sha") != revision
                or run.get("event") != "workflow_dispatch" or run.get("head_branch") != "main"
                or run.get("head_repository", {}).get("full_name") != repository
                or run.get("status") != "completed" or run.get("conclusion") != "success"):
            continue
        jobs = request(f"repos/{repository}/actions/runs/{run_id}/jobs?per_page=100")["jobs"]
        if not any(job.get("name") == "deliver" and job.get("status") == "completed"
                   and job.get("conclusion") == "success" for job in jobs):
            continue
        artifacts = request(f"repos/{repository}/actions/runs/{run_id}/artifacts?per_page=100")["artifacts"]
        pattern = re.escape(f"VietCell-release-{tag}-{revision}-") + r"[0-9]+"
        for artifact in sorted(artifacts, key=lambda item: item["id"], reverse=True):
            if (re.fullmatch(pattern, artifact["name"]) and not artifact["expired"]
                    and re.fullmatch(r"sha256:[0-9a-f]{64}", artifact.get("digest") or "")):
                return str(artifact["id"]), str(run_id)
    return "", ""


def ci_evidence(repository, revision, run_id, request):
    run_id = int(run_id)
    run = request(f"repos/{repository}/actions/runs/{run_id}")
    if run.get("path") != ".github/workflows/ci.yml":
        return False
    jobs = request(f"repos/{repository}/actions/runs/{run_id}/jobs?per_page=100")["jobs"]
    return eligible(run, revision, repository, jobs)


def resolve(repository, tag, dry_run, request=api, candidate_revision=None):
    base_version, prerelease = version(tag)
    revision = tag_revision(repository, tag, request)
    exists = revision is not None
    if revision is None:
        if not dry_run:
            raise ValueError("Create the version tag on a verified main commit before publishing.")
        revision = candidate_revision or request(f"repos/{repository}/branches/main")["commit"]["sha"]
    if not re.fullmatch(r"[0-9a-f]{40}", revision):
        raise ValueError("The release source must be an exact commit SHA.")
    comparison = request(f"repos/{repository}/compare/{revision}...main")
    if comparison.get("status") not in ("ahead", "identical"):
        raise ValueError("The release commit must belong to main history.")
    for package in ("vietcell", "vietcell-cli"):
        content = request(f"repos/{repository}/contents/apps/{package}/Cargo.toml?ref={revision}")
        package_version = tomllib.loads(base64.b64decode(content["content"]).decode("utf-8"))["package"]["version"]
        if package_version not in (base_version, tag[1:]):
            raise ValueError(f"{package} version {package_version} does not match {tag}.")
    query = urlencode({"branch": "main", "head_sha": revision, "status": "success", "per_page": 100})
    candidates = request(f"repos/{repository}/actions/workflows/ci.yml/runs?{query}")["workflow_runs"]
    ci_run = None
    for candidate in candidates:
        run_id = int(candidate["id"])
        if ci_evidence(repository, revision, run_id, request):
            ci_run = run_id
            break
    if ci_run is None:
        raise ValueError("This exact commit must pass main CI and ci-gate first; rerun Release after CI completes.")
    # Moving main forward is fine; moving a release tag during evidence lookup is not.
    if tag_revision(repository, tag, request) != (revision if exists else None):
        raise ValueError("The release tag changed during verification.")
    release = request(f"repos/{repository}/releases/tags/{quote(tag, safe='')}", missing=True)
    already = published(release, tag, revision)
    artifact_id, artifact_run_id = ("", "") if already else reusable_package(repository, tag, revision, request)
    return {"tag": tag, "revision": revision, "prerelease": prerelease, "tag_exists": exists,
            "ci_run_id": ci_run, "already_published": already,
            "artifact_id": artifact_id, "artifact_run_id": artifact_run_id}


def main():
    event = os.environ["GITHUB_EVENT_NAME"]
    if event == "workflow_dispatch" and os.environ["GITHUB_REF"] != "refs/heads/main":
        raise SystemExit("Dispatch Release from main.")
    if event not in ("push", "workflow_dispatch"):
        raise SystemExit("Release accepts version tag pushes or manual dispatch only.")
    dry_run = event == "workflow_dispatch" and os.environ.get("DRY_RUN") == "true"
    plan = resolve(os.environ["GITHUB_REPOSITORY"], os.environ["RELEASE_TAG"], dry_run,
                   candidate_revision=os.environ["GITHUB_SHA"] if dry_run else None)
    if event == "push" and (os.environ["GITHUB_REF"] != "refs/tags/" + plan["tag"]
                            or os.environ["GITHUB_SHA"] != plan["revision"]):
        raise SystemExit("The tag push must match the verified release commit.")
    plan["dry_run"] = dry_run
    with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as output:
        for key, value in plan.items():
            output.write(f"{key}={str(value).lower() if isinstance(value, bool) else value}\n")
    print(json.dumps(plan, indent=2))
    with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as output:
        output.write(f"Release `{plan['tag']}` uses `{plan['revision']}` and [CI evidence]"
                     f"(https://github.com/{os.environ['GITHUB_REPOSITORY']}/actions/runs/{plan['ci_run_id']}). "
                     f"Dry run: `{dry_run}`; already published: `{plan['already_published']}`.\n")


if __name__ == "__main__":
    main()
