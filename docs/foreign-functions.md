# Foreign functions

Sarlin calls C libraries directly and can embed C, C++ and Rust function bodies. The full guide, with structs, callbacks, variadic functions and macros, is the [Foreign functions page](https://sarlin-lang.org/docs/language/foreign-functions).

## Importing C headers (0.1.7)

```sarlin
external C "math.h"

func main() {
    print(hypot(3.0, 4.0))
}
```

`external C "header.h"` reads the header with clang. Functions, structs, unions, enums, `#define` values and function-like macros the program uses become Sarlin declarations under their C names, backed by generated C wrappers. Structs and unions become classes whose fields live in C memory, pointers to them are the class itself, number pointers are arrays, function pointers accept Sarlin functions, and variadic functions take extra arguments typed per call.

`sarlin.project` settings for native code, each also available per platform (`link linux:`, `native windows:`, `macro macos:`):

- `include: folder` adds a header folder.
- `link: names` links system libraries, library files inside the project, or `framework Name` on macOS lines.
- `native: folder/*.c` compiles C sources shipped with the project, cached in `~/.sarlin/native` (or `SARLIN_NATIVE_CACHE`).
- `macro: NAME NAME=VALUE` defines C preprocessor macros for those sources.

Settings in a package carry over to every program that requires it.

## Embedded function bodies (0.1.1)

```sarlin
external Rust func add(left int32, right int32) int32
    left + right
end external
```

Use `C`, `Cpp`, or `Rust` after `external` and end the body with `end external` on its own line. Embedded functions take and return `int32`, `int64`, `uint32`, `uint64`, `float32` and `float64`. C requires Clang, C++ requires `clang++`, and Rust requires `rustc`.

A foreign function's name may not begin with `sarlin_`, which is reserved for the runtime.

## How it works in the compiler

`source/header.sar` asks clang to describe the headers and reads its JSON with `source/json.sar`. `source/import.sar` turns the declarations a program uses into Sarlin source, which is parsed after the program's own files, so the checker sees them like any other declaration. `source/bridge.sar` decides how each C type crosses into Sarlin and writes the C wrapper that converts it.

Those wrappers and embedded bodies are the only C in a Sarlin build, and they exist only for programs that ask for foreign code. The compiler generates the wrappers.
