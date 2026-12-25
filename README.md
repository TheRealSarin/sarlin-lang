# Sarlin

Sarlin is an experimental general-purpose programming language designed to be easy to read. It compiles to native executables through LLVM and Clang.

I wanted to learn more about compilers, how they work and if I could make one. I also wanted a language that could do things the way I want it. 
So I made Sarlin. Sarlin is an acronym for my name, Florin Sarca and it's close enough to Starling to make me make the S out of birds for the logo. 

It's quite a decent little thing and thought why not share it with people. The compiler and the runtime every program links with are written in Sarlin itself, and all of it is in this repository.

```sarlin
func greet(name string) string {
    return "Hello, " + name
}

func main() {
    print(greet("world"))
}
```

Sarlin includes explicit numeric types, strings with escape sequences, a `TextBuilder` for building text in place, raw bytes as `uint8[]` with exact binary output, arrays, dictionaries, functions, classes assembled from reusable defines, callables, signals, checked arithmetic, random numbers, basic TCP networking, project-wide source files, direct calls into C libraries by importing their headers (structs, pointers, callbacks, unions, variadic functions and macros included, with libraries linked or built from source through `sarlin.project`), and embedded C, C++, and Rust functions. Memory is managed without a garbage collector: every value has a single owner that the compiler checks, and threads started with `run` and `together` cannot share data, so programs are free of data races.

Sarlin is still experimental. Its syntax and behaviour may change before a stable release, and it is not yet intended for production use. [Why Sarlin, and when not to use it](docs/why-sarlin.md) says plainly what it is good at and what is missing.

## Download

Download the latest compiler from [GitHub Releases](https://github.com/TheRealSarin/sarlin-lang/releases/latest):

| Platform | Download |
| --- | --- |
| Linux x86-64 | `sarlin-linux-x86_64.tar.gz` |
| Linux ARM64 | `sarlin-linux-aarch64.tar.gz` |
| Windows x86-64 | `sarlin-windows-x86_64.zip` |
| Windows ARM64 | `sarlin-windows-aarch64.zip` |
| macOS Apple Silicon | `sarlin-macos-aarch64.tar.gz` |
| macOS Intel | `sarlin-macos-x86_64.tar.gz` |

Each download has a matching `.sha256` checksum file. Extract the archive, place `sarlin` or `sarlin.exe` somewhere on your `PATH`, then check the installation:

```text
sarlin --version
```

Clang 15 or newer is required when building Sarlin programs. Embedded C++ functions also require `clang++`, and embedded Rust functions require `rustc`. Checking Sarlin source without building it does not require these tools.

## First project

```sh
sarlin new "My Project"
sarlin check my_project
sarlin build my_project
sarlin run my_project
```

The executable is written to `my_project/output/my_project` on Linux and macOS, or `my_project/output/my_project.exe` on Windows.

Run `sarlin --help` to see all compiler commands. Passing a source file or project without a command remains shorthand for `sarlin check`.

Native builds are optimized by default. Add `--debug` for an unoptimized build with debug information, or `--output <path>` to choose the executable location.

Builds target a baseline processor of their architecture so the executable runs on any machine of that kind. Add `--cpu native` to optimize for the machine doing the build, or name a target such as `--cpu x86-64-v3` or `--cpu znver4` to use its instructions on every machine that supports them. The executable may not start on older processors. `--cpu baseline` keeps the default.

To see what the compiler gives LLVM, run `sarlin build <file-or-project> --emit-llvm`. It writes the program and the runtime functions it uses as LLVM IR instead of an executable; `--output <path>` names the file.

## Upgrading

```sh
sarlin upgrade --check
sarlin upgrade
```

`sarlin upgrade --check` only reports whether a newer release exists. `sarlin upgrade` downloads the archive for your platform from the latest GitHub release, verifies its SHA-256 checksum against the published `.sha256` file, checks that the new binary reports the expected version, and then replaces the installed `sarlin`. Nothing is changed if any check fails. The network is used only by `sarlin upgrade`, never by other commands.

If the install directory is not writable, Sarlin does not ask for elevated privileges. It saves the verified binary as `sarlin-<version>` in the current directory and tells you where it is, so you can copy it into place with the permissions your system requires. `sarlin upgrade` needs `curl` and `tar` on your path.

## Packages

Packages are ordinary Sarlin projects published on GitHub and listed in the [Nook](https://github.com/TheRealSarin/sarlin-nook). Run these from a project folder, or pass the project folder as the last argument. They need `git` on your `PATH`.

```sh
sarlin add acras
sarlin add acras@0.3.0
sarlin add github.com/owner/repo
sarlin remove acras
sarlin update
sarlin update --check
sarlin collisions
sarlin package-search [text]
sarlin package-info acras
sarlin package-list
```

`add` records `require: acras 0.3.0` in `sarlin.project` (exact versions only). Packages added straight from GitHub are recorded with their address, as `require: name 1.0.0 https://github.com/owner/repo`. `update` moves every required package to its newest version. `update --check` only reports which packages have a newer version (`csv 0.1.0 can be updated to 0.1.1`) and changes nothing, so it is safe in CI; it exits with status 0 unless the lookup itself fails.

`package-search` lists the packages in the Nook with their newest version and description, optionally only those whose name or description contains the text (ignoring case). `package-info <name>` shows a package's description, license, repository and versions, and which version your project uses. `package-list` shows the packages your project requires, with `(X available)` when the Nook has a newer version. All three are read-only: they never change `sarlin.project`, `sarlin.lock` or the downloaded packages, and `package-list` still shows names and versions when the Nook cannot be reached.

`collisions` lists every name defined in more than one file across your project and its packages, since duplicate names stop a build. It prints `no collisions found` and exits with status 0 when clean, or one `warning:` line per name plus a summary and status 1, so CI can use it. It also reports a package that defines `func main`. `add` and `update` run the same check and print the warnings without failing.

`sarlin.lock` sits next to `sarlin.project` and pins every package, including packages that other packages require, to a commit. Commit it with your project. `check`, `build` and `run` fetch any missing package at its locked commit, and compile each package's `source/` files together with your own. A package must not define `func main`. Projects without `require:` lines never use git.

Downloaded packages are cached in `~/.sarlin/nook` (`%USERPROFILE%\.sarlin\nook` on Windows). Set `SARLIN_NOOK_HOME` to move the cache, or `SARLIN_NOOK_INDEX` to read the package list from another git repository.

## Editor support

The Sarlin extension for VSCodium and VS Code adds syntax colouring, a colour picker for hexadecimal colour values, and a file icon for `.sar` files. Download [sarlin-language.vsix](https://github.com/TheRealSarin/sarlin-editors/releases/latest/download/sarlin-language.vsix) and install it:

```sh
codium --install-extension sarlin-language.vsix
```

For Vim and Neovim, install the plugin from the same repository. With vim-plug:

```vim
Plug 'TheRealSarin/sarlin-editors', { 'rtp': 'vim' }
```

lazy.nvim and manual installation are covered in [the editor repository README](https://github.com/TheRealSarin/sarlin-editors#vim-and-neovim), which also holds the extension source.

## Building from source

The compiler is an ordinary Sarlin project, so building it takes an installed Sarlin release and clang. There is nothing else to install.

```sh
git clone https://github.com/TheRealSarin/sarlin-lang.git
cd sarlin-lang
sarlin build . -o stage1
./stage1 build . -o stage2
./stage2 build . -o stage3
cmp stage2 stage3
```

The installed release builds the first stage, and the compiler then builds itself. The last two stages must be the same byte for byte. [docs/bootstrapping.md](docs/bootstrapping.md) says which release can build the current source, and what to do without one.

| Folder | Contents |
| --- | --- |
| `source/` | The compiler |
| `runtime/` | The runtime that is built into every program |
| `tests/` | The test programs and the tests that run them |
| `tools/` | Development tools, written in Sarlin |
| `docs/` | Guides for people working with or on the compiler |

## Documentation

The language guide and standard library reference are at [sarlin-lang.org](https://sarlin-lang.org/). The guides in this repository are listed in [docs/README.md](docs/README.md); start with [docs/architecture.md](docs/architecture.md) to find your way around the compiler.

## Contributing

Bug reports, ideas and pull requests are welcome. I started this by myself as a passion project, and I would like it to be something other people can shape too. [CONTRIBUTING.md](CONTRIBUTING.md) explains how to set up, what a change needs and how it is reviewed. Bugs and feature requests go in the [issue tracker](https://github.com/TheRealSarin/sarlin-lang/issues).

## License

The source, the released binaries and the documentation are available under your choice of the [MIT License](LICENSE-MIT) or the [Apache License 2.0](LICENSE-APACHE): `MIT OR Apache-2.0`.
