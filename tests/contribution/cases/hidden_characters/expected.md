## Contribution checks

4 to fix, 4 for the reviewer to look at.

| | Check | Where | What |
| --- | --- | --- | --- |
| block | hidden-characters | `notes.md:1` | holds a control character |
| block | hidden-characters | `source/main.sar:2` | holds a bidirectional control character |
| block | hidden-characters | `source/main.sar:3` | holds a zero-width character |
| block | hidden-characters | `source/main.sar:5` | is not valid UTF-8 text |
| review | no-tests | `tests/` | the compiler or runtime changes, but no test does |
| review | non-ascii | `source/main.sar:2` | holds characters outside ASCII; check that none imitates another |
| review | non-ascii | `source/main.sar:3` | holds characters outside ASCII; check that none imitates another |
| review | non-ascii | `source/main.sar:4` | holds characters outside ASCII; check that none imitates another |
