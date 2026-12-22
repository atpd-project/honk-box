"""Load the honk-box CI helpers this tool reuses, pinned to one commit."""
import importlib.util, os, subprocess, sys

SHA = "ab9ddef308f4ed670c00bf54aa28db5b320ae136"
HERE = os.path.dirname(os.path.abspath(__file__))


def git(*args):
    return subprocess.check_output(["git", "-C", HERE, *args])


def load(name, path):
    cached = os.path.join(HERE, "_src", f"{SHA[:8]}-{name}.py")
    if not os.path.exists(cached):
        if subprocess.call(["git", "-C", HERE, "cat-file", "-e", SHA], stderr=subprocess.DEVNULL):
            shallow = git("rev-parse", "--is-shallow-repository").strip() == b"true"
            git("fetch", "-q", *(["--depth", "1"] if shallow else []), "origin", SHA)
        body = git("show", f"{SHA}:{path}")
        os.makedirs(os.path.dirname(cached), exist_ok=True)
        with open(cached, "wb") as f:
            f.write(body)
    spec = importlib.util.spec_from_file_location(name, cached)
    mod = sys.modules[name] = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


smoke = load("honk_win_smoke", "ci/windows-e2e-smoke.py")
