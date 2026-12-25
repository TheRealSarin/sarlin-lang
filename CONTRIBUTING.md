# Contributing to Sarlin

Sarlin aims to be easy to read, safe without a garbage collector, and fast. A change is
welcome when it helps one of those without hurting the others.

| You want to | Do this |
| --- | --- |
| Fix a bug, a message, a test or the documentation | Open a pull request. An issue first is optional. |
| Make something faster | Open a pull request with numbers from before and after. |
| Change a larger part of the compiler | Open an issue first, so the work is not wasted. |
| Change the language or the standard library | See [Changing the language](#changing-the-language). |
| Ask something | Use [Discussions](https://github.com/TheRealSarin/sarlin-lang/discussions). |
| Report a security problem | Follow [SECURITY.md](SECURITY.md), not a public issue. |

Issues labelled `good first issue` are small and explained. Say in the issue that you are
taking one.

## Build it

You need clang 15 or newer and an installed Sarlin release, 0.1.9 or newer.

```sh
git clone https://github.com/TheRealSarin/sarlin-lang
cd sarlin-lang
sarlin build . -o build/sarlin                 # the compiler, built by your release
sarlin build tests/runner -o build/tests
build/tests build/sarlin                       # the tests, on the compiler you built
```

Before a pull request, also let the compiler build itself:

```sh
sarlin build tools/bootstrap -o build/bootstrap
build/bootstrap sarlin build/compiler/sarlin   # stages 2 and 3 must be identical
```

[docs/architecture.md](docs/architecture.md) shows where things are. The short version:
`source/` is the compiler, `runtime/` is what every program is linked with, `tests/` holds
the tests and `tools/` the programs that build and check the project.

## Make a pull request

- One change per pull request. Small ones are reviewed sooner.
- Add a test that fails without your change.
- All code is written in Sarlin: the compiler, the runtime, the tools and the tests. Only
  the `compare/` folders in `benchmarks/` hold other languages, to measure against.
- A change to the compiler must build with the release in `.github/seed`. A new language
  feature can therefore be used in the compiler itself only after it has been released.
- Write code and messages in plain words. An error message says what is wrong and, where
  it can, what to do.
- Say so if a tool wrote a large part of the change. You are responsible for it, and must
  be able to explain it.

CI builds and tests the compiler on Linux, macOS and Windows, on x86-64 and ARM64. One
check, `gate`, must pass. A maintainer starts CI for people who are new here.

### What the contribution checks look at

[`tools/check_contribution`](tools/check_contribution/source/main.sar) reads every pull
request as a diff. The checks come from [the Nook](https://github.com/TheRealSarin/sarlin-nook),
which does the same for packages. The limits are in
[`.github/contribution-policy.txt`](.github/contribution-policy.txt).

| Blocks the pull request | Asks the reviewer to look |
| --- | --- |
| Hidden, bidirectional or control characters | A path that needs the owner's approval |
| Binary files other than PNG and ICO | Starting programs, using the network, removing files |
| Symbolic links and submodules | New C code or calls to the system's libraries |
| Files over 512 KiB | URLs of unknown hosts, and long encoded text |
| Code in other languages | Characters outside ASCII in Sarlin code |
| Keys and tokens | Compiler changes without a test, and very large changes |

A finding for the reviewer is not an accusation. Many good changes have some.

## Review

- Every pull request needs the approval of a maintainer who did not write it. The owner's
  own pull requests need only the checks for as long as there is one maintainer.
- These also need the owner: `.github/`, `runtime/`, `tools/`, the package and upgrade
  code, and the licenses. They decide what runs on other people's computers.
- There is no fixed time for an answer. If it takes long, comment on the pull request.
- Pull requests are squashed into one commit, whose message is the title and description.
- A pull request that waits for its author for 30 days may be closed. Reopen it any time.

## Changing the language

Changes to the syntax and the standard library are welcome when they make sense and stay
true to the idea of Sarlin: a language that is easy to read. Describe the problem, the
design and an example in an issue or a pull request. The owner looks at each one on its
own merits and decides. Language changes are hard to take back, so asking before writing
a lot of code can save you work.

## Licensing

Sarlin is available under `MIT OR Apache-2.0`. Unless you say otherwise, anything you
submit for inclusion is offered under those same two licenses, without other terms. Submit
only work you have the right to license that way. There is no agreement to sign.

Everyone taking part follows the [code of conduct](CODE_OF_CONDUCT.md). How decisions are
made is in [GOVERNANCE.md](GOVERNANCE.md).
