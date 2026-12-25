# Releasing Sarlin

Only the owner publishes releases. A release is a tag: the release workflow runs all of CI
on the tagged commit, and publishes the packages CI built and tested. If the gate fails,
nothing is published. A version that exists is never overwritten.

## Every release

1. In a pull request, set `SARLIN_VERSION` in `source/cli.sar` and write
   `.github/release-notes/v<version>.md`. Merge it when the gate passes.
2. Tag that commit on `main`:

   ```sh
   git switch main && git pull
   git tag -a v0.1.10 -m "Sarlin 0.1.10"
   git push origin v0.1.10
   ```

3. Approve the `release` environment when the workflow asks.
4. Check the result:

   ```sh
   sarlin upgrade --check
   gh release download v0.1.10 --repo TheRealSarin/sarlin-lang --pattern 'sarlin-linux-x86_64.tar.gz'
   gh attestation verify sarlin-linux-x86_64.tar.gz --repo TheRealSarin/sarlin-lang
   ```

5. When the compiler should start using what this release added, move the seed: save the
   checksum list from the workflow's summary as `.github/seeds/v0.1.10.sha256`, and put
   `v0.1.10` in `.github/seed`.

If a workflow fails before publishing, fix the cause on `main` and move the tag only if no
release exists. If a draft release was left behind, delete the draft first. If a published
release is bad, release a new version.

## The first release from this repository, 0.1.9

There is no released compiler that can build 0.1.9, so CI starts once from the compiler as
LLVM IR, one file per platform. [docs/bootstrapping.md](docs/bootstrapping.md) says how the
files are made.

1. Put the checksums of the six files in the repository, in the commit that will be pushed:

   ```sh
   shasum -a 256 sarlin-*.ll > .github/seeds/bootstrap-0.1.9.sha256
   ```

2. Publish the files as a prerelease. It must never be the latest release, because
   `sarlin upgrade` reads that one:

   ```sh
   gh release create bootstrap-0.1.9 sarlin-*.ll --repo TheRealSarin/sarlin-lang \
     --target main --prerelease --latest=false --title "Bootstrap files for 0.1.9" \
     --notes "Files that CI uses to build the compiler for the first time. Not for installing."
   gh api repos/TheRealSarin/sarlin-lang/releases/latest --jq .tag_name    # still v0.1.8
   ```

3. Apply the settings below, except branch protection and the tag rule.
4. Push `main`, and wait until CI is green on all six platforms:

   ```sh
   git push origin main
   gh run watch --repo TheRealSarin/sarlin-lang
   ```

5. Turn on branch protection and the tag rule.
6. Tag `v0.1.9` as above, and approve the release.
7. Move the seed to `v0.1.9` in a pull request, which also tries out the contribution checks.

## Repository settings

Run once, with `gh` logged in as the owner.

```sh
R=TheRealSarin/sarlin-lang

# Merging, Discussions and topics
gh repo edit $R --enable-discussions --enable-squash-merge --enable-merge-commit=false \
  --enable-rebase-merge=false --delete-branch-on-merge --enable-auto-merge \
  --add-topic programming-language --add-topic compiler --add-topic llvm \
  --add-topic self-hosted --add-topic sarlin
gh api -X PATCH repos/$R -f squash_merge_commit_title=PR_TITLE -f squash_merge_commit_message=PR_BODY

# Private security reports, and alerts for keys that are pushed
gh api -X PUT repos/$R/private-vulnerability-reporting
gh api -X PATCH repos/$R --input - <<'JSON'
{"security_and_analysis": {"secret_scanning": {"status": "enabled"},
 "secret_scanning_push_protection": {"status": "enabled"}}}
JSON

# Actions: only GitHub's own, pinned by commit; read-only by default; every pull request
# from outside waits for a maintainer before CI runs
gh api -X PUT repos/$R/actions/permissions -F enabled=true -f allowed_actions=selected -F sha_pinning_required=true
gh api -X PUT repos/$R/actions/permissions/selected-actions -F github_owned_allowed=true -F verified_allowed=false
gh api -X PUT repos/$R/actions/permissions/workflow -f default_workflow_permissions=read -F can_approve_pull_request_reviews=false
gh api -X PUT repos/$R/actions/permissions/fork-pr-contributor-approval -f approval_policy=all_external_contributors

# A release waits for the owner
gh api -X PUT repos/$R/environments/release --input - <<JSON
{"reviewers": [{"type": "User", "id": $(gh api users/TheRealSarin --jq .id)}],
 "deployment_branch_policy": {"protected_branches": false, "custom_branch_policies": true}}
JSON
gh api -X POST repos/$R/environments/release/deployment-branch-policies -f name='v*' -f type=tag

# Labels
gh label create compiler --repo $R --color 1d76db --description "The compiler, source/"
gh label create runtime --repo $R --color 5319e7 --description "The runtime, runtime/"
gh label create tests --repo $R --color c2e0c6 --description "Tests"
gh label create performance --repo $R --color fbca04 --description "Speed of programs or of the compiler"
gh label create language --repo $R --color bfd4f2 --description "A change to the language or standard library"
gh label create needs-owner-approval --repo $R --color b60205 --description "Touches files only the owner approves"
```

After the first green run on `main`:

```sh
# Pull requests need the gate, an approval and the code owner. The owner can still merge
# their own, because there is nobody else to approve them.
gh api -X PUT repos/$R/branches/main/protection --input - <<'JSON'
{"required_status_checks": {"strict": true, "contexts": ["gate"]},
 "required_pull_request_reviews": {"required_approving_review_count": 1,
   "require_code_owner_reviews": true, "dismiss_stale_reviews": true, "require_last_push_approval": true},
 "enforce_admins": false, "restrictions": null, "required_linear_history": true,
 "required_conversation_resolution": true, "allow_force_pushes": false, "allow_deletions": false}
JSON

# Only the owner makes version tags, and they do not move
gh api -X POST repos/$R/rulesets --input - <<'JSON'
{"name": "Version tags", "target": "tag", "enforcement": "active",
 "conditions": {"ref_name": {"include": ["refs/tags/v*"], "exclude": []}},
 "rules": [{"type": "creation"}, {"type": "update"}, {"type": "deletion"}],
 "bypass_actors": [{"actor_id": 5, "actor_type": "RepositoryRole", "bypass_mode": "always"}]}
JSON
```
