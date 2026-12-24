# Can people read English++ more easily than Python?

`index.html` is a test that takes 15 to 20 minutes. Each person reads 8 short programs, 4 in each language, and decides whether each does what it should. Half of them have one mistake, and the person must point at its line.

- Chance decides which programs a person sees in which language, which have a mistake, and their order. Everyone gets two faulty and two correct programs in each language.
- Each task comes with an example that the faulty version gets wrong, so that the test is about reading the program and not about how carefully people read the task.
- The languages are not named or explained until the end.
- An answer counts as right if a correct program is accepted, or if the wrong line of a faulty one is found.
- Only the first test in each browser counts.
- `#results` at the end of the address shows the results, and takes the codes of people whose answers could not be saved.

`python readability/check.py` runs every version of every program, and checks that the mistakes are real and the same in both languages.

## What it cannot show

- The programs are short, and were chosen and written by the makers of English++.
- The Python uses common idioms such as `[int(line) for line in sys.stdin]`, which are harder for beginners than some alternatives.
- Finding a mistake in 10 lines is not the same as understanding a large program.
