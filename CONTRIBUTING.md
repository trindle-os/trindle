# Contributing

Thank you for being interested in Trindle. It is free software and you are free to use it, change it and fork it under the terms of the [licence](LICENSE).

## Reporting a bug

Report bugs at [trindle.buildmorphic.com/report](https://trindle.buildmorphic.com/report) and ask questions on the [Buildmorphic community](https://trindle-community.buildmorphic.com).

A useful report says:

- what you did,
- what you expected,
- what happened instead,
- your Trindle version and the computer you use.

The ring has a **Report a problem** button that writes this up for you. It shows exactly what the report holds, blanks out your name and home folder, and sends nothing by itself.

## Changes to the code

Pull requests are welcome on GitHub. Open an issue first, or say in the pull request what it fixes or adds, so nobody builds something that cannot be taken.

- Keep one change to a pull request, small enough to read in one sitting.
- Run `cargo test --release` and `cargo clippy --release -- -D warnings` before you send it. Each pull request is checked by them again.
- Sign the contributor agreement before your change can be taken. See "Contributor agreement" below.
- The maintainers read your change, and when it is taken, put it into Trindle's own working copy and publish it from there, so the history here stays one line. Your change is credited to you in that commit with a Co-authored-by line.
- A change is taken when it matches how Trindle is built, described in [docs/how-trindle-is-built.md](docs/how-trindle-is-built.md). One that goes another way is declined with a reason, and forking Trindle for that is welcome.

## Contributor agreement

Every contributor signs the [contributor copyright assignment](CLA-v1.md) once. It is an assignment: you give the copyright in what you contribute to the Maintainer named in that file. That keeps the whole of Trindle under one owner, who may change its licence, including to a proprietary or commercial-only one, without asking contributors. You may still use your own contribution as you like. It covers code, tests, documentation, translations, images and sounds sent as a pull request, a patch, or a file returned through a review sheet. Plain bug reports, issues, questions and ideas are not covered and need no agreement.

To sign:

1. Open your pull request.
2. A check posts a comment asking you to sign. Reply with the exact sentence it gives.
3. The check records your GitHub username, your GitHub account number, the date and time, and the pull request number. You do not sign again for later pull requests. A check in another Trindle repository may ask once more; that repeats the agreement and changes nothing.

If you contribute for a company or a university, or your employer may own what you write, read Part B of [CLA-v1.md](CLA-v1.md) first. Your employer signs it, or gives you written permission.

If you are under 18, do not sign. Report bugs and ideas instead.

Your GitHub username, account number and the date are kept on a public branch. When a change is taken, your name and email are made public in the Co-authored-by line.

## Security problems

Report these privately. See [SECURITY.md](SECURITY.md).

## Building and testing

The steps are in the "Building it" section of [README.md](README.md). Run `cargo test --release` before you send anything.

## Contact

[distro@trindle.org](mailto:distro@trindle.org)
