"""Record what Cargo prints for each example project command.

Run python3 projects/bless.py [project ...] with cargo installed. Each command runs in its project folder, test
commands with --test-threads=1 so results print in order, and expected.json stores the exit status and standard
output with libtest's timings and thread ids normalised.
"""
import json
import os
from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory

PROJECTS = Path(__file__).resolve().parent
COMMANDS = {
    "library": [["run", "--", "a", "b"], ["run", "--bin", "report"],
                ["run", "--no-default-features", "--features", "metric"], ["test"], ["test", "tests::", "--lib"],
                ["test", "--", "--ignored"]],
    "workspace": [["run"], ["test"], ["run", "-p", "app"]],
    "failing_tests": [["test"], ["test", "eq"]],
}


def normalise(output):
    output = re.sub(r"finished in \d+\.\d+s", "finished in 0.00s", output)
    return re.sub(r"thread '([^']*)' \(\d+\) panicked", r"thread '\1' panicked", output)


def cargo(project, command, target):
    args = ["cargo", *command]
    if command[0] == "test":
        args += [] if "--" in command else ["--"]
        args.append("--test-threads=1")
    result = subprocess.run(args, cwd=PROJECTS / project, capture_output=True, text=True, timeout=600,
                            env={**os.environ, "CARGO_TARGET_DIR": target}, check=False)
    return {"status": result.returncode, "stdout": normalise(result.stdout)}


def main():
    path = PROJECTS / "expected.json"
    expected = json.loads(path.read_text(encoding="utf-8")) if path.exists() else {}
    with TemporaryDirectory() as target:
        for project in sys.argv[1:] or COMMANDS:
            for command in COMMANDS[project]:
                expected[f"{project}: {' '.join(command)}"] = cargo(project, command, target)
    path.write_text(json.dumps(expected, indent=2, sort_keys=True) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
