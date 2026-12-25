# Security policy

## Reporting a problem

Use [private vulnerability reporting](https://github.com/TheRealSarin/sarlin-lang/security/advisories/new)
on this repository. Do not open a public issue. Include a program or steps that show the
problem, and the output of `sarlin --version`.

You get a first answer within 7 days. A confirmed problem is fixed in a new release, with
an advisory that names you unless you prefer otherwise. Please keep it private until then,
or for 90 days if no fix has come.

Only the newest release gets fixes.

## What counts

- A program the compiler accepts, without external code, that reads or writes memory it
  should not, or has a data race.
- `sarlin check` running code from the program or its packages.
- `sarlin upgrade` or the package commands accepting files that were changed on the way.
- A way to get code into a release, or into this repository's workflows, without review.

A compiler crash on odd input is an ordinary bug, unless it leads to one of these. Building
and running a program runs its code, and that of its packages, with your permissions. A
harmful package belongs in a report to [the Nook](https://github.com/TheRealSarin/sarlin-nook/security).

## How releases are protected

- Releases are built by GitHub Actions from a tagged commit on `main`, and only after every
  check has passed on that commit. The files released are the ones that were tested.
- The compiler that starts a build is pinned by its SHA-256, and must lead to a compiler
  that builds itself to the same bytes.
- Each archive has a SHA-256 file and a signed record of how it was built:
  `gh attestation verify <archive> --repo TheRealSarin/sarlin-lang`.
- Pull requests run without secrets and with read-only access.
