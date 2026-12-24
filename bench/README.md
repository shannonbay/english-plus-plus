# Can an LLM write English++ as well as Python?

`tasks.py` holds 20 small tasks with hidden test inputs. `run.py` asks a model to solve each one in English++ and in Python, then runs the programs.

```powershell
python bench/run.py                              # 20 tasks, 2 languages, 2 trials
python bench/run.py --model claude-haiku-5-5
python bench/run.py --only maze,rpn --trials 5
python bench/run.py --languages epp --guide other.md   # tries another guide
```

It needs `epp.exe`, Python 3 and a signed-in `claude` command, and it uses your Claude plan or credit. Generated programs run on your computer with a time limit but **no sandbox**.

## How it works

- For English++ the model gets `docs/LANGUAGE.md`. For Python it gets no guide. It has no tools in either case.
- It sees the task and one example. If any test fails, it sees the first error and may repair the program once.
- Each run is saved in `bench/results/`, with every program and error.
- The runs named `examples` tested the worked programs before they became part of the guide.

## What the numbers do not show

- The tasks avoid fractions, because English++ has none. That favours English++.
- Models have seen a great deal of Python and no English++ beyond the guide. That favours Python.
- The tasks are small, and many are well known. Larger programs may behave differently.
- With 40 programs per language, a difference of a few programs can be chance.
