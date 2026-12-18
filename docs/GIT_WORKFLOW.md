# Git workflow

How changes get into Ultimate Game Backup Manager. The goal: `main` can always be built and
used, and its history reads like a list of what changed and why, one line per change.

## In short

1. Every change starts on a short-lived **branch** from `main`.
2. It goes into `main` through a **pull request**: CI must be green, and the code is reviewed.
3. The pull request is **squash-merged**: one commit per pull request on `main`, history stays
   linear, no merge commits.
4. **Releases** are tags `vX.Y.Z` on `main`; the tag builds and publishes them.

```mermaid
flowchart LR
  main0(["main"]) --> branch["Branch from main<br/>feat/, fix/, docs/,<br/>chore/, claude/ …"]
  branch --> commits["Conventional<br/>Commits"] --> pr["Pull request<br/>from the template"]
  pr --> ci{"CI green?<br/>Format, Clippy, tests<br/>Linux, macOS, Windows"}
  ci -- no --> commits
  ci -- yes --> review{"Reviewed; tried on<br/>real hardware where<br/>the roadmap says so"}
  review -- findings --> commits
  review -- yes --> squash["Squash merge:<br/>one commit on main"]
  squash --> main1(["main"]) -. "release PR, then" .-> tag["Tag vX.Y.Z:<br/>the release workflow<br/>builds and publishes"]
```

## Branches

| Branch | For | Example |
| --- | --- | --- |
| `main` | the current state; always green, never force-pushed | |
| `feat/<topic>` | a new feature or part of a milestone | `feat/m1a-task-manager` |
| `fix/<topic>` | a bug fix | `fix/readonly-drive-message` |
| `docs/<topic>` | documentation, roadmap, test log | `docs/git-workflow` |
| `chore/<topic>` | dependencies, build, CI, refactoring without a visible change | `chore/update-iced` |
| `claude/<topic>` | changes made in a Claude Code session (the session picks the name) | `claude/docs-file-mgmt-docker-…` |

- Topics are lowercase with hyphens; a milestone's number goes first when there is one
  (`m1b-prepare-sd-card`).
- A branch is for one thing. Something else found on the way gets its own branch or an issue.
- A branch lives for days, not weeks. A large milestone is split into several pull requests that
  each leave `main` usable (behind a setting or not yet linked in the UI if needed).
- Merged branches are deleted.
- Keeping a branch up to date with `main`: `git rebase origin/main` on your own branch (then
  `git push --force-with-lease`); never rebase or force-push a branch someone else works on.
  Cloud sessions can't force-push, so they merge `origin/main` into the branch instead.
- Before a Claude session ends, every open branch gets the new `main` (see
  [CLAUDE.md](../CLAUDE.md#before-a-session-ends)), so its `CLAUDE.md` is current too.

A branch's life in a cloud session: `main` is merged in (no rebase, no force-push), and the
squash merge puts the whole branch on `main` as one commit:

```mermaid
gitGraph
  commit id: "docs(claude): handover"
  branch feat/m2-artwork
  checkout feat/m2-artwork
  commit id: "feat: box art"
  commit id: "fix: review findings"
  checkout main
  commit id: "docs(roadmap): …"
  checkout feat/m2-artwork
  merge main id: "merge origin/main"
  commit id: "docs(testlog): tried"
  checkout main
  commit id: "feat(library): box art (#69)" type: HIGHLIGHT
```

## Commits

[Conventional Commits](https://www.conventionalcommits.org/), as the history already uses:

```
<type>(<scope>): <what changed, in the imperative or as a result>

<why, if it isn't obvious; what was tried; what is left>

Refs #12
Co-Authored-By: Claude … (for commits written with AI, see AI_POLICY.md)
```

- **Types**: `feat`, `fix`, `docs`, `chore`, `build`, `ci`, `refactor`, `test`, `perf`.
  (Older entries also use `doc` and `simplify`; new ones don't.)
- **Scopes** name the part of the app: `library`, `consoles`, `drives`, `link`, `n3ds`, `games`,
  `homebrew`, `osc`, `config`, `tasks`, `notifications`, `ui`, `roadmap`, `testlog`. A new part
  of the app brings a new scope.
- The subject is at most about 72 characters, lowercase, no period at the end.
- A breaking change (config format, data folder, Link protocol) gets a `!` after the scope and a
  `BREAKING CHANGE:` line in the body.

## Pull requests

- **Title** in commit format; it becomes the commit on `main` (`feat(library): …`).
- **Description** follows the [template](../.github/pull_request_template.md): what and why,
  the roadmap milestone, how it was tested, and the checklist.
- **Before merging**:
  - CI is green (format, Clippy, tests on Linux, macOS and Windows).
  - `CHANGELOG.md` has the change under `[Unreleased]` when users notice it.
  - A change tried on real hardware has an entry in the [test log](TESTLOG.md); a milestone
    counts as done only with one (see the [roadmap](ROADMAP.md)).
  - The roadmap is updated when the plan changed or a milestone is done.
- **Squash merge**, with the pull request number in the commit (GitHub adds `(#12)`). The
  `Co-Authored-By` lines of the branch's commits stay in the body.
- **Pull requests opened by Claude are merged by Claude**, without asking the maintainer first,
  as soon as:
  - the points above are done (CI green, changelog, test log, roadmap);
  - Claude has reviewed the diff quickly: the logic, what is written to or deleted from drives,
    SD cards and consoles, what is saved in the data folder (config, `tasks.json`,
    `consoles.json`), error handling. **UI code isn't reviewed** (layout, widgets, texts and
    styling, mostly `src/ui/`): if the UI works when tried, it is good;
  - a change that waits for a test on real hardware ("Waiting for the Mac" in the
    [roadmap](ROADMAP.md)) has worked there; that test also covers its UI.

  Documentation-only pull requests are merged as soon as CI is green. Findings of the review are
  fixed on the branch before merging; a question only the maintainer can answer stops the merge.
  The maintainer stays responsible for every change (see [AI_POLICY.md](../AI_POLICY.md)) and can
  revert any merge.

### CI

`.github/workflows/ci.yml` runs on every push to a pull request and to `main` (and by hand).
A new push to the same branch cancels the run still going (`concurrency`), so a "cancelled" run
of an older commit is normal.

```mermaid
flowchart LR
  push(["Push to a pull request<br/>or to main"]) --> fmt["Format<br/>cargo fmt --all --check<br/>(Linux)"]
  push --> linux["Clippy and tests<br/>ubuntu-latest"]
  push --> mac["Clippy and tests<br/>macos-latest"]
  push --> win["Clippy and tests<br/>windows-latest"]
  fmt --> green{"All four green?"}
  linux --> green
  mac --> green
  win --> green
  green -- yes --> ok["Ready to merge,<br/>once reviewed"]
  green -- no --> look["Read the failed job's log"]
```

Clippy runs as `cargo clippy --all-targets --locked -- -D warnings`, so a warning fails it; the
tests as `cargo test --locked`. The same checks before pushing are in
[CLAUDE.md](../CLAUDE.md#where-things-are).

**The macOS job often finds no runner.** It then ends "cancelled" without a step run, and its
annotation says "The job was not acquired by Runner … capacity constraints". That isn't a
failure of the code: run the job again.

```mermaid
flowchart TD
  red["A job isn't green"] --> steps{"Did any step run?"}
  steps -- "no: cancelled,<br/>no runner" --> rerun["Rerun the failed jobs:<br/>gh run rerun run-id --failed"]
  rerun --> red
  steps -- yes --> base{"Red on main too?"}
  base -- yes --> notthis["Not this pull request's:<br/>fix it on main or port the fix"]
  base -- no --> fix["Fix it on the branch,<br/>check locally, push"]
```

This repository is public, so its Actions runs cost no minutes, macOS included (the tenfold
price of macOS minutes applies to private repositories).

### Stacked pull requests

A pull request that needs another one's code is opened on that one's branch, not on `main`
(#83 on #71, #88 on #83). Once the lower one is squash-merged, the upper one is retargeted to
`main` and `main` is merged into it:

```mermaid
flowchart TD
  lower["#71 squash-merged:<br/>one new commit on main"] --> retarget["#83: base changed to main<br/>(PATCH pulls/83, base=main)"]
  retarget --> update{"Update branch on GitHub<br/>(PUT pulls/83/update-branch)"}
  update -- merged --> next["Then the next one up:<br/>#88 gets #83's branch"]
  update -- conflict --> local["Merge origin/main locally,<br/>resolve, run the checks, push"]
  local --> same{"Is main's tree the lower<br/>branch's last commit,<br/>which #83 already holds?"}
  same -- yes --> ours["git merge -s ours origin/main:<br/>#83's content stays as it is"]
  same -- no --> resolve["Resolve each conflict by hand"]
  ours --> next
  resolve --> next
```

The squash commit has the same content as the lower branch but not its history, which is why
Git sees conflicts there. When `main` after the squash has the very tree of the lower branch's
last commit, and the upper branch already contains that commit, the merge changes nothing in
the upper branch (`git merge -s ours`). Otherwise the conflicts are resolved one by one.

### When a pull request isn't needed

None: also small documentation changes go through one, so every change on `main` has a pull
request to look up. A pull request may contain only a typo fix and be merged right away.

## Releases

- Versions follow [Semantic Versioning](https://semver.org/); the fork started at `0.1.0`.
  While the version is `0.x`, a minor version (`0.2.0`) may contain breaking changes, a patch
  (`0.2.1`) only fixes.
- A release is a pull request `chore: release vX.Y.Z` that sets the version in `Cargo.toml`
  (and `Cargo.lock`), moves `[Unreleased]` in `CHANGELOG.md` to the new version with the date
  and updates `package/release-body.md`.
- After it is merged, the maintainer tags that commit on `main` and pushes the tag:
  `git tag -a vX.Y.Z -m "vX.Y.Z" && git push origin vX.Y.Z`. The release workflow builds and
  publishes it.
- A fix for a release is made on `main` and released as the next patch version; there are no
  release branches.

The release workflow (`.github/workflows/release.yml`) builds every target on its own runner; Linux
in a manylinux2014 container (`dockerfiles/`), so the AppImages run on old distributions too.
Each job runs the Justfile's `build-…` and `package-…` recipes. Only a tag publishes; started by
hand on a branch (`workflow_dispatch`), it builds everything and keeps the packages as the run's
artifacts, which is how a change to the packaging is tried before a release.

```mermaid
flowchart LR
  start(["Tag vX.Y.Z,<br/>or started by hand"]) --> lx["Linux x86_64"]
  start --> la["Linux aarch64"]
  start --> li["Linux i686"]
  start --> wx["Windows x64"]
  start --> wa["Windows arm64"]
  start --> wi["Windows x86"]
  start --> ma["macOS arm64"]
  start --> mx["macOS x86_64"]
  lx --> appimage["AppImages"]
  la --> appimage
  li --> appimage
  wx --> exe["Windows downloads"]
  wa --> exe
  wi --> exe
  ma --> uni["macOS universal:<br/>one app for both,<br/>signed ad hoc, DMG"]
  mx --> uni
  appimage --> rel{"A tag?"}
  exe --> rel
  uni --> rel
  rel -- yes --> gh["GitHub release with<br/>package/release-body.md"]
  rel -- "no: started by hand" --> art["Only the run's artifacts"]
```

## TinyWiiBackupManager (upstream)

The fork is based on [TinyWiiBackupManager](https://github.com/mq1/TinyWiiBackupManager).

- Add it once as a remote: `git remote add upstream https://github.com/mq1/TinyWiiBackupManager.git`.
- Changes from there are taken one by one on a branch `chore/upstream-<topic>`, with
  `git cherry-pick -x <commit>` so that each commit names its original, and go in through a
  pull request like any other change. Upstream is not merged as a whole: the fork has been renamed
  and restructured too much for that.
- Nothing is sent upstream by an agent (see [AI_POLICY.md](../AI_POLICY.md)).

## GitHub settings for this

Set once by the maintainer under *Settings* of the repository:

- *General → Pull Requests*: allow only **squash merging**, "Default commit message: pull request
  title and description", **automatically delete head branches**.
- *Rules → Rulesets* for `main`: require a pull request, require the status checks
  `Format` and `Clippy & tests (…)` for all three systems, block force pushes and deletion. The
  maintainer may bypass the rules for emergencies.
