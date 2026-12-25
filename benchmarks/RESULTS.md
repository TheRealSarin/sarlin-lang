# Benchmark results

Measured on 25 December 2026 with a development build of Sarlin 0.1.9. Times are wall-clock seconds, the median of 9 runs (5 for the Benchmarks Game programs). `ffi_boundary` was measured separately, later the same day. Lower is better. The best time in each row is in bold.

## Everyday programs, against Rust

| Program | Sarlin 0.1.9 | Rust | Rust with overflow checks | Sarlin 0.1.8 |
| --- | ---: | ---: | ---: | ---: |
| `integer_loop` | **0.250** | 0.266 | 0.266 | **0.250** |
| `callable_signal` | 0.202 | **0.139** | 0.154 | 0.190 |
| `collections_workload` | **0.264** | 0.281 | 0.276 | 0.265 |
| `class_composition` | 0.007 | **0.006** | 0.008 | 0.007 |
| `storage_pipeline` | **0.081** | 0.099 | 0.099 | **0.081** |
| `matrix_chain` | 0.266 | **0.195** | 0.221 | 0.266 |
| `object_churn` | 0.822 | 1.088 | 1.135 | **0.772** |
| `order_processing` | 0.058 | 0.136 | 0.134 | **0.053** |
| `game_save_pipeline` | **0.468** | 0.522 | 0.527 | 0.488 |
| `text_index` | **0.709** | 0.862 | 0.843 | 0.770 |
| `ffi_boundary` | 0.382 | **0.025** | 0.026 | 0.386 |

The Rust programs are line-by-line counterparts of the Sarlin programs and are in each benchmark's `compare/` folder. Read them with these points in mind:

- Sarlin always checks integer arithmetic for overflow. Release builds of Rust do not unless asked, so the third column is the closer comparison.
- The Rust programs use the standard `HashMap`, whose default hash resists hostile keys and is slower than the one Sarlin uses. That affects `collections_workload`, `storage_pipeline`, `order_processing`, `game_save_pipeline` and `text_index`. A Rust program with a faster hash would do better.
- `ffi_boundary` calls C, C++ and Rust functions 200 million times each. The compiler of the Rust program sees all three functions at once and works most of the loop out ahead of time, which Sarlin's build does not manage across languages.
- `class_composition` is too short to tell the languages apart.
- Differences under about 10% are within what the machine varies by.

## Benchmarks Game programs, against C, C++ and Rust

"Plain C" is the Sarlin program written in C, with the same steps and the same threads. The other columns are programs from the [Benchmarks Game](https://benchmarksgame-team.pages.debian.net/benchmarksgame/), built with the flags the site gives.

| Program | Sarlin 0.1.9 | Plain C | C (site) | C++ (site) | Rust (site) |
| --- | ---: | ---: | ---: | ---: | ---: |
| `nbody` | 2.791 | 2.710 | 1.407 (gcc 9) | 1.388 (g++ 0) | **1.328** (9) |
| `spectralnorm` | 0.223 | 0.223 | 0.230 (gcc 6) | **0.191** (g++ 6) | 0.277 (1) |
| `fannkuchredux` | 2.497 | 2.170 | 1.656 (gcc 6) | **1.625** (g++ 6) | 7.341 (2) |
| `binarytrees` | 3.994 | 3.038 | 2.808 (gcc 5) | **0.651** (g++ 5) | |
| `fasta` | 0.660 | | **0.610** (gcc 3) | 0.645 (g++ 7) | 1.537 (3) |

Some of these programs use several threads. The processor time they use in total, in seconds:

| Program | Sarlin 0.1.9 | Plain C | C (site) | C++ (site) | Rust (site) |
| --- | ---: | ---: | ---: | ---: | ---: |
| `spectralnorm` | 2.206 | 2.241 | 3.404 | 2.812 | **1.055** |
| `fannkuchredux` | 37.768 | 32.397 | **6.560** | 17.624 | 28.905 |
| `binarytrees` | 13.977 | 18.235 | 16.928 | **8.245** | |
| `fasta` | 0.658 | | **0.608** | 2.649 | 1.531 |

- For the same steps, Sarlin takes 3% longer than plain C in `nbody`, the same time in `spectralnorm`, 15% longer in `fannkuchredux` and 31% longer in `binarytrees`, where it uses less processor time.
- The site's C and C++ programs for `nbody`, `spectralnorm` and `fannkuchredux`, and its Rust programs for `nbody` and `spectralnorm`, use SIMD instructions written by hand. Sarlin has no way to write those, so it loses `nbody` by about two times and `fannkuchredux` by about one and a half.
- The C++ `binarytrees` takes a tree's memory from one pool and frees it all at once. Sarlin allocates and frees every node. At its peak Sarlin used 386 MB, C 344 MB and C++ 586 MB.
- The site has no Rust `binarytrees` that builds without extra packages.

## Every command and flag

`N` is the full size: 50000000 for `nbody`, 5500 for `spectralnorm`, 12 for `fannkuchredux`, 21 for `binarytrees` and 25000000 for `fasta`. The other programs take no argument. Every program runs in its own folder with its output sent to `/dev/null`.

| Column | Command, for a program `P` |
| --- | --- |
| Sarlin, everyday programs | `sarlin build benchmarks/P -o P` |
| Sarlin, Benchmarks Game programs | `sarlin build benchmarks/P --cpu ivybridge -o P` |
| Rust | `rustc --edition 2024 -C opt-level=3 -C codegen-units=1 compare/P.rs -o P` |
| Rust with overflow checks | the same with `-C overflow-checks=on` |
| Plain C | `clang -O3 -flto -march=ivybridge compare/plain.c -o P -lm -pthread` |

`sarlin build` itself runs `clang -O3 -flto -lm -pthread` on the program's LLVM IR, and adds `-march=ivybridge` for `--cpu ivybridge`.

The programs from the Benchmarks Game are `compare/site.gcc.c`, `compare/site.gpp.cpp` and `compare/site.rust.rs`, built with the flags the site gives:

| Program | Site's name | Command |
| --- | --- | --- |
| `nbody` | nbody-gcc-9 | `gcc -pipe -Wall -O3 -fomit-frame-pointer -march=ivybridge compare/site.gcc.c -o nbody -lm` |
| `nbody` | nbody-gpp-0 | `g++ -pipe -O3 -fomit-frame-pointer -march=ivybridge -std=c++17 compare/site.gpp.cpp -o nbody` |
| `nbody` | nbody-rust-9 | `rustc -C opt-level=3 -C target-cpu=ivybridge -C codegen-units=1 --crate-name nbody compare/site.rust.rs -o nbody` |
| `spectralnorm` | spectralnorm-gcc-6 | `gcc -pipe -Wall -O3 -fomit-frame-pointer -march=ivybridge -fopenmp compare/site.gcc.c -o spectralnorm -lm` |
| `spectralnorm` | spectralnorm-gpp-6 | `g++ -pipe -O3 -fomit-frame-pointer -march=ivybridge -fopenmp compare/site.gpp.cpp -o spectralnorm` |
| `spectralnorm` | spectralnorm-rust-1 | `rustc -C opt-level=3 -C target-cpu=ivybridge -C codegen-units=1 --crate-name spectralnorm compare/site.rust.rs -o spectralnorm` |
| `fannkuchredux` | fannkuchredux-gcc-6 | `gcc -pipe -Wall -O3 -fomit-frame-pointer -march=ivybridge -pthread compare/site.gcc.c -o fannkuchredux -lm` |
| `fannkuchredux` | fannkuchredux-gpp-6 | `g++ -pipe -O3 -fomit-frame-pointer -march=ivybridge -std=c++17 -fopenmp compare/site.gpp.cpp -o fannkuchredux` |
| `fannkuchredux` | fannkuchredux-rust-2 | `rustc -C opt-level=3 -C target-cpu=ivybridge -C codegen-units=1 --crate-name fannkuchredux compare/site.rust.rs -o fannkuchredux` |
| `binarytrees` | binarytrees-gcc-5 | `gcc -pipe -Wall -O3 -fomit-frame-pointer -march=ivybridge -pthread compare/site.gcc.c -o binarytrees -lm` |
| `binarytrees` | binarytrees-gpp-5 | `g++ -pipe -O3 -fomit-frame-pointer -march=ivybridge -std=gnu++17 -lpthread compare/site.gpp.cpp -o binarytrees` |
| `fasta` | fasta-gcc-3 | `gcc -pipe -Wall -O3 -fomit-frame-pointer -march=ivybridge compare/site.gcc.c -o fasta -lm` |
| `fasta` | fasta-gpp-7 | `g++ -pipe -O3 -fomit-frame-pointer -march=ivybridge -std=c++20 -lpthread compare/site.gpp.cpp -o fasta` |
| `fasta` | fasta-rust-3 | `rustc -C opt-level=3 -C target-cpu=ivybridge -C codegen-units=1 --crate-name fasta compare/site.rust.rs -o fasta` |

## How it was measured

- AMD Ryzen 7 5800H, 8 cores and 16 threads, 13 GB of memory, Linux 7.3.6, `powersave` governor.
- clang 23.1.5, gcc 16.2.1, rustc 1.100.0.
- The programs took turns in every round. Every program's output was compared and is the same in every language.
- The first table uses each compiler's normal target. The Benchmarks Game programs are all built for `ivybridge`, as the site does; for Sarlin that is `--cpu ivybridge`.
- **The machine was not idle.** Other work ran at the same time, with a load of 5 to 9 on 16 threads. Programs that use every thread suffer most, so take the threaded results as rough.
- One machine and one processor. Other systems were not measured.
