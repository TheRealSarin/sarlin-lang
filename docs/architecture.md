# Compiler architecture

The compiler is one Sarlin project. `sarlin.project` names `source/main.sar` as its entry, and every file in `source/` is part of the same program, so there are no imports to follow: a function can be in any file. This guide says which.

## From source to executable

```text
 .sar files ─► lexer ─► parser ─► C imports ─► checks ─► backend ─► LLVM IR ─► clang ─► executable
```

`check_project` in `source/cli.sar` runs the stages in order, and stops after a stage that reports a problem.

| Stage | Files | What it does |
| --- | --- | --- |
| Command line | `main.sar`, `cli.sar` | Reads the command, the project file and the sources |
| Packages | `packages.sar`, `package_commands.sar` | Adds the files of required packages |
| Lexer | `lexer.sar`, `tokens.sar` | Text to tokens |
| Parser | `parser.sar`, `tree.sar` | Tokens to a syntax tree |
| C imports | `header.sar`, `json.sar`, `ctype.sar`, `bridge.sar`, `import.sar` | C headers to Sarlin declarations |
| Components | `components.sar` | Structure of defines and classes |
| Semantic | `semantic.sar`, `origins.sar` | Names, calls and assignments; packages do not see the program's globals |
| Types | `types.sar`, `typecheck.sar` | The type of every expression |
| Threads | `threads.sar` | What code started with `run` may reach |
| Ownership | `ownership.sar`, `element_writes.sar` | Moves and borrows |
| Backend | `backend.sar`, `native.sar`, `emit_*.sar` | The checked program to LLVM IR |
| Native build | `cli.sar`, `native_build.sar` | Runs clang and links |

A project's files are joined into one text with a line end after each, and every token keeps its byte position in that text. `render_project_diagnostic` turns a position back into a file, line and column.

## How data is laid out

Most of what the compiler knows is kept in parallel arrays and named by a number.

**Tokens** (`Lexer`). A token is an index. Its kind and its start and end byte are kept in arrays; its text is read from the source when asked for.

**The syntax tree** (`Parser`). Nodes are kept in post-order: a node comes right after its children, and `sizes` records how many nodes its subtree holds. No node points at another. The last child is the node just before its parent, and stepping back over that child's size gives the one before it. For `1 + 2 * 3`:

| Index | Kind | Size |
| --- | --- | --- |
| 0 | `INTEGER` 1 | 1 |
| 1 | `INTEGER` 2 | 1 |
| 2 | `INTEGER` 3 | 1 |
| 3 | `MULTIPLY` | 3 |
| 4 | `ADD` | 5 |

`tree.sar` lists every kind with the children it has. Use `parser.children(node)` and `parser.child_of_kind(node, kind)` rather than counting positions yourself.

**Types** (`TYPES` in `types.sar`). Each type is stored once, so two types are equal exactly when their numbers are.

**Native types** (`NATIVE` in `native.sar`). The same idea for the machine: how a type is stored and what LLVM calls it.

## The checks

The type checker records the type of each expression in `expression_types`, by node, for the stages after it. The ownership check then follows each value that owns memory: passing it to a `take` parameter, a variable or a collection moves it, and a moved name cannot be used until it gets a new value. It leaves two tables for the backend, `moves` and `borrows`, keyed by position in the source.

The thread check follows the calls that start at a `run`, and reports those that reach a global holding shared data.

The parser stops at its first error.

## The backend

`generate_llvm` in `backend.sar` writes the module as text: a fixed header, globals, signatures and class descriptors, then each function. What the whole module shares is in `BACKEND`. Each function gets its own `Generator` (`emit_generator.sar`), which holds its variables, open loops and the managed values it must release. The other `emit_` files are functions that take the generator they write with:

| File | Writes |
| --- | --- |
| `emit_statements.sar`, `emit_loops.sar`, `emit_ranges.sar` | Function bodies and control flow |
| `emit_expressions.sar` | Expressions, arithmetic and conversions |
| `emit_places.sar` | Fields, elements and dictionary entries |
| `emit_calls.sar`, `emit_library.sar` | Calls and the standard library |
| `emit_text_calls.sar`, `emit_collections.sar` | Text, arrays and dictionaries |
| `emit_signals.sar`, `emit_jobs.sar` | Signals and threads |
| `emit_foreign.sar`, `emit_imports.sar` | Embedded foreign code and imported C |

A value is an LLVM operand and a native type. Loads and stores are tagged with what they touch, such as an array's length or its data, so LLVM knows that writing an element cannot change the length.

## The runtime

`runtime/` holds what programs need while they run: text, arrays, dictionaries, files, JSON, CSV, networking and threads. It is written in system Sarlin, which is ordinary syntax plus raw memory operations that the compiler accepts only in these files. [runtime/README.md](../runtime/README.md) lists them.

The compiler carries the runtime's source inside itself and writes the runtime functions a program uses into the same LLVM module as the program, so they can be inlined into it.

## Tests

`tests/programs/` holds small programs. Each has an `.expect` file next to it that says whether it builds, the status it ends with, and what it prints or which error it gives. The name is a first hint: names ending in `_valid` pass the checks, names ending in `_invalid` are rejected or stop with a runtime error, and names starting with `native_` are about what a built program does. `tests/programs/c_headers/` has the headers they import.

`tests/stages/` has cases for the single stages of the checker, and `tests/compiler/` for whole programs, projects and the IR the backend writes.

The strongest test is the compiler itself: it must build itself, and the result must build itself again to the same bytes. [Bootstrapping](bootstrapping.md) explains how.

## Following a change through

To add a built-in function:

1. Teach `typecheck.sar` its arguments and its result type.
2. Write its IR in `emit_library.sar`. If it needs runtime support, add the function in `runtime/`.
3. If it can keep or give away a value that owns memory, look at `ownership.sar`.
4. Add a program that uses it to `tests/programs/` with its `.expect` file, and an `_invalid` one for each way to call it wrongly.
5. Describe it in the documentation and the release notes.

The compiler is built by an earlier release, so its own source cannot use a new feature until a release has it.
