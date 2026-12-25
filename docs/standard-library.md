# Standard library: bits and the system

The full reference is the [Built-in functions page](https://sarlin-lang.org/docs/language/built-ins). This guide covers the functions added in 0.1.9.

## Bits

These work on every integer type.

| Function | Result |
| --- | --- |
| `bit_and(a, b)` | Bits set in both |
| `bit_or(a, b)` | Bits set in either |
| `bit_xor(a, b)` | Bits set in exactly one |
| `bit_not(a)` | Every bit flipped |
| `shift_left(value, count)` | Bits moved up; bits pushed out are lost |
| `shift_right(value, count)` | Bits moved down; signed types keep their sign |
| `count_leading_zeros(value)` | Zero bits above the highest set bit |
| `count_trailing_zeros(value)` | Zero bits below the lowest set bit |

```sarlin
func main() {
    local const flags uint32 = bit_or(shift_left(1, 4), 3)
    print(flags)
    print(bit_and(flags, 16) != 0)
    print(count_trailing_zeros(flags))
}
```

A shift by a negative amount, or by as many bits as the type has or more, stops the program with a runtime error.

## The system

| Function | Result |
| --- | --- |
| `system.arguments()` | The command-line arguments as `string[]`, without the name of the program |
| `system.run(command)` | Runs a command through the system's shell and returns its exit code: 128 plus the signal when it was killed, or -1 when nothing could be started |
| `system.exit(code)` | Ends the program with an exit code |
| `system.error(text)` | Writes text to standard error, without adding a line end |
| `system.environment(name)` | The value of an environment variable, or `""` |
| `system.has_environment(name)` | Whether the variable is set, even to nothing |
| `system.set_environment(name, value)` | Sets a variable for this program and what it starts |
| `system.platform()` | `"linux"`, `"macos"`, `"windows"` or `"wasi"` |
| `system.architecture()` | `"x86_64"`, `"aarch64"` or `"wasm32"` |
| `system.process_id()` | The number of this process |
| `system.sleep(milliseconds)` | Pauses the thread that calls it |
| `system.executable_path()` | The full path of the running program |
| `file.rename(from, to)` | Moves a file, replacing one that is there. Returns `true`, or `false` when it could not |
| `file.set_mode(path, mode)` | Sets a file's permissions from an `int32`; Windows keeps only whether it can be written. Returns `true`, or `false` when it could not |
| `file.is_link(path)` | Whether the path is a symbolic link |
| `directory.current()` | The current folder |
| `directory.temporary()` | The system's folder for temporary files |
| `path.real(path)` | The full path with every link followed |

```sarlin
func main() {
    for argument in system.arguments() {
        print(argument)
    }
    if not system.has_environment("HOME") {
        system.error("HOME is not set\n")
        system.exit(1)
    }
    print(system.platform() + " " + system.architecture())
}
```

Most file functions stop the program when they fail. `file.rename` and `file.set_mode` do not: check what they return.

```sarlin
func main() {
    if not file.rename("draft.txt", "final.txt") {
        system.error("could not rename draft.txt\n")
    }
}
```

`system.run` gives its text to a shell. Never build a command from input you do not trust.
