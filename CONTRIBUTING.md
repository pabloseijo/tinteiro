# Contributing

## One-time setup

```sh
git config core.hooksPath .githooks
```

This enables two local checks: no direct commits to `main` or `develop`, and Conventional Commits on every subject line.

## Branching model (Git Flow)

| Branch | Created from | Merges into | Purpose |
|---|---|---|---|
| `main` | — | — | Released code only. Every commit on it is tagged `vX.Y.Z`. |
| `develop` | `main` | — | Integration branch. Always builds and passes tests. |
| `feature/<name>` | `develop` | `develop` | One feature or fix at a time. |
| `release/X.Y.Z` | `develop` | `main` and `develop` | Stabilisation: version bump, changelog, last fixes only. |
| `hotfix/<name>` | `main` | `main` and `develop` | Urgent fix to a released version. |

Rules:

1. Nobody commits directly to `main` or `develop`.
2. Keep a feature branch small and short-lived. If it lives for more than a few days, split it.
3. Update the branch from `develop` with `git rebase develop` before opening the pull request.
4. Merge into `develop` with `git merge --no-ff` (or the pull request "Merge" button) so each feature stays visible in history.
5. Delete the branch after the merge.

## Commits

[Conventional Commits](https://www.conventionalcommits.org/): `<type>(<scope>): <summary>`, summary in the imperative, at most 72 characters.

Types: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`. A breaking change adds `!` after the scope. Explain the *why* in the body when it is not obvious.

One logical change per commit. A commit must build and pass the tests on its own.

## Code standards

- **Definition of done:** it compiles without warnings, `cargo clippy` and the frontend linter are clean, formatting is applied, tests cover the new behaviour, and documentation is updated.
- **Tests first for pure logic:** the log parser, the BibTeX parser, the label index and the SyncTeX reader are tested against real outputs kept in `tests/fixtures/`. A bug fix starts with a test that reproduces it.
- **Design:**
  - Domain logic is pure and has no I/O. File system, processes and the window system live behind adapters.
  - Depend on small traits, not on concrete tools. A compiler backend is one implementation of a `Compiler` trait.
  - Prefer composition over inheritance and plain functions over classes.
  - Add an abstraction when there are two real users of it, not before.
- **Errors:** return typed errors; never swallow them. Show the user an actionable message, log the technical detail.
- **No data loss:** writes are atomic (temporary file, then rename).

### Comments

- Code says *what*; comments say *why*: a constraint, an invariant, a workaround and its reason.
- Do not restate the code, narrate a diff or leave commented-out code. Git remembers.
- Public APIs get doc comments (`///` in Rust, TSDoc in TypeScript). Internal code gets none unless it needs the *why*.
- A `TODO` must point to an issue.

### Languages

Code, comments, commit messages and documentation are in English. User-facing text is never hard-coded: it lives in the translation catalogs (`gl`, `es`, `en`), with English as the source and fallback. A change that adds a string adds it to all three catalogs.

### Public repository hygiene

- Never commit personal paths, documents, credentials or other people's projects. Test projects are small and written for this repository.
- Dependencies must have licences compatible with this project's licence; check before adding one.

## Repository protection

`.github/rulesets/protect-main-and-develop.json` is the GitHub ruleset that enforces the branching rules on the server. For `main` and `develop` it blocks deletion and force pushes, requires a pull request with resolved conversations, requires the three CI jobs to pass on an up-to-date branch, and allows only merge commits (no squash or rebase), which keeps each feature visible in history. To apply it: Settings, Rules, Rulesets, New ruleset, Import a ruleset.
