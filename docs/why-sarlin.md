# Why Sarlin, and when not to use it

I would rather you pick Sarlin for the right reasons than be surprised by it later, so this page covers both sides.

## What you get

**Code that says what it does.** Every variable, parameter and field has its type written next to it. There are no semicolons, no header files and no imports between your own files: every `.sar` file in `source/` is one program.

**Native executables.** A build goes through LLVM and gives you one executable for Linux, Windows or macOS, on x86-64 or ARM64. There is no virtual machine to install and no garbage collector that pauses your program.

**Memory safety without managing memory.** Every value has one owner, and the compiler checks it. Passing an array to a function lends it; `take` hands it over. Using a value after giving it away is a compile error. Array access is checked, and so is integer arithmetic: a result that does not fit stops the program unless you ask for `wrapping(...)`.

**Broken means stop.** A program does not carry on with something that is wrong. Bad input, a missing file or a number that does not fit stops it with an error that says what happened. If a file may be missing, check `file.exists` first.

**Threads that cannot share data.** `run` starts a function on another thread and `together` waits for a group. The compiler refuses code that would let two threads reach the same data, so there are no data races to debug.

**C libraries without bindings.** `external C "raylib.h"` reads the header, and its functions, structs and callbacks are there to call. See [foreign functions](foreign-functions.md).

**Composition instead of inheritance.** A class is assembled from `define` components, and each keeps its own name on the object: `player.health.heal(20)`.

**A compiler you can read.** The compiler is written in Sarlin, builds itself, and is the largest Sarlin program there is. If you can write Sarlin, you can work on Sarlin.

## Performance

Sarlin is in the same range as Rust and C on most of what I measured. It does not win everything. These are medians in seconds, on an AMD Ryzen 7 5800H running Linux, on 25 December 2026:

| Program | Sarlin | Rust, with overflow checks as Sarlin has |
| --- | ---: | ---: |
| Counting words (`text_index`) | 0.709 | 0.843 |
| Simulation, text and files (`game_save_pipeline`) | 0.468 | 0.527 |
| Creating many objects (`object_churn`) | 0.822 | 1.135 |
| Dictionaries and arrays (`collections_workload`) | 0.264 | 0.276 |
| Multiplying matrices (`matrix_chain`) | 0.266 | 0.221 |
| Calls through callables and signals (`callable_signal`) | 0.202 | 0.154 |

Against the same program written in plain C, Sarlin takes about as long in `spectralnorm` and `nbody`, 15% longer in `fannkuchredux` and 31% longer in `binarytrees`. C, C++ and Rust programs that use SIMD instructions by hand can be about twice as fast, because Sarlin has no way to write those.

A small program builds in under a tenth of a second.

[The full results](../benchmarks/RESULTS.md) say how this was measured, with the programs and every flag, so you can repeat it. They also hold the biggest loss, calling embedded C, C++ and Rust functions in a tight loop. Measure your own workload before you decide.

## What is missing

- **Stability.** Every release is experimental. Syntax and behaviour can change between versions.
- **A large library.** The standard library has text, files, paths, JSON, CSV, time, random numbers, basic TCP and mathematics. It has no TLS, HTTP, regular expressions, compression or database access. You would reach for a C library.
- **Tooling.** There is syntax colouring for VSCodium, VS Code, Vim and Neovim, but no language server and no formatter.
- **Independence from clang.** Building a program needs clang 15 or newer on your machine. `sarlin check` does not, unless you import C headers.
- **A big community.** There are few packages and few people to ask.

## Choose Sarlin when

- you are writing a game, a command-line tool, a simulation or a similar native program for yourself;
- you want compiled code and memory safety and prefer simple rules over a powerful type system;
- you want to call a C library without writing bindings;
- you want to learn from, or help shape, a language while it is young.

## Choose something else when

- the program must be maintained for years without changes to its language;
- it handles secrets, money or untrusted input from the internet;
- you depend on a mature library ecosystem or need to hire for it;
- you need editor completion and refactoring today.

Rust, Go, C#, Zig and C++ all serve those cases better right now.
