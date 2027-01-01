<p align="center">
  <img src="apps/web/public/favicon.svg" alt="" width="56" height="56" />
</p>

<h1 align="center">Lanjut</h1>

<p align="center">
  Lanjut is a free, open-source, ATS-friendly résumé and cover letter builder that runs in your browser.
  <br />
  <a href="https://lanjut.org"><strong>Build your résumé at lanjut.org</strong></a>
</p>

## What is Lanjut?

Lanjut is a free resume builder, also called a CV builder, that needs no account. Each résumé has real text, in reading order, under standard headings, for an Applicant Tracking System (ATS). An ATS is the software that many companies use to collect and read job applications. Your résumés stay on your device, and the code is open source under AGPL-3.0.

## What you can do

- Write your résumé in a form or directly on the page.
- Choose one of twenty templates, then change its fonts, spacing, and colors.
- Write cover letters that share the contact details and the look of your résumé.
- Import a PDF résumé, and download your work as PDF, Word (.docx), or plain text.
- Track your job applications, and compare a job description with your résumé.
- Keep a separate profile, with its own résumés, for each kind of job.
- Work offline, in English, Indonesian, French, Spanish, German, Brazilian Portuguese, or Simplified Chinese.

[All features](docs/features.md) describes each one.

## Your data stays with you

Lanjut saves your résumés, cover letters, and job applications in your browser, on your device. It never sends them to a server. If you clear the site data, you lose them, so download a backup from the profile menu first. The [privacy page](https://lanjut.org/privacy) lists each time the site contacts a server.

## Run it locally

You need two tools:

- [Git](https://git-scm.com)
- [proto](https://moonrepo.dev/proto), which installs the versions of moon, Node, and pnpm that this repository uses

Run these commands:

```bash
git clone https://github.com/rimzzlabs/lanjut.git
cd lanjut
proto install
pnpm install
pnpm dev
```

Open `http://localhost:4321`. The app needs no database, no account, and no environment variables.

[Development](docs/development.md) describes the code, the scripts, and the tests.

## Documentation

| If you want to                       | Read                                         |
| ------------------------------------ | -------------------------------------------- |
| Learn what Lanjut can do             | [Features](docs/features.md)                 |
| Compare the templates                | [Templates](docs/templates.md)               |
| See what changed for you as a user   | [Changelog](https://lanjut.org/changelog)    |
| Work on the code                     | [Development](docs/development.md)           |
| Send a change                        | [Contributing](CONTRIBUTING.md)              |
| Learn the architecture and its rules | [AGENTS.md](AGENTS.md)                       |
| See each change in the code          | [CHANGELOG.md](CHANGELOG.md)                 |
| Report a security problem            | [Security policy](SECURITY.md)               |
| Find any other document              | [Index of the documentation](docs/README.md) |

## License

Lanjut uses the [AGPL-3.0-only](LICENSE) license. Copyright © 2026 Lanjut Contributors.

The third-party fonts use the SIL Open Font License 1.1. [Fonts](apps/web/FONTS.md) lists each font with its source and license.
