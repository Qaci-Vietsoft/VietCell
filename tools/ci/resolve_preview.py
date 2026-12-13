"""Resolve only a successful ci-gate on the current, same-repository main commit."""
import json
import os
from pathlib import Path
import re
import subprocess
from urllib.parse import urlencode


def gh(endpoint):
    return json.loads(subprocess.check_output(["gh", "api", endpoint], text=True, encoding="utf-8"))


def eligible(run, main_sha, repository, jobs):
    if not re.fullmatch(r"[0-9a-f]{40}", main_sha):
        return False
    return (
        run.get("conclusion") == "success"
        and run.get("status") == "completed"
        and run.get("head_sha") == main_sha
        and run.get("head_branch") == "main"
        and run.get("event") in ("push", "workflow_dispatch")
        and run.get("head_repository", {}).get("full_name") == repository
        and any(
            job.get("name") == "ci-gate"
            and job.get("status") == "completed"
            and job.get("conclusion") == "success"
            for job in jobs
        )
    )


def resolve(repository, event_name, event, api):
    main_sha = api(f"repos/{repository}/branches/main")["commit"]["sha"]
    if event_name == "workflow_run":
        ids = [event["workflow_run"]["id"]]
    elif event_name == "workflow_dispatch":
        query = urlencode({"branch": "main", "head_sha": main_sha, "status": "success", "per_page": 50})
        runs = api(f"repos/{repository}/actions/workflows/ci.yml/runs?{query}")["workflow_runs"]
        ids = [run["id"] for run in runs]
    else:
        return None
    for run_id in ids:
        run = api(f"repos/{repository}/actions/runs/{int(run_id)}")
        # A successful unrelated workflow cannot serve as CI evidence.
        if run.get("path") != ".github/workflows/ci.yml":
            continue
        jobs = api(f"repos/{repository}/actions/runs/{int(run_id)}/jobs?per_page=100")["jobs"]
        if eligible(run, main_sha, repository, jobs):
            # Main may advance while the run/jobs API requests are in flight.
            latest = api(f"repos/{repository}/branches/main")["commit"]["sha"]
            return main_sha if latest == main_sha else None
    return None


def main():
    event_name = os.environ["GITHUB_EVENT_NAME"]
    event = json.loads(Path(os.environ["GITHUB_EVENT_PATH"]).read_text(encoding="utf-8"))
    revision = resolve(os.environ["GITHUB_REPOSITORY"], event_name, event, gh)
    with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as output:
        output.write(f"eligible={'true' if revision else 'false'}\nrevision={revision or ''}\n")
    message = f"Preview uses verified main revision `{revision}`." if revision else "No preview: this run does not validate the current main ci-gate."
    print(message)
    with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as output:
        output.write(message + "\n")
    if revision is None and event_name == "workflow_dispatch":
        raise SystemExit("The current main revision must pass CI before packaging.")


if __name__ == "__main__":
    main()
