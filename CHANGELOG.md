# Changelog

All notable changes to gitjet are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project
adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.5] - 2026-12-03

### Added

- Compare two files with `=`: press it on a file in the Files or Changes tab to mark it (`⇄`),
  then on another file to open both in the diff viewer. Also in the Files context menu.
- `::` (`:` twice) opens **Cherry-pick commits…** from any tab.

### Changed

- Cherry-pick commits: `Enter` continues (was `Ctrl+S`). A pasted list keeps its line breaks:
  an `Enter` that arrives together with other keys is a line break, not a confirmation.
  `Shift+Enter` or `Ctrl+J` add a line by hand.

## [0.3.4] - 2026-11-26

### Added

- Code history (`;` `;`, palette "Code history…"): type a piece of code and see the commits
  that added, removed or changed lines containing it (`git log -G`) with just those hunks, and
  where it is in the code now (`git grep`). `Ctrl+B` / `F12` go to the declaration of the name
  typed, or to the method or class around the selected place.

### Changed

- Release builds: both macOS archives are built on one runner (x86_64 cross-compiled on Apple
  Silicon). The v0.3.3 tag got no release because its Intel macOS build never got a runner, so
  0.3.4 is the first release with the YAML indent change from 0.3.3.

## [0.3.3] - 2026-11-23

### Changed

- Editor: YAML files (`.yaml`, `.yml`) indent with 2 spaces (`Tab`, `>>`, `<<`); other files
  keep 4. `:set sw=` and `:set ts=` still change it per buffer.

## [0.3.2] - 2026-11-13

### Added

- Theme `apple-dark`, after the Apple Dark theme for VS Code: a near-black background
  (`#1c1c1e`), white text and bright colors. 23 themes in total.

## [0.3.1] - 2026-11-13

### Added

- **Change marks in the built-in editor**: a colored bar next to the line number shows, while
  you type, which lines are new (green), changed (blue) or have deleted lines next to them
  (red), compared with the last commit.
- **Blame next to the text in the built-in editor**: `gb` or `Alt+B` shows the date and author
  of the last change in front of every line; the bottom line shows the commit of the line under
  the cursor.

- Six more themes, with the colors of the VS Code themes they are named after: `one-dark-pro`,
  `panda`, `bluloco-light`, `github-light`, and `tal7aouy` and `tal7aouy-darker` ("Theme" and
  "Theme Darker" by tal7aouy). 22 in total.
- `bg = "terminal"` under `[colors]` keeps the terminal's own background with any theme.

### Changed

- The `light` theme paints a white background. Before, it kept the terminal's background, so
  on a dark terminal its dark text could not be read.
- Easier keys for the searches, which work in every terminal: `,` or `F3` for Find in files and
  `;` or `F2` for Go to file or class. `Ctrl+F`, `Ctrl+N` and `Ctrl+P` still work where the
  terminal passes them on (and now also with Shift held).

## [0.3.0] - 2026-11-12

### Removed

- `gitjet ask` and the built-in model (the `ai` build feature, the `gitjet-ai-<platform>`
  downloads and the hidden `dump-tools` command). 0.2.0 remains available for anyone who wants
  them. gitjet is a single small binary again and builds without CMake or a C++ compiler.

### Changed

- **The Log is much faster in large repositories.** Measured on a repository with 150,000
  commits, 300 branches and tags, and no commit-graph file:
  - First page: 982 ms → 19 ms. Commits are now listed in date order (newest first, branches
    interleaved) instead of `--topo-order`, for which git walks the whole history before it
    prints anything. `order = "topo"` under `[log]` brings the old order back. Histories whose
    commit dates are out of order switch to topological order by themselves.
  - Scrolling through 20 pages: 19.7 s → 0.12 s. gitjet keeps one `git log` running and reads
    the next page from it; before, every page started a new walk from the top.
  - Changing a filter while a slow search (`-S`) is still running stops that search instead of
    letting it run to the end.
- The screen is drawn only when something changed instead of ten times a second. CPU use of an
  idle gitjet (180×50 terminal): Changes tab 0.8 % → 0.4 %, Log tab 2.7 % → 0.6 %.
- Results of background loads (tab data, previews, details) appear within 10 ms of being ready
  instead of up to 100 ms.
- Fewer git processes, which matters most on Windows where each one costs 50-150 ms: the
  current branch is read from `.git/HEAD` (startup runs 3 git commands instead of 5), and the
  Log reads the user name and email in one call.

### Added

- **Find in files** (`Ctrl+F` on every tab, palette **Find in files…**): searches all tracked
  and untracked files while you type, with match case, whole words and regular expression
  switches, a preview of the selected match, and `Enter` to open it at that line.
- **Go to file or class** (`Ctrl+N` / `Ctrl+P`, palette **Go to file or class…**): open a file
  by part of its name, by the starts of its words (`UsSe` → `UserService.java`), by path
  (`util/str`) or at a line (`strings:42`); also lists class, struct and function declarations
  with that name inside files.

- `gitjet pick <hash>...`: cherry-pick commits by hash from the shell. The hashes can be given
  in any order (also pasted with commas or new lines, or piped in); all are checked before
  anything runs and every unknown one is listed. The plan is shown, commits the branch already
  has are left out, and the rest is applied oldest first after you confirm. `--onto <branch>`
  puts them on another branch without switching to it or touching your files, `--push` pushes
  afterwards, `-n` only shows the plan.
- `gitjet revert <hash>...`: the same for reverting.
- `gitjet sync` / palette **Sync all branches**: fetch, then fast-forward every local branch
  that is only behind its upstream, without checking it out.
- `gitjet cleanup` / palette **Clean up branches…**: delete local branches that are merged into
  the main branch; lists the ones whose remote branch is gone.
- `gitjet undo` / palette **Undo last operation…**: move the branch back to before one of its
  last operations (commit, merge, pull, rebase, reset, cherry-pick). Keeps uncommitted changes
  and can itself be undone.
- `gitjet fixup <hash>` / Log commit menu `f`: fold the staged changes into an earlier commit.
- Palette entry **Cherry-pick commits…** (was **Cherry-pick…**): paste a list of hashes, review
  the checked list, confirm.
- **16 color themes** (were 2): `dark`, `light`, `dracula`, `nord`, `gruvbox-dark`,
  `gruvbox-light`, `solarized-dark`, `solarized-light`, `tokyo-night`, `catppuccin-mocha`,
  `catppuccin-latte`, `one-dark`, `monokai`, `github-dark`, `rose-pine`, `high-contrast`. The
  palette entry **Switch theme…** applies one at once and saves it. The new themes paint their
  own background.
- A picture of every theme in the README, made by the new hidden `gitjet __screenshot`, which
  draws the real UI off screen and saves it as an SVG.
- `[colors]` in the config replaces single colors of the theme (`added = "#7ee787"`).
- `gitjet __bench [dir]` (hidden): times the loads behind the slowest screens without the
  terminal, to compare a change before and after on the same repository.

## [0.2.0] - 2026-11-03

### Added

- `gitjet ask "<request>"`: describe a git task in plain English ("merge develop into uat and
  push", "bring commit by me where i put comment 'fix login' into uat", "create a new branch
  release/1.1.1 from origin/deploy/prod") and gitjet does it. A small model (FunctionGemma 270M,
  fine-tuned for gitjet's tools) runs inside the binary on the CPU: no Python, no server, no
  network.
  - The model only picks the action. Every branch, commit and file it names is checked against
    the repository first ("uat" is `deploy/uat`, "deply/prod" is `deploy/prod`); anything
    unknown or ambiguous stops with a question before anything changes.
  - The plan is shown and runs only after `y`; a push to a `prod`, `main` or `master` branch
    needs the branch name typed. `-n` / `--dry-run` shows the plan only.
  - Merge (with "on conflicts take theirs / keep ours / cancel"), cherry-pick by hash or by
    author and message words, new branch, switch, fetch, pull, push, resolve conflicts, and
    find commits. A new `release/x.y.z` or `hotfix/x.y.z(.N)` branch also sets that version in
    `devops/configuration.yaml` and commits it.
  - Built with `--features ai` and the model file (`GITJET_MODEL=/path/model.gguf`); the
    release publishes these as `gitjet-ai-<platform>` archives when the model is configured.
    The regular downloads are unchanged and don't include it.

## [0.1.9] - 2026-11-01

This release merges the performance work and features from the fork at kashari/gitjet
(0.1.2 to 0.1.8, listed below) into the main repository, and fixes the two tabs that still
blocked the screen.

### Changed

- Pull Requests tab: the setup screen no longer runs git on every redraw (two git processes per
  frame, 50–150 ms each on Windows). The current branch and commit come from the background
  loader.
- Local History tab: the snapshot-vs-current diff is computed in the background once the
  selection rests, and the history index is read off the screen thread. Opening the tab or
  moving through snapshots no longer waits for git.
- Measured with Windows-like git cost (+100 ms per call) on a repository with 20,000 commits and
  1,601 local plus 1,601 remote branches: every key press and tab switch now responds within
  2 ms (previously up to 1,037 ms when opening the Branches tab).
- The release workflow publishes only when every platform built; a failed build no longer
  produces a release with missing downloads.

## [0.1.8] - 2026-10-29

### Added

- Built-in Vim-style editor that works the same on every platform: normal, insert and visual
  modes, motions, operators and text objects, registers, undo/redo, `.` repeat, search, and the
  common `:` commands (`:w`, `:q`, `:wq`, `:x`, `:e!`, `:%s`, `:g`, `:v`, `:sort`, `:normal`,
  `:set`). `builtin_editor = false` uses `$EDITOR` instead. It replaces the embedded terminal
  editor of 0.1.7; `embedded_editor` is no longer used.

## [0.1.7] - 2026-10-29

### Added

- Terminal editors (vim, nvim, nano...) ran in a pane inside gitjet through a pseudo-terminal
  (ConPTY on Windows) instead of leaving the screen. Superseded by the built-in editor in 0.1.8.

## [0.1.6] - 2026-10-29

### Fixed

- Launching editors with quoted paths on Windows (cmd.exe received `\"` escapes).

## [0.1.5] - 2026-10-29

### Changed

- Background git operations with spinners for every dialog (checkout, merge, rebase, rename,
  delete, upstream, push), and a status badge over fullscreen popups so feedback is never
  hidden.
- Lighter look: top-rule panes, no decorative bold.
- Windows: editor paths with spaces are quoted, and the vim of Git for Windows is the default
  editor when installed.

## [0.1.4] - 2026-10-28

### Changed

- Checking out a branch takes it from the remote as-is (`[branches] checkout_from_remote`, on by
  default): gitjet fetches that branch, then creates or resets the local branch to the remote one
  and tracks it. A dialog shows each step (looking up, fetching, comparing, switching). When the
  local branch has commits that are not on the remote, gitjet asks whether to reset it or check
  out the local branch as it is. Offline, the last fetched state is used. Set the option to
  `false` for the previous behavior.

## [0.1.2] - 2026-10-28

### Changed

- Tabs load in the background: Changes, Branches, Conflicts, Shelf, Files and Repository no
  longer freeze the screen while git runs (50–150 ms per git command on Windows). The status bar
  shows a spinner ("Loading Changes") and panes show "Loading…" until data arrives.
- Diff previews (Changes, Shelf) and branch details load once the selection rests, so holding an
  arrow key no longer runs git for every row.
- Refresh requests are combined (one refresh per screen update), and returning to the terminal
  window refreshes at most once a second.
- Submodule init / sync / deinit, aborting a rebase and "Get revision" in file history run in the
  background with a spinner.
- Creating a branch runs in the background: the New branch dialog shows each step ("Creating
  feature and switching to it…") with a spinner and elapsed time, and errors stay inline.

### Fixed

- A branch created from a remote branch (for example from `origin/main`) no longer tracks it, so
  its first push publishes it under its own name instead of pushing to `origin/main`. The dialog
  says so. Overwriting an existing branch keeps that branch's upstream.

### Added

- `GITJET_TRACE=<file>` logs every git command with its duration and whether the screen waited
  for it.
- `GITJET_GIT=<path>` selects the git executable (skips package manager shims on Windows).

## [0.1.1] - 2026-10-27

### Changed

- The status bar (branch, ahead/behind, operation in progress) loads in the background instead
  of running git on every refresh, so refreshes no longer freeze the screen on Windows.
- Log queries start one git process fewer.
- Push errors now show why the remote rejected the push (for example "fetch first") instead of
  only "failed to push some refs".

### Added

- Large repositories (20,000+ objects or 300+ refs): gitjet writes git's commit-graph cache in
  the background when none exists, which makes the log, ahead/behind counts and "branches
  containing" several times faster. Turn it off with `write_commit_graph = false` under
  `[performance]`.
- Troubleshooting guide: tips for large repositories and Windows.

## [0.1.0] - 2026-10-27

Initial release.

### Added

#### General

- Terminal UI for Windows, macOS and Linux with nine tabs: Changes, Log, Branches, Stash & Shelf,
  Files, Conflicts, Pull Requests, Local History and Repository.
- Every operation runs the installed `git`, so hooks, credential helpers, signing,
  `.gitattributes` and Git config behave as on the command line. Background Git never prompts.
- Action palette (`:` or `` Alt+` ``) with fuzzy search over every action.
- Context menus (`.` or `m`) for the selection on every tab, help overlay (`?`) for every screen
  and a hint line with the most important keys.
- Status bar with branch, ahead/behind counts, repository state, messages and a spinner for
  background tasks.
- Mouse support: click tabs and rows, scroll lists.
- Dark and light themes with 24-bit colors.
- Optional TOML config file with `gitjet config-init` and `gitjet config-path`.
- Command line: `gitjet -C <dir>`, `gitjet clone <url> [dir]`, `gitjet init [dir]`.
- Per-repository data in `.git/gitjet/`, never visible in the work tree.
- Release binaries for Windows (x64, ARM64), macOS (Apple Silicon, Intel) and Linux (x64, ARM64,
  static), install scripts for PowerShell and `sh`, Scoop and Homebrew templates.

#### Changes and commit

- Changes tab: changed files grouped into Merge Conflicts, changelists and
  Unversioned Files, flat list or directory tree, path filter, staging indicators (fully,
  partially, not staged), diff preview in Local, Unstaged and Staged modes.
- Changelists (named groups of changed files): create, rename, describe, delete, set active, move files; stored per
  worktree.
- Stage and unstage files, directories or whole changelists; stage all, unstage all.
- Partial staging screen: stage, unstage or discard single lines or whole hunks, also for
  untracked files.
- Commit dialog: message editor with subject-length counter, message history (last 50, `Ctrl+P` /
  `Ctrl+N`, searchable list), drafts kept between openings, amend, sign-off, GPG/SSH signing,
  author override, commit of exactly the selected files or changelist.
- Commit checks: configurable commands that run before committing, with their output and
  "commit anyway".
- Commit and push: opens the push dialog after a successful commit.
- Rollback of selected files and "Rollback all".
- Add unversioned files to `.gitignore`, delete unversioned files.
- Shelve the selection or stash all changes from the Changes tab.

#### Diff viewer

- Fullscreen diff viewer with a file list, unified and side-by-side layouts, word-level and
  syntax highlighting, ignore whitespace, adjustable context, whole-file view, next/previous change
  across files (`n` / `N`, `F7` / `Shift+F7`), fuzzy file filter, sideways scrolling and mouse
  support.
- Open the file in your editor at the caret line; jump to annotate, file history and local
  history from any diff.
- Compare with a branch, tag or any revision (against the work tree, since the merge base in
  either direction, or directly), compare two files, show all local, staged or unstaged changes.

#### Log

- Commit graph with ref labels, relative or absolute dates, your own commits in bold, and paging
  for large histories.
- Filters: branch (all, `HEAD`, any branch or tag), user (including yourself), date presets and
  since/until, paths, text in messages or in diff content (`-S`), first-parent only, no merges.
- Details pane with the full message, parents, author and committer, refs and changed files, with
  per-file diff, annotate at revision, file history and compare with local.
- History operations: checkout revision, new branch or tag here, cherry-pick and revert (one or
  several marked commits), reset (soft, mixed, hard, keep), undo last commit, edit commit message,
  interactively rebase from here, compare with previous, with local, or two marked commits.
- Go to a commit by hash, branch, tag or revision expression; copy hashes and paths to the
  clipboard through OSC 52.

#### Branches and remotes

- Branches tab with Recent, Favorites, Local and Remote sections, upstream ahead/behind and
  "gone" markers, name filter, and the commits of the selected branch compared with the current
  one.
- Checkout of local and remote branches, with smart checkout (stash, checkout, unstash) and force
  checkout when local changes are in the way.
- New branch dialog with "Checkout branch" and "Overwrite existing branch", rename, safe delete
  with force-delete fallback, remote branch deletion, favorites.
- Merge into current (merge, `--no-ff`, squash, fast-forward only), rebase current onto selected,
  checkout and rebase onto current.
- Compare with current and show diff with the working tree; set and unset upstream.
- Background fetch, pull (merge, rebase, fast-forward only) and Update Project (fetch, then rebase
  or merge, configurable).
- Push dialog listing the commits and files to push, with force-with-lease, push tags, set
  upstream and change target.
- "(in terminal)" variants of Fetch, Pull and Push for credential and SSH prompts.

#### Interactive rebase

- Rebase editor: pick, reword, edit, squash, fixup, drop, reorder, reset, search, commit diff,
  warnings for pushed commits and merges, plan validation.
- Palette shortcuts for interactive rebase, squash last N commits and reword commit; continue,
  skip and abort; rebase status menu.

#### Conflicts

- Conflicts tab with a badge; gitjet switches to it automatically when an operation stops on
  conflicts.
- Per-file resolution: accept yours or theirs, mark resolved, edit externally, resolve by
  deleting, compare yours with theirs or with the base; accept yours or theirs for all files.
- Continue, skip and abort for merge, rebase, cherry-pick, revert and `git am`.
- 3-pane merge resolver (Yours / Result / Theirs) with per-change accept yours, theirs, both or
  base, undo, apply all non-conflicting changes, external editing of the result and save options.
- Whole-file "choose a version" screen for binary files and delete/modify conflicts.

#### Stash, shelf and patches

- Stash: create (message, include untracked, keep index), apply and pop (with restore index),
  drop, clear, new branch from stash.
- Shelf: shelve selected files (optionally keeping them in the work tree), unshelve
  all or selected files, unshelved state and clean-up, rename, delete, export as patch.
- Patches: create from local changes or from a commit, apply plain diffs or mailboxes after a
  preview; continue, skip and abort `git am`.

#### Files, blame and history

- Files tab: project tree of tracked and untracked files with status colors, fuzzy filter and
  content preview.
- Annotate (blame) with age colors, commit diff of a line, annotate previous revision, commit
  details, find, go to line and jumps between blocks of the same commit.
- File history that follows renames, directory history, and history for selected lines
  (`git log -L`).
- Show a file at any revision, compare a file with any revision, restore a file from a revision.

#### Local history

- Automatic background snapshots of changed files, independent of commits, with labels, per-file
  and timeline views, diff against the current file, revert to a snapshot and automatic pruning.

#### Pull requests

- Pull Requests tab. See [docs/pull-requests.md](docs/pull-requests.md).

#### Repository

- Tags (lightweight and annotated, push, delete local and remote, checkout), remotes (add, edit
  URL, push URL, rename, remove, fetch, prune), worktrees (add, open, remove, force remove,
  lock/unlock, prune), submodules (init, update, sync, add, deinit, open), ignore rules
  (`.gitignore` and `info/exclude`, check a path, list ignored files) and common Git config
  values (repository and global).
- Repository switcher for the parent repository, worktrees, submodules, nested and recent
  repositories; clone and init from inside the app.

[Unreleased]: https://github.com/kashari/gitjet/compare/v0.3.5...HEAD
[0.3.5]: https://github.com/kashari/gitjet/releases/tag/v0.3.5
[0.3.4]: https://github.com/kashari/gitjet/releases/tag/v0.3.4
[0.3.3]: https://github.com/kashari/gitjet/releases/tag/v0.3.3
[0.3.2]: https://github.com/kashari/gitjet/releases/tag/v0.3.2
[0.3.1]: https://github.com/kashari/gitjet/releases/tag/v0.3.1
[0.3.0]: https://github.com/kashari/gitjet/releases/tag/v0.3.0
[0.2.0]: https://github.com/kashari/gitjet/releases/tag/v0.2.0
[0.1.9]: https://github.com/klajdishark/gitjet/compare/v0.1.1...v0.1.9
[0.1.8]: https://github.com/kashari/gitjet/releases/tag/v0.1.8
[0.1.7]: https://github.com/kashari/gitjet/releases/tag/v0.1.7
[0.1.6]: https://github.com/kashari/gitjet/releases/tag/v0.1.6
[0.1.5]: https://github.com/kashari/gitjet/releases/tag/v0.1.5
[0.1.4]: https://github.com/kashari/gitjet/releases/tag/v0.1.4
[0.1.2]: https://github.com/kashari/gitjet/releases/tag/v0.1.2
[0.1.1]: https://github.com/klajdishark/gitjet/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/klajdishark/gitjet/releases/tag/v0.1.0
