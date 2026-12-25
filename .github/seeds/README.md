# Seeds

Building the Sarlin compiler takes a Sarlin compiler. `.github/seed` names the release CI
starts from, and `<release>.sha256` in this folder holds the SHA-256 of each file CI may
download from it, one line per platform.

- `bootstrap-0.1.9` is a prerelease that holds the compiler as LLVM IR, which clang turns
  into the first compiler. It is used once, to build 0.1.9.
- `v0.1.9` and later are ordinary releases.

To move to a newer seed, add its checksum file and change the one line in `.github/seed`.
The release workflow prints the checksum file for each release. Both files need the
owner's approval. See [bootstrapping](../../docs/bootstrapping.md).
