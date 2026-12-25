## Contribution checks

5 to fix, 3 for the reviewer to look at.

| | Check | Where | What |
| --- | --- | --- | --- |
| block | file-size | `big.txt` | is 6240 bytes; the limit is 5000 |
| block | symlink | `link` | symbolic links are not accepted |
| block | other-language | `source/fast.c` | the compiler and its tools are written in Sarlin only |
| block | path-name | `"t\303\251.txt"` | file names may use only plain ASCII characters |
| block | binary-file | `tests/data.bin` | binary files are not accepted |
| review | protected-path | `.github/workflows/new.yml` | needs the owner's approval |
| review | executable | `na'me/x` | is marked executable |
| review | binary-file | `tests/logo.png` | is a new or changed binary file |
