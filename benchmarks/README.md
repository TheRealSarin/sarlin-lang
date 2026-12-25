# Benchmarks

Sixteen Sarlin programs, each a small project. `tools/benchmark` builds and times them. The measured results, with the ones Sarlin loses, are in [RESULTS.md](RESULTS.md).

```sh
sarlin build tools/benchmark -o build/benchmark
build/benchmark                        # every program, 5 runs each
build/benchmark fasta nbody --runs 9   # chosen programs
build/benchmark --build-only           # only build them, as CI does
```

`SARLIN` names the compiler to measure; without it, the `sarlin` on your `PATH` is used. `--cpu` is passed on to `sarlin build`.

## Programs

| Program | What it measures |
| --- | --- |
| `integer_loop` | Checked integer arithmetic in a loop |
| `callable_signal` | Calls through callables and signals |
| `collections_workload` | Dictionaries with text keys, and arrays |
| `class_composition` | Classes built from defines |
| `storage_pipeline` | Small file writes and reads |
| `matrix_chain` | Arrays of arrays, read down the columns |
| `object_churn` | Creating and releasing many objects |
| `order_processing` | Objects, arrays and text together |
| `game_save_pipeline` | Simulation, text and files |
| `text_index` | Counting words in a dictionary |
| `ffi_boundary` | Calls to embedded C, C++ and Rust functions; needs `clang++` and `rustc` |
| `nbody`, `spectralnorm`, `fannkuchredux`, `binarytrees`, `fasta` | Programs of the [Computer Language Benchmarks Game](https://benchmarksgame-team.pages.debian.net/benchmarksgame/) |

The last five take their size as an argument. The tool first runs them at a small size and compares what they write with `expected/`, which holds the output the Benchmarks Game publishes for that size.

## Comparing with other languages

Each benchmark's `compare/` folder holds the programs in other languages it was measured against. They are the only code in this repository that is not Sarlin, and nothing in the compiler uses them.

- `<name>.rs` is the Rust counterpart of the Sarlin program.
- `plain.c` is the Sarlin program in C, step by step.
- `site.*` are programs from the Benchmarks Game, under [their own license](BENCHMARKS-GAME-LICENSE.txt).

[RESULTS.md](RESULTS.md) lists the command and every flag each one was built with.

Compare programs that do the same work the same way. Many of the fastest C, C++ and Rust programs on the site are written with SIMD instructions by hand, which Sarlin does not offer.
