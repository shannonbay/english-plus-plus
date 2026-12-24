"""Checks the programs in index.html: every correct version passes its tests, and
every faulty version compiles, fails a test, and does the same in both languages."""

import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
page = (ROOT / "readability/index.html").read_text(encoding="utf8")
items = json.loads(re.search(r'id="items">(.*?)</script>', page, re.S)[1])
problems = 0
with tempfile.TemporaryDirectory() as folder:
    for item in items:
        seen = {}
        for language in ("epp", "py"):
            for faulty in (False, True):
                lines = list(item[language])
                if faulty:
                    number, text = item["bug"][language]
                    assert lines[number - 1] != text
                    lines[number - 1] = text
                source = Path(folder, f"{item['id']}{faulty:d}.{language}")
                source.write_text("\n".join(lines) + "\n", encoding="utf8", newline="\n")
                command = [sys.executable, "-I", str(source)]
                if language == "epp":
                    subprocess.run([ROOT / "epp.exe", source.name], cwd=folder, check=True)
                    command = [str(source.with_suffix(".exe"))]
                runs = [subprocess.run(command, input=given.encode(), capture_output=True, check=True).stdout.decode().replace("\r\n", "\n") for given, _ in item["tests"]]
                seen[language, faulty] = runs
        wanted = [expected for _, expected in item["tests"]]
        good = seen["epp", False] == seen["py", False] == wanted and seen["epp", True] == seen["py", True] != wanted
        problems += not good
        print(f"{item['id']:10} {'as expected' if good else 'PROBLEM ' + str(seen)}")
sys.exit(problems)
