# English++

A programming language whose sentences are English: subject, verb, object. It is meant to be written by LLMs and read by anyone.

```
The program runs:
    For each n from 1 to 30:
        If n is prime:
            The program prints n.

A Number called n is prime:
    For each divisor from 2 to n minus 1:
        If n is divisible by divisor:
            The answer is false.
    The answer is n is greater than 1.
```

The compiler turns this directly into a small Windows x64 `.exe`. It needs no linker, assembler or runtime. The compiler is written in English++ and compiles itself.

## Use it

Download `epp.exe` from the [latest release](https://github.com/shannonbay/english-plus-plus/releases/latest), or build it:

```powershell
.\build.ps1                      # downloads an older epp.exe once, to compile the new one
.\epp examples\tour.epp          # writes examples\tour.exe
.\examples\tour
```

[docs/LANGUAGE.md](docs/LANGUAGE.md) is the complete language. Give it to an LLM as context.

## Layout

| Path | Contents |
|---|---|
| `compiler/` | The compiler, in English++. `runtime.epp` is the library built into every program |
| `tests/`, `examples/` | Programs, mistakes and failures, with exactly what each must print |
| `readability/` | A test of whether people spot mistakes more easily in English++ or in Python |
| `bench/` | A comparison of how well LLMs write English++ and Python |

## Work on the compiler

```powershell
.\build.ps1             # compiles the compiler until it reproduces itself
.\test.ps1              # all tests
.\test.ps1 -Torture     # the same tests, with constant garbage collection
```

`build.ps1` starts from a released `epp.exe` with a known checksum. The compiler may only use what that release understands. To use a newer feature in the compiler itself, release a version that has it first, and then make that version the starting point.

The first compiler was written in Rust. It is in the history up to [v0.4.0](https://github.com/shannonbay/english-plus-plus/tree/v0.4.0/bootstrap), where it produces the released `epp.exe` byte for byte. Anyone can use it to check the starting point without trusting a download.

## Not there yet

- Whole numbers only
- The compiler stops at the first mistake
- Little optimization
- Very deep recursion (past the 256 MB stack) ends the program without a message
- Windows x64 only. A Linux port needs a new `image.epp` and new system calls in `runtime.epp`

## License

[MIT](LICENSE)
