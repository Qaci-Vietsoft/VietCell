"""Prune closed-PR caches and bound successful main cache history. Dry-run by default."""
import argparse
import json
import os
import re
import subprocess


def deletion_plan(caches, open_prs):
    groups = {}
    delete = set()
    for cache in caches:
        ref, key = cache["ref"], cache["key"]
        pull = re.fullmatch(r"refs/pull/(\d+)/merge", ref)
        if pull and int(pull[1]) not in open_prs:
            delete.add(cache["id"])
        if ref == "refs/heads/main":
            match = re.match(r"ci-v4-(native|wasm|release)-(Linux|Windows)-", key)
            if match:
                groups.setdefault(match.groups(), []).append(cache)
    for (profile, _os), entries in groups.items():
        entries.sort(key=lambda cache: (cache["created_at"], cache["id"]), reverse=True)
        keep = 2 if profile == "native" else 1
        delete.update(cache["id"] for cache in entries[keep:])
    # Retire legacy main caches only once that OS has a successful v4 native cache.
    for cache in caches:
        if cache["ref"] != "refs/heads/main":
            continue
        match = re.match(r"(Linux|Windows)-(?:rust-[^-]+-)?cargo-v[123]-", cache["key"])
        if match and ("native", match[1]) in groups:
            delete.add(cache["id"])
    return sorted(delete)


def pages(endpoint):
    output = subprocess.check_output(["gh", "api", "--paginate", "--slurp", endpoint], text=True, encoding="utf-8")
    return json.loads(output)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--apply", action="store_true")
    args = parser.parse_args()
    apply = args.apply or os.environ.get("PRUNE_APPLY") == "true"
    repo = os.environ["GITHUB_REPOSITORY"]
    caches = [cache for page in pages(f"repos/{repo}/actions/caches?per_page=100") for cache in page["actions_caches"]]
    open_prs = {pr["number"] for page in pages(f"repos/{repo}/pulls?state=open&per_page=100") for pr in page}
    ids = deletion_plan(caches, open_prs)
    size = sum(cache["size_in_bytes"] for cache in caches if cache["id"] in ids)
    print(json.dumps({"apply": apply, "cache_ids": ids, "reclaim_bytes": size}, indent=2))
    if apply:
        for cache_id in ids:
            subprocess.run(["gh", "api", "--method", "DELETE", f"repos/{repo}/actions/caches/{cache_id}"], check=True)
    summary = f"{'Removed' if apply else 'Would remove'} {len(ids)} generated caches ({size / 1024**3:.2f} GiB).\n"
    if os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as output:
            output.write(summary)


if __name__ == "__main__":
    main()
