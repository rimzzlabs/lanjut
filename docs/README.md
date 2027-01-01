# Lanjut documentation

This page lists the documents of Lanjut by reader. To run Lanjut on your computer, read the [README](../README.md#run-it-locally).

## For people who use Lanjut

- [Features](features.md): everything that Lanjut can do, by task.
- [Templates](templates.md): the twenty templates and the gallery.
- [Guides](https://lanjut.org/guide): how to write an ATS-friendly résumé, with a full example.
- [Privacy](https://lanjut.org/privacy): what stays on your device, and each time the site contacts a server.

## For developers

Start here:

- [Development](development.md): the two layers, the repository layout, the tech stack, and the scripts.
- [Contributing](../CONTRIBUTING.md): branches, commits, pull requests, and releases.
- [AGENTS.md](../AGENTS.md): the architecture rules and the code conventions.
- [design.md](../design.md): the design system.

Then read the document for the part that you change:

- [Export validation](export-validation.md): the checks that prove that a parser can read each export.
- [Schema migrations](schema-migrations.md): how a saved résumé or cover letter moves to a new version.
- [Offline web app](offline.md): the service worker, its cache, and its rules.
- [One editing window](multi-window.md): how two windows share one résumé with no lost edit.
- [Desktop feedback endpoint](desktop-feedback.md): what the desktop app sends, the answers, the limits, and how to turn it on.
- [Markdown dialect](markdown-dialect.md): the Markdown that the code mode writes and reads.
- [Fonts](../apps/web/FONTS.md): the source and the license of each font.

## The two changelogs

[lanjut.org/changelog](https://lanjut.org/changelog) tells people who use Lanjut what is new, in plain words. [CHANGELOG.md](../CHANGELOG.md) tells developers which commits are in each release, and release-please writes it.
