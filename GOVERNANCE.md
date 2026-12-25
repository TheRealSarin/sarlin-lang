# How Sarlin is run

| Role | Who | Can |
| --- | --- | --- |
| Contributor | Anyone | Open issues and pull requests, and review them |
| Maintainer | People the owner has invited | Also sort issues, start CI, approve and merge pull requests |
| Owner | [@TheRealSarin](https://github.com/TheRealSarin) | Also decide language changes, publish releases and change these rules |

The owner is the only maintainer today.

## Decisions

- Ordinary changes are decided in review. One maintainer's approval is enough, and people
  who disagree sort it out in the pull request.
- The owner decides language and standard library changes, case by case.
- When maintainers cannot agree, the owner decides.
- A decision can be opened again when there is something new to consider.

## Becoming a maintainer

A maintainer is someone who has made several good changes, gives careful reviews and is
pleasant to work with. The owner invites them, and lists what they look after in
`.github/CODEOWNERS`. Maintainers use two-factor authentication. Someone who has been away
for a year, or asks to step down, returns to being a contributor and is welcome back.

## Releases

The owner publishes releases, as [RELEASING.md](RELEASING.md) describes. Before 1.0 a
release may break programs, and its notes say how. Fixes go into the newest release only.
