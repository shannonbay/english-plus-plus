"""Compares how well a model writes English++ and Python.

    python bench/run.py [--model ID] [--trials N] [--only task,task] [--jobs N]
                        [--languages epp,python] [--guide FILE] [--hard]

For each task the model gets one try. If a test fails, it sees the first error
and gets one repair. Models are called through the Claude Code CLI, without
tools and without personal settings. Generated programs run on this computer
in temporary folders, with a time limit but no sandbox.
"""

import argparse
import json
import re
import shutil
import subprocess
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import hard
import tasks

TASKS = tasks.TASKS | hard.TASKS

ROOT = Path(__file__).resolve().parent.parent
EPP = ROOT / "epp.exe"
LANGUAGES = {"epp": "English++", "python": "Python 3"}
SECONDS = 10


def ask(prompt, language, model, guide):
    system = f"You write {LANGUAGES[language]} programs. Reply with one complete program in a single code block, and nothing else."
    if language == "epp":
        system += "\n\nThis is the complete guide to English++:\n\n" + guide
    folder = tempfile.mkdtemp(prefix="bench-ask-")
    try:
        # A file avoids the limits on the length and quoting of an argument.
        rules = Path(folder, "system.txt")
        rules.write_text(system, encoding="utf8")
        command = [shutil.which("claude"), "-p", "--model", model, "--tools", "", "--system-prompt-file", str(rules), "--setting-sources", "",
                   "--strict-mcp-config", "--disable-slash-commands", "--no-session-persistence", "--output-format", "json"]
        for attempt in range(3):
            done = subprocess.run(command, input=prompt.encode(), capture_output=True, cwd=folder, timeout=300)
            try:
                reply = json.loads(done.stdout)
            except ValueError:
                reply = {"is_error": True, "result": (done.stdout + done.stderr).decode(errors="replace")[:300]}
            if not reply["is_error"]:
                return reply
            time.sleep(5 * (attempt + 1))
        # An unreachable model must stop the test, not count as a failed task.
        raise RuntimeError(f"the model did not answer: {reply['result']}")
    finally:
        shutil.rmtree(folder, ignore_errors=True)


def code_in(reply):
    blocks = re.findall(r"```[^\n]*\n(.*?)```", reply, re.S)
    return max(blocks, key=len) if blocks else reply


def tidy(text):
    return "\n".join(line.rstrip() for line in text.replace("\r\n", "\n").rstrip().split("\n"))


def check(code, language, task):
    """Returns (outcome, feedback). The outcome is pass, compile, crash, slow or wrong."""
    solve, _, inputs = TASKS[task]
    folder = tempfile.mkdtemp(prefix="bench-run-")
    try:
        source = Path(folder, "program.epp" if language == "epp" else "program.py")
        source.write_text(code, encoding="utf8", newline="\n")
        if language == "epp":
            built = subprocess.run([EPP, source.name], cwd=folder, capture_output=True, timeout=60)
            if built.returncode:
                return "compile", built.stderr.decode(errors="replace")
            command = [str(Path(folder, "program.exe"))]
        else:
            try:
                compile(code, "program.py", "exec")
            except (SyntaxError, ValueError) as e:
                return "compile", f"{type(e).__name__}: {e}"
            command = [sys.executable, "-I", str(source)]
        for given in inputs:
            case = f"Input:\n{given}\nExpected output:\n{solve(given)}\n"
            try:
                ran = subprocess.run(command, input=given.encode(), cwd=folder, capture_output=True, timeout=SECONDS)
            except subprocess.TimeoutExpired:
                return "slow", case + f"\nThe program did not finish within {SECONDS} seconds."
            output = ran.stdout.decode(errors="replace")
            if ran.returncode:
                return "crash", case + f"\nThe program failed with exit code {ran.returncode}:\n{ran.stderr.decode(errors='replace')[-1500:]}"
            if tidy(output) != tidy(solve(given)):
                return "wrong", case + f"\nActual output:\n{output[:1500]}"
        return "pass", ""
    finally:
        shutil.rmtree(folder, ignore_errors=True)


def attempt(job):
    task, language, trial, model, guide = job
    solve, description, inputs = TASKS[task]
    prompt = (f"Write a program in {LANGUAGES[language]} that reads standard input and writes standard output.\n\n{description}\n\n"
              f"Example input:\n{inputs[0]}\nExample output:\n{solve(inputs[0])}\n")
    if task in hard.GIVEN:
        prompt = (f"Here is a program in {LANGUAGES[language]} that reads standard input and writes standard output.\n\n```\n{hard.GIVEN[task][language]}```\n\n"
                  f"{description}\n\nReply with the whole new program.\n\nExample input:\n{inputs[0]}\nExample output:\n{solve(inputs[0])}\n")
    result = {"task": task, "language": language, "trial": trial, "tries": []}
    for _ in range(2):
        reply = ask(prompt, language, model, guide)
        code = code_in(reply["result"])
        outcome, feedback = check(code, language, task)
        usage = reply["usage"]
        result["tries"].append({"outcome": outcome, "feedback": feedback, "code": code, "output_tokens": usage["output_tokens"],
                                "thinking_tokens": usage.get("output_tokens_details", {}).get("thinking_tokens", 0), "cost": reply["total_cost_usd"]})
        if outcome == "pass":
            break
        prompt += f"\nYour program was:\n```\n{code}\n```\n\nIt failed:\n{feedback}\n\nReply with the corrected program."
    print(f"{task:14} {language:7} {trial}  " + " -> ".join(t["outcome"] for t in result["tries"]), flush=True)
    return result


def summary(results, title, languages):
    lines = [title, "", "| | " + " | ".join(LANGUAGES[l] for l in languages) + " |", "|---|" + "---|" * len(languages)]
    groups = {l: [r for r in results if r["language"] == l] for l in languages}

    def row(name, measure):
        lines.append(f"| {name} | " + " | ".join(measure(groups[l]) for l in languages) + " |")

    row("Right the first time", lambda g: f"{sum(r['tries'][0]['outcome'] == 'pass' for r in g)} of {len(g)}")
    row("Right after one repair", lambda g: f"{sum(r['tries'][-1]['outcome'] == 'pass' for r in g)} of {len(g)}")
    for kind, name in (("compile", "compile error"), ("crash", "crash"), ("slow", "too slow"), ("wrong", "wrong output")):
        row(f"First try: {name}", lambda g: str(sum(r["tries"][0]["outcome"] == kind for r in g)))
    row("Output tokens, first try, average", lambda g: str(round(sum(r["tries"][0]["output_tokens"] for r in g) / len(g))))
    row("Of those, thinking", lambda g: str(round(sum(r["tries"][0]["thinking_tokens"] for r in g) / len(g))))
    row("Cost at list prices", lambda g: f"${sum(t['cost'] for r in g for t in r['tries']):.2f}")
    return "\n".join(lines)


def main():
    options = argparse.ArgumentParser()
    options.add_argument("--model", default="claude-sonnet-5-6")
    options.add_argument("--trials", type=int, default=2)
    options.add_argument("--only", help="task names separated by commas")
    options.add_argument("--jobs", type=int, default=8)
    options.add_argument("--languages", default="epp,python")
    options.add_argument("--guide", type=Path, default=ROOT / "docs/LANGUAGE.md", help="the guide to English++")
    options.add_argument("--hard", action="store_true", help="the tasks in hard.py")
    options.add_argument("--save", help="a name for the results of a run with --only")
    o = options.parse_args()
    languages = o.languages.split(",")
    guide = o.guide.read_text(encoding="utf8")
    if not EPP.exists() or not shutil.which("claude"):
        sys.exit("This needs epp.exe (run build.ps1) and the claude command.")
    names = o.only.split(",") if o.only else list(hard.TASKS if o.hard else tasks.TASKS)
    jobs = [(t, l, n, o.model, guide) for n in range(1, o.trials + 1) for t in names for l in languages]
    with ThreadPoolExecutor(o.jobs) as pool:
        results = list(pool.map(attempt, jobs))
    text = summary(results, f"Model: {o.model}, guide: {o.guide.name}", languages)
    print("\n" + text)
    if o.save or not o.only:
        folder = ROOT / "bench/results"
        folder.mkdir(exist_ok=True)
        name = f"{o.model}-{o.guide.stem}{'-hard' * o.hard}{'-' + o.save if o.save else ''}-{time.strftime('%Y%m%d-%H%M%S')}"
        (folder / f"{name}.json").write_text(json.dumps(results, indent=1), encoding="utf8")
        (folder / f"{name}.md").write_text(text + "\n", encoding="utf8")
        print(f"\nSaved in bench/results/{name}.json")


if __name__ == "__main__":
    main()
