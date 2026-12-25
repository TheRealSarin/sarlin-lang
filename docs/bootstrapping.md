# Bootstrapping

The Sarlin compiler is written in Sarlin, so building it takes a Sarlin compiler.

## With an installed release

Use Sarlin 0.1.9 or newer, with clang 15 or newer. In the repository's folder:

```sh
sarlin build . -o stage1
./stage1 build . -o stage2
./stage2 build . -o stage3
cmp stage2 stage3
```

Your release builds stage 1, stage 1 builds stage 2 and stage 2 builds stage 3. Compilers with the same behaviour built stages 2 and 3 from the same source, so on Linux they must be the same byte for byte. `tools/bootstrap` does all of this on every platform. On macOS it leaves out the parts of the executable that depend on the names of temporary files:

```sh
sarlin build tools/bootstrap -o build/bootstrap
build/bootstrap sarlin build/compiler/sarlin
```

Sarlin 0.1.8 and older cannot build this source.

## Without a release

The prerelease `bootstrap-0.1.9` holds the compiler as LLVM IR, one file for each platform. clang turns a file into a working compiler, which then takes the place of the installed release in the steps above. The files are `sarlin-linux-x86_64.ll`, `sarlin-linux-aarch64.ll`, `sarlin-macos-x86_64.ll`, `sarlin-macos-aarch64.ll`, `sarlin-windows-x86_64.ll` and `sarlin-windows-aarch64.ll`.

On Linux, in the repository's folder:

```sh
file=sarlin-linux-x86_64.ll
curl -fLO https://github.com/TheRealSarin/sarlin-lang/releases/download/bootstrap-0.1.9/$file
grep "  $file\$" .github/seeds/bootstrap-0.1.9.sha256 | shasum -a 256 --check -
clang -O1 -Wno-override-module $file -o seed -static -lm -pthread
./seed build . -o stage1
```

On macOS, use the macOS file and leave out `-static`. On Windows, use the Windows file and this command:

```sh
clang -O1 -Wno-override-module sarlin-windows-x86_64.ll -o seed.exe -fuse-ld=lld -lws2_32 -llegacy_stdio_definitions
```

## Changing the runtime

The compiler holds the text of `runtime/` in `source/runtime_text.sar`. After a change to `runtime/`, write that file again, then build all stages:

```sh
sarlin run tools/embed_runtime
```
