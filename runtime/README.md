# The Sarlin runtime

Every Sarlin program is linked with this runtime. It is written in system Sarlin: ordinary
Sarlin syntax plus the raw operations below, which the compiler accepts only in its own
runtime files. The compiler embeds these files, and writes the runtime functions a program
uses into the same LLVM module as the program, so they can be inlined into it.

## Rules in runtime files

- Allowed types: int8..int64, uint8..uint64, float32, float64, bool and `address` (a raw
  pointer, LLVM `ptr`). Strings, arrays, dictionaries, classes and signals are not allowed.
- Functions, constants and variables keep their exact name as their symbol, `sarlin_...`
  for everything the compiler calls. A `bool` is an i1 inside the runtime; functions called
  by compiled code use uint8.
- Integer arithmetic wraps and is never range checked. A value given to a different
  integer type is truncated or extended (by the signedness of its own type).
  Division by zero is undefined.
- `null` is the null address. Addresses compare with == and !=.

## Raw operations

- `load_uint8(a, offset)` and the same for int8..uint64, float32, float64, address;
  `store_uint8(a, offset, value)` likewise. Offsets are int64 byte counts, loads unaligned-safe
  only for uint8; others assume natural alignment. `load_unaligned_uint64(a, offset)`.
- `address_add(a, offset) address`, `address_difference(a, b) int64`,
  `address_to_integer(a) uint64`, `integer_to_address(n) address`
- `memory_copy(to, from, count)`, `memory_move(to, from, count)`, `memory_fill(to, byte, count)`
- `bit_and`, `bit_or`, `bit_xor`, `bit_not`, `shift_left(v, n)`, `shift_right(v, n)`,
  `count_leading_zeros(v)`, `count_trailing_zeros(v)`: also part of the public language, for every integer type.
- `add_overflows(a, b) bool`, `multiply_overflows(a, b) bool` (type of the operands)
- `float_bits(float64) uint64`, `float_from_bits(uint64) float64`
- `text_address("literal") address`: a zero-terminated constant.
- `function_address(name) address`; `call_address(f, a)` calls a `void (ptr)`.
- `stack_bytes(constant) address`: zero-filled stack memory, 16-byte aligned, valid until the function returns.
- `atomic_add_uint64(a, offset, value) uint64` returns the old value.
- `atomic_load_uint64(a, offset) uint64` and `atomic_store_uint64(a, offset, value)`: for memory
  that several threads read and write.
- `trap()`

## Declarations

- `external symbol func calloc(count size, bytes size) address`: a function of the
  system's libraries. `...` as the last parameter makes it variadic. Only used ones are declared.
  Integer arguments narrower than 32 bits get the C extension attributes.
- Inside `external symbol func`, the type `size` is C's `size_t`: 64 bits, or 32 on WebAssembly.
  Values convert to and from uint64. Use it wherever the C declaration says `size_t`.
- `external symbol var environ address`: a variable of the system's libraries.
- `inline func` (always inlined), `cold func` (never inlined, cold), `never func` (does not
  return, cold, never inlined). All runtime functions are emitted `internal`, except those C wrappers call.
- `thread var pool address = null`: one per thread.
- `if target_is("windows")`: decided while compiling, and the branch not taken is never
  emitted. Names: "windows", "macos", "linux", "wasi", "posix" (all but windows), "x86_64", "aarch64", "sanitized".

Pointers in memory layouts always take 8 bytes, on 32-bit WebAssembly too (the high part is padding).

## More raw operations

- `constant_data(a, b, ...) address`: read-only memory of 8-byte slots, each an integer
  constant, `null`, `function_address(...)` or a top-level address constant. Used as
  `const name address = constant_data(...)`, where `name` is then the address of that
  memory, the same at every use. For object descriptors, which are compared by address.
- `var name address = zeroed_bytes(constant)` and `thread var name address = zeroed_bytes(constant)`:
  `name` is the address of zero-filled, 16-byte aligned memory in the program (or in each thread).
- `stack_space(constant) address`: as `stack_bytes`, but not filled.
- In `external symbol func`, `uint64` and `int64` are always 64 bits; only `size` changes with
  the target. `address` is always the target's pointer.
- Runtime files see every other runtime file's names. A program's own names live apart from them.
- Shared helpers for messages: `sarlin_error_text(address)`, `sarlin_error_bytes(address, uint64)`,
  `sarlin_error_signed(int64)` and `sarlin_error_unsigned(uint64)` add to a message, and
  `sarlin_error_end()` writes it to standard error in one piece, with a line end, and exits with
  status 1. `sarlin_fail(address)` does it all for a fixed text. They live in errors.sar.
- `sarlin_format_float(buffer, capacity uint64, value float64, precision int32) int32` writes a
  number as C's "%.*g" does (numbers.sar). `sarlin_stream(1 or 2)` is standard output or error (memory.sar).
- Memory comes only from `sarlin_allocate(count)`, `sarlin_reallocate(memory, count)` and
  `sarlin_allocate_zeroed(count, width)` (memory.sar), which stop the program when there is not
  enough, or when a count does not fit C's 32-bit `size_t` on WebAssembly.
