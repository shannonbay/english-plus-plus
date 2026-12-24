# Can an LLM write English++ as well as Python?

`tasks.py` holds 20 small tasks with hidden test inputs. `run.py` asks a model to solve each one in English++ and in Python, then runs the programs.

```powershell
python bench/run.py                              # 20 tasks, 2 languages, 2 trials
python bench/run.py --model claude-haiku-5-5
python bench/run.py --hard                       # 16 harder tasks
python bench/run.py --only maze,rpn --trials 5
python bench/run.py --languages epp --guide other.md   # tries another guide
```

It needs `epp.exe`, Python 3 and a signed-in `claude` command, and it uses your Claude plan or credit. Generated programs run on your computer with a time limit but **no sandbox**.

## How it works

- For English++ the model gets `docs/LANGUAGE.md`. For Python it gets no guide. It has no tools in either case.
- It sees the task and one example. If any test fails, it sees the first error and may repair the program once.
- Each run is saved in `bench/results/`, with every program and error.
- The runs named `examples` tested the worked programs before they became part of the guide.

## Harder tasks

`hard.py` holds 16 tasks: 8 longer programs, 4 changes to an existing program, and 4 programs with one mistake to repair. They were written before any model saw them. **Do not change the language or guide to suit them.**

Right the first time, of 32 programs (2026-12-24):

| | English++ | English++ before the changes of that day | Python |
|---|---|---|---|
| Haiku 5.5 | 27 | 29 | 32 |
| Sonnet 5.6 | 28 | 28 | 32 |
| Sonnet 5.6: output tokens | 1405 | 1446 | 504 |

- The instructions of `query` were unclear in the first runs, and nearly all its programs failed in both languages. The table uses the runs with clear instructions (named `query`) for Python and for the earlier English++.
- Some rules were relaxed after looking at failures in both sets of tasks, so these tasks are no longer entirely unseen.
- Every model repaired every faulty program, so those four tasks are too easy to show a difference.
- Results named `previous` are from the version before.

## What the numbers do not show

- The tasks avoid fractions, because English++ has none. That favours English++.
- Models have seen a great deal of Python and no English++ beyond the guide. That favours Python.
- The tasks are small, and many are well known. Larger programs may behave differently.
- With 40 programs per language, a difference of a few programs can be chance.
