## Contribution checks

1 to fix, 9 for the reviewer to look at.

| | Check | Where | What |
| --- | --- | --- | --- |
| block | secret | `source/main.sar:9` | looks like a key or token; the value is not shown, and it must be revoked |
| review | external-code | `source/main.sar:1` | brings in code of another language |
| review | raw-ip-url | `source/main.sar:3` | has a URL with a raw IP address |
| review | process | `source/main.sar:3` | starts another program |
| review | network | `source/main.sar:3` | names a download tool |
| review | network | `source/main.sar:5` | uses the network |
| review | unlisted-host | `source/main.sar:6` | has a URL for evil.test, which is not an allowed host |
| review | removal | `source/main.sar:7` | removes files or folders |
| review | sensitive-path | `source/main.sar:7` | names a place that holds credentials or system settings |
| review | encoded-blob | `tests/blob.txt:1` | holds a long run of encoded text |
