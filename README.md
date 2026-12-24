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
.\build.ps1                      # needs Rust, once
.\epp examples\tour.epp          # writes examples\tour.exe
.\examples\tour
```

[docs/LANGUAGE.md](docs/LANGUAGE.md) is the complete language. Give it to an LLM as context.

## Layout

| Path | Contents |
|---|---|
| `compiler/` | The compiler, in English++. `runtime.epp` is the library built into every program |
| `bootstrap/` | The same compiler in Rust, used to build the first `epp.exe` |
| `tests/`, `examples/` | Programs that both compilers must handle identically |

Run the tests with `cargo test --manifest-path bootstrap/Cargo.toml`. They check that both compilers produce the same bytes and the same error messages.

While both compilers exist, a change to the language has to be made in both.

## Not there yet

- Whole numbers only
- No garbage collection: memory is reclaimed when the program ends
- No maps, only lists
- The compiler stops at the first mistake
- Little optimization
- Very deep recursion (past the 256 MB stack) ends the program without a message
- Windows x64 only. A Linux port needs a new `image.epp` and new system calls in `runtime.epp`

## License

[MIT](LICENSE)
