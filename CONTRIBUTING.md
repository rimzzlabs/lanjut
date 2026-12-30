# Contributing to Lanjut

This page is for people who want to send a change. It describes the process from a branch to a release.

Read the product and architecture rules in [AGENTS.md](AGENTS.md) first. A change that adds structural freedom to the résumé (tables, columns, floating elements) is out of scope, and we decline it.

To report a bug, suggest an idea, or correct a word, use the [issue forms](https://github.com/rimzzlabs/lanjut/issues/new/choose) or "Send feedback" in the app.

## Before you start

1. Follow [Run it locally](README.md#run-it-locally) to start the app.
2. Read [Development](docs/development.md) for the repository layout, the scripts, and the export checks.
3. If you add a font, read [Fonts](apps/web/FONTS.md) first.

Résumé data stays in the browser of the person. No pull request can send résumé content to a server, an API route, or the Worker.

## Branches

Create your branch from `main`. Name it `type/short-kebab-description`. The `type` is the commit type of the main change:

```
feat/docx-export
fix/sidebar-scroll-containment
docs/schema-migration-guide
chore/bump-tiptap
```

## Commits

Every commit must obey two rules.

### Conventional Commits format

Each message follows the [Conventional Commits](https://www.conventionalcommits.org/) format, and commitlint checks it. Run `pnpm commit` for a guided prompt, or write the message yourself. The format is `type(scope): subject`, and the subject is fully lowercase. The permitted types are `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, and `revert`.

### Sign-off (DCO)

Every commit must have a `Signed-off-by` trailer that matches the commit author. Add it with the `-s` flag:

```sh
git commit -s -m "fix: contain editor sidebar scrolling"
```

Your sign-off certifies the [Developer Certificate of Origin](https://developercertificate.org/) (DCO). It says that you wrote the change, or that you have the right to submit it under AGPL-3.0-only. There is no other agreement to sign. The DCO check on every pull request rejects a commit with no sign-off.

If `pnpm commit` did not add the trailer, run `git commit --amend -s --no-edit`. If a whole branch has no sign-offs, run these commands:

```sh
git rebase --signoff main
git push --force-with-lease
```

### Git hooks

`pnpm install` installs the git hooks through lefthook:

- Before a commit, Biome and Prettier run on the staged files.
- commitlint checks the message.
- Before a push, `pnpm typecheck` runs.

Do not bypass the hooks with `--no-verify`.

## Before you open a pull request

Make sure that each of these is true:

- `pnpm lint` passes.
- `pnpm typecheck` passes.
- `pnpm test` passes. A change to a tested module updates its tests.
- `pnpm validate:exports` passes.
- `pnpm build` succeeds.
- The documents that the change affects are up to date. [AGENTS.md](AGENTS.md#documentation) says which document holds which fact.
- A `feat`, `fix`, or `perf` change has an entry in the changelog for people who use Lanjut. [AGENTS.md](AGENTS.md#changelog) tells how to add one.

CI runs these checks and a dry run of the Worker bundle on every pull request. All checks must pass before a merge.

Two areas need more checks, and [AGENTS.md](AGENTS.md) gives the full requirements:

- If you change an export, check the text order of the PDF, for example with `pdftotext`. Then run the file through a real ATS parser. [Export validation](docs/export-validation.md) tells how.
- If you change the shape of the résumé document, increase `CURRENT_SCHEMA_VERSION` and add a migration step in the same pull request. [Schema migrations](docs/schema-migrations.md) tells how.

## Pull requests

- We squash each pull request, and its title becomes the commit subject on `main`. The title must follow the commit format, fully lowercase, and a CI check makes sure of it.
- release-please reads these subjects to build a release, so a wrong type in the title gives a wrong release.
- Fill in the pull request template, with its checklist.
- A code owner must approve the pull request before the merge.
- If an issue exists, link it. Before a large change, open an issue first, so that we can discuss the approach.

## Releases and versioning

[release-please](https://github.com/googleapis/release-please) makes each release. Do not edit these by hand:

- `CHANGELOG.md`
- `version` in `package.json`
- `.release-please-manifest.json`

release-please takes the version and the text of `CHANGELOG.md` from the commit subjects on `main`. It then opens a release pull request. When a maintainer merges it, the site deploys.

## Code of conduct and security

The [Code of Conduct](CODE_OF_CONDUCT.md) applies to everyone who takes part. Do not open a public issue for a security problem. Report it as [SECURITY.md](SECURITY.md) describes.

## License

Lanjut uses the [AGPL-3.0-only](LICENSE) license. Your sign-off puts your contribution under the same license.
