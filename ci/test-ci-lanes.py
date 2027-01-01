#!/usr/bin/env python3
"""Check ci.yml's lane selection: path filters, the `decide` script and ci-ok."""

import json
import os
import pathlib
import subprocess

import yaml

ROOT = pathlib.Path(__file__).resolve().parent.parent
JOBS = yaml.safe_load((ROOT / ".github/workflows/ci.yml").read_text(encoding="utf-8"))["jobs"]


def step(job, **match):
    (key, value), = match.items()
    return next(s for s in JOBS[job]["steps"] if s.get(key) == value)


def flat(patterns):
    for p in patterns:
        yield from flat(p) if isinstance(p, list) else [p]


WITH = step("changes", id="filter")["with"]
# Without these a push is compared with `testing`, and `!` patterns exclude nothing.
assert "github.event_name == 'push' && github.ref" in WITH["base"]
assert WITH["predicate-quantifier"] == "some-with-excludes"

FILTERS = {
    name: list(flat(patterns))
    for name, patterns in yaml.safe_load(WITH["filters"]).items()
}


def files(pattern):
    """Tracked files a filter pattern matches; `:(glob)` has the same `*` and `**` rules."""
    return set(subprocess.check_output(
        ["git", "ls-files", "-z", f":(glob){pattern}"], cwd=ROOT, text=True).split("\0")[:-1])


MATCHES = {}
for name, patterns in FILTERS.items():
    found, excluded = set(), set()
    for p in patterns:
        hit = files(p.removeprefix("!"))
        assert hit, f"filter {name}: {p} matches no file; was it moved?"
        (excluded if p.startswith("!") else found).update(hit)
    MATCHES[name] = found - excluded


def select(event, changed=(), labels=(), inputs=None, ref="refs/heads/testing", outcome="success"):
    for path in changed:
        assert (ROOT / path).is_file(), path
    outputs = {n: str(any(c in MATCHES[n] for c in changed)).lower() for n in FILTERS}
    harness = """
    const out = {};
    const core = {setOutput: (k, v) => { out[k] = v; }};
    const input = JSON.parse(process.env.CASE);
    const context = {eventName: input.event, ref: input.ref, repo: {}, runId: 1,
                     payload: {pull_request: {number: 1}}};
    const github = {rest: {issues: {}}, paginate: async () => input.labels.map(name => ({name}))};
    const req = name => name === "node:fs" ? {mkdirSync() {}, writeFileSync() {}} : null;
    (async (require) => {
    """ + step("changes", id="decide")["with"]["script"] + """
    })(req).then(() => console.log(out.intended_lanes), e => { console.error(e); process.exit(1); });
    """
    env = {
        "PATH": os.environ["PATH"],
        "CASE": json.dumps({"event": event, "ref": ref, "labels": list(labels)}),
        "FILTER_OUTPUTS": json.dumps(outputs if outcome == "success" else {}),
        "FILTER_OUTCOME": outcome,
        "DISPATCH_INPUTS": json.dumps(inputs or {}),
        "EVENT_BEFORE": "1" * 40, "EVENT_FORCED": "false",
        "EBPF_CACHE_HIT": "true", "EBPF_RT_CACHE_HIT": "true",
    }
    return set(json.loads(subprocess.check_output(["node", "-e", harness], env=env, text=True)))


CODE = {"lint", "test"}
VM = {"ebpf-build", "ebpf"}
EVERY = CODE | VM | {"scripts", "docs", "ebpf-recent", "smoke", "aarch64", "windows-clippy", "windows-lint",
                     "android-lint", "features-check", "features-native", "features-boundaries", "features-matrix"}

# (arguments, lanes that must be selected, lanes that must not be)
CASES = [
    (dict(event="pull_request", changed=["README.md"]), {"docs", "changelog"}, CODE | VM),
    (dict(event="pull_request", changed=["crates/honk-dns/src/lib.rs"]), CODE, VM | {"smoke"}),
    (dict(event="pull_request", changed=["Cargo.lock"]), CODE, VM),
    (dict(event="pull_request", changed=["doc/en/configuration.md"]), CODE | {"docs"}, VM),
    (dict(event="pull_request", changed=["doc/en/design/dns.md"]), {"docs"}, CODE),
    (dict(event="pull_request", changed=["CHANGELOG.md"]), {"scripts", "docs"}, CODE),
    (dict(event="pull_request", changed=["README.md"], labels=["ci:full"]), EVERY, set()),
    (dict(event="pull_request", outcome="failure"), EVERY, set()),
    (dict(event="push", changed=["Cargo.lock"]), CODE | VM, {"smoke"}),
    (dict(event="push", changed=["README.md"]), {"docs"}, CODE | VM),
    (dict(event="push", changed=["crates/honk-ebpf/src/main.rs"]), CODE | VM, {"smoke"}),
    (dict(event="push", changed=["crates/honk-dns/src/lib.rs"], ref="refs/heads/stable"),
     CODE | {"smoke", "windows-lint", "android-lint"}, VM),
    (dict(event="workflow_dispatch", inputs={"full": True, "ebpf": True}), EVERY, set()),
    (dict(event="schedule"), {"windows-lint", "android-lint"}, CODE),
] + [
    (dict(event="pull_request", changed=[path]), CODE | VM | {"features-check"}, {"ebpf-recent"})
    for path in ("crates/honk-ebpf/src/main.rs", "crates/honk-ebpf-runtime/src/lib.rs",
                 "crates/honk-nfqueue/src/lib.rs", "crates/honk-router/src/lib.rs",
                 "crates/honk-transport/src/util.rs", "crates/honk-core/src/control/nfqueue/commit.rs",
                 "crates/honk-core/src/runtime/ebpf_component.rs", ".github/ci/ebpf-vm-tests.sh")
]
for args, wanted, unwanted in CASES:
    lanes = select(**args)
    assert wanted <= lanes, f"{args}: missing {wanted - lanes}"
    assert not unwanted & lanes, f"{args}: unexpected {unwanted & lanes}"

# ci-ok is the one required check, so it has to see every job.
assert set(JOBS["ci-ok"]["needs"]) == set(JOBS) - {"ci-ok"}, "ci-ok does not wait for every job"


def gate(lanes, **results):
    needs = {job: {"result": results.get(job.replace("-", "_"), "success")} for job in JOBS if job != "ci-ok"}
    return subprocess.run(
        ["bash", "-c", JOBS["ci-ok"]["steps"][0]["run"]], capture_output=True, text=True,
        env={"PATH": os.environ["PATH"], "GITHUB_STEP_SUMMARY": "/dev/null",
             "NEEDS": json.dumps(needs), "INTENDED_LANES": lanes},
    ).returncode


lanes = json.dumps(["changes", "test", "ebpf-recent", "windows-lint"])
assert gate(lanes) == 0
assert gate(lanes, docs="skipped") == 0
for bad in (dict(test="skipped"), dict(ebpf="skipped"), dict(windows="cancelled"), dict(docs="failure"),
            dict(changes="failure")):
    assert gate(lanes, **bad) == 1, bad
assert gate("") == 1

print(f"ok: {len(CASES)} lane selections, {sum(map(len, FILTERS.values()))} filter patterns")
