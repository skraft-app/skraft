# Contributing to Skraft

Thank you for your interest in Skraft. The project is at an early stage, and the best
way to help is to **open an issue** rather than a pull request.

## Issues first

A clear bug report or a well-described need is worth more to us than a patch. A good issue explains
what happens, how to reproduce it and, if you have found it, where it comes from. We credit the
people who report the problems we fix.

- **A bug:** open an issue with your Skraft version, your system, the steps to reproduce it and,
  if you can share it, the file that shows it. GitHub does not accept `.skraft` files, so compress
  yours into a `.zip` first: Skraft opens it as it is.
- **An idea or a new tool:** describe what you are trying to do and what gets in your way, before
  any solution.
- **A security problem:** do not open a public issue, follow [SECURITY.md](SECURITY.md).

## Pull requests

Please do not open a pull request unless we have agreed on it in an issue. Otherwise, we will
probably close it, even if the code is good, and make the change ourselves:

- Writing the code is rarely the hard part. We also use AI tools, so a generated patch saves us
  little time. What we lack is what you see when you use Skraft on your own projects.
- Each change has to fit the design of the whole app, which often means rewriting it.

The rest of this page is for pull requests we have agreed on, and for anyone who builds Skraft.

## Build and test

The Rust toolchain is pinned by `rust-toolchain.toml`: rustup installs it on the first build. On
Linux, install `libwayland-dev` and `libxkbcommon-dev` first. To run the tests, install
[cargo-nextest](https://nexte.st): CI uses it too, and it runs each test in its own process.

```sh
cargo run --bin skraft           # the desktop app, from the debug build
cargo build --workspace
cargo nextest run --workspace    # the tests
scripts/build-web.sh             # the browser version, into dist/web
```

Always build and test with `--workspace` rather than `-p <crate>`: a single crate unifies the
dependencies' features differently and rebuilds the kernel from scratch. The debug build is
optimised enough to use, so there is no need for `--release` to try something.

A pull request must pass these checks, which CI runs on Linux:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo nextest run --workspace --locked
```

The off-screen rendering tests skip themselves on a machine without a GPU.

## Conventions

- **Language.** Code comments and documentation are in English.
- **User-facing texts** live only in the catalogs, `locales/fr.yml` (the reference) and
  `locales/en.yml`, with the same keys; the other languages are caught up before a release
  ([docs/ui/texts.md](docs/ui/texts.md#catching-up)). Never write them as literals in the code, and never end
  them with `…`: the code appends it.
- **Tool names.** Action tools are named by an infinitive verb (« Copier en ligne », « Unir »),
  drawing tools by what they make (« Boîte », « Prisme »).
- **Tools ported from [OpenCutList](https://github.com/lairdubois/lairdubois-opencutlist-sketchup-extension)**
  copy its interaction (states, picking, previews, keys), not only its algorithm.
- **Performance is part of the design.** Measure what you change where it matters, with a
  benchmark or a timing test.
- **Design documentation.** [docs/](docs/README.md) describes the present state, one page per
  topic. A change of design updates its page in the same pull request; a structuring decision
  and its alternatives go to `docs/decisions/`.
- **Changelog.** `CHANGELOG.md` is written when a version is tagged: leave it out of your pull
  request.

## Licensing of contributions

Skraft is under the [GNU General Public License v3.0 or later](LICENSE). By submitting a
contribution, you confirm that you have the right to do so and that it is licensed under the same
terms.

If your contribution includes code from another project, say so in the pull request, check that
its license is compatible with the GPLv3 and keep its copyright notice. Do not copy from
SolidCraft's `ui-kit`, `look` and `theme` crates: their brand license does not allow reuse in
another program.
