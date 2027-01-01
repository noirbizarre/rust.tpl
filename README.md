<h1 align="center">rust.tpl</h1>

<p align="center">
  <strong>
    Base stack for Rust projects, as a
    <a href="https://github.com/noirbizarre/git-tpl">git-tpl</a> template
  </strong>
</p>

---

```bash
git tpl init https://github.com/noirbizarre/rust.tpl
```

Renders mise, prek, git-cliff, gh-ship, CI and publication into a repository —
new or existing — and keeps them updatable with `git tpl update`.

## What it renders

| | |
|---|---|
| **Toolchain** | `mise.toml` + `rust-toolchain.toml`, every tool pinned by `mise.lock` |
| **Hooks** | `prek.toml`: fmt, actionlint, typos, Commitizen with Emotional |
| **Rust lint** | Clippy through `mise lint` and CI, separate from commit hooks |
| **Tests** | nextest + llvm-cov, documentation tests for libraries, `.config/nextest.toml`, Codecov with per-OS flags |
| **CI** | `ci.yaml` (hooks, 3-OS tests, PR-only debug Build matrix, `gh ship validate`, optional MSRV check) |
| **Changelog** | `cliff.toml` — Conventional Commits, emoji sections, no `v` tag prefix |
| **Release** | gh-ship: `ship.yaml`, `prepare-release.yaml`, `publish-release.yaml` |
| **Docs** | optional Zensical site + `docs.yaml` deploying to GitHub Pages |
| **Crate** | `Cargo.toml` metadata, `[profile.release]`, a `thiserror`/`miette` skeleton, a `clap` CLI with coloured help, `miette-console` diagnostics and a `--color` option that both follow for binaries, optional `cargo-binstall` metadata |
| **Snapshot tests** | optional `insta` dev-dependency and a `mise snapshots` task |
| **Man pages** | optional `build.rs` (clap_mangen + clap_complete) and a `mise man` task |
| **Archive** | optional `<crate>_<tag>_<asset>.tar.gz` per Unix target in the native package layout (`bin/`, `share/doc`, man pages, completions, `lib/systemd/user`), built reproducibly, and a systemd user unit skeleton |
| **Packaging** | optional Homebrew formula / AUR `-bin` PKGBUILD, each with its own release-triggered workflow |

With GitHub Actions debug logging enabled, coverage reports and raw LLVM profiles
are uploaded as per-OS `coverage` artifacts retained for seven days, including when
tests or report generation fail, so the available coverage data can be downloaded
for local diagnosis. Enable debug logging when re-running a workflow to collect
these artifacts. Diagnostic uploads are best-effort: an upload failure does not
fail CI or block coverage uploads to Codecov.

## Project shapes

One answer, `kind`, picks what the project builds, and everything else follows
from it. The default is `library+binary`, which is what this template
rendered before `kind` existed.

| `kind` | Renders | Does not render |
|---|---|---|
| `binary` | `src/main.rs`, `src/cli.rs`, `src/error.rs` (private to the binary), `tests/color.rs`, CLI dependencies, per-target release assets, binary packaging | `src/lib.rs`, any public library API, an explicit `[lib]` |
| `library` | `src/lib.rs`, `src/error.rs`, a release workflow that only publishes to crates.io | `src/main.rs`, `tests/color.rs`, CLI modules and dependencies (`clap`, `miette-console`, `console-colors`), `bin_name`, `targets`, `man_pages`, `archive`, `service`, `homebrew`, `aur`, `[[bin]]` |
| `library+binary` | both, with the binary a thin CLI over the library | |
| `workspace` | a virtual manifest with `[workspace.package]` and `[workspace.dependencies]` | a root `src/`, root targets and anything binary-specific |

Cargo's automatic target discovery is used wherever it is enough: no `[lib]`
is ever rendered, and `[[bin]]` only when `bin_name` differs from `crate`.

## Questions

Answered at `init`, stored in `.config/git.tpl.toml`, reused on every update.

`crate`, `description`, `owner`, `author`, `copyright_holder`, `copyright_year`,
`kind`, `keywords`, `categories`, `msrv`, `msrv_version`, `publish`, `docs`,
`docs_accent`, `logos`, `mbx`, `insta`.

Only asked when the shape contains a binary (`binary`, `library+binary`):
`bin_name`, `bin_feature` (`library+binary` only), `man_pages`, `archive`, `service`, `targets`, `homebrew`,
`homebrew_tap`, `aur`, `rolling_prerelease`.

Projects rendered before `kind` existed carry `workspace = true|false` in
`.config/git.tpl.toml`; `git tpl update` shows a migration note explaining how
to set `kind` instead.

Saved `kind = "library-and-binary"` answers are automatically migrated to
`kind = "library+binary"` on update. Explicit CLI and answer-file input must use
the current spelling.

A few of these deserve a note:

- **Identity defaults** prefill interactive prompts from the project and Git
  configuration:
  - `crate`: `remote.name`, falling back to `dir.name`.
  - `owner`: `remote.owner`, then Git `github.owner`, then the OS login name
    (`user.name`).
  - `author`: Git `user.name`.
  - `copyright_holder`: the resolved `author` answer.
  - `copyright_year`: the current UTC year (`now.year`).

  This template requires git-tpl 0.20.1 or newer.
  Machine-seeded defaults only apply to interactive prompts. Noninteractive
  use (`--defaults`, including template tests) must explicitly supply `crate`,
  `owner`, `author`, and `copyright_year`, as well as `description`.
  Accepted answers are recorded and reused on updates, so the copyright year
  stays at its initial value rather than advancing automatically.

  `copyright_year` is now a string, as required by git-tpl's machine-seeded
  defaults. On update, git-tpl automatically converts saved integer year answers
  to strings and saves the converted answer in `.config/git.tpl.toml`; no manual
  quoting is needed. Explicit answer files must supply a string year.

- **`bin_feature`** names a Cargo feature that gates the binary, such as `cli`.
  It is empty by default, which always builds the binary. When set, the binary
  gets `required-features`, its dependencies become optional, and every rendered
  build, test, run and install command enables the feature. Depending on the
  library then never compiles clap. Users install the binary with
  `cargo install <crate> --features cli`.

- **`insta`** adds [insta](https://insta.rs) as a dev-dependency (a workspace
  dependency for `workspace`), the `mise snapshots` review task and the matching
  `.gitignore` rule. It is off by default. Other test helpers have no question
  because they need no setup: add them with `cargo add --dev`.

- **`targets`** is a `multi_choice` over `data/targets.toml`, which also carries
  the runner, asset name, `cross` flag and executable extension each target
  needs in the PR and publication matrices.

- **`categories`** is a multiselect of zero to five slugs, including nested
  categories, fetched live from the [crates.io API](https://crates.io/api/v1/category_slugs).
  Binary-containing shapes default to `command-line-utilities` and
  `development-tools`; other shapes default to `development-tools`.
  This requires git-tpl 0.17.0 or newer for `max_choices` enforcement;
  the development tool lock includes this support.

Category answers are TOML arrays, for example:

```toml
categories = ["command-line-utilities", "development-tools::cargo-plugins"]
```

Use `categories = []` for no categories. Before updating an existing project,
convert its CSV `categories` answer in `.config/git.tpl.toml` to an array.
CLI overrides retain git-tpl's comma-separated multiselect syntax, for example
`--answer categories=command-line-utilities,development-tools`.

Rendering and template tests require network access to crates.io, even when
categories are supplied, because git-tpl validates membership against the live
catalogue. Noninteractive rendering and updates need `--trust` or an applicable
git-tpl trust policy. API failures stop rendering; there is no bundled fallback.

### Logos (optional)

The `logos` multi-choice defaults to `[]` (no artwork). Select **Wordmark
(logo.svg)**, **Icon (icon.svg)**, **Raster Wordmark (logo.png)**, or **Raster Icon
(icon.png)** in any combination. For example:

```toml
logos = ["wordmark", "icon"]
# Or use raster artwork:
# logos = ["raster-wordmark", "raster-icon"]
```

Replace the selected placeholders under `docs/images/` with your artwork. The
README and documentation landing page select the first available asset in this
order: `logo.svg` → `logo.png` → `icon.svg` → `icon.png`. With none selected, they
show only the project heading. A wordmark replaces
the visible project-name heading; an icon accompanies it. The documentation
header and favicon prefer `icon.svg`, then `icon.png`; with neither, Zensical's
defaults apply. Logos are independent of the `docs` option so README branding
also works without a documentation site.

### Mr Boxington (optional)

Answer `mbx = true` to enable [Mr Boxington](https://mr-boxington.jdx.dev/)
through mise's native Rust `mr_boxington` option (mise 2026.9.2+). The default is
off; all project shapes can opt in. Mise installs the latest prebuilt
mbx, retaining the template's stable Rust channel, rustfmt and clippy. Existing
consumers must preserve their own Rust version and tool options when merging.

Mise tasks have mbx built in: use `mise build` or `mise test` without an extra
mbx prefix. `mise exec -- cargo build` and `mise exec -- cargo nextest run`
also work. Activated shells and mise shims also wrap Cargo; installing mbx
alone does not. Explicit toolchain selections and dtolnay's GitHub Actions
rustup default are preserved at runtime while the install request stays stable
and lockable. Mise may install stable and its declared components if missing.

The feature replaces sccache and rust-cache in CI with the Mr Boxington GitHub
Action. Its default target payload includes Cargo outputs and downloads;
successful main pushes save, while all PRs only restore to avoid expensive
archive creation and cache-budget churn. PR-only cross jobs can restore compatible
baselines but do not populate caches of their own. Publication
uses the action's local backend without shared compiler outputs. Existing local
compiler wrappers keep precedence; inspect them before enabling an override.
Remote services and editor setup require separate configuration. Automatic cache
collection follows the developer's global mbx policy or mbx's bounded defaults;
machine-specific budgets belong in `~/.config/mbx/config.toml`. Managed target
placement stays disabled, so ordinary worktree targets are outside those budgets.
Generated CONTRIBUTING.md covers retention, cache-hit verification, private-state
cleanup, optional test scheduling and undo.

Dev and test profiles use `debug = "line-tables-only"` to reduce artifact storage,
link time and build IO while keeping line-number backtraces. Check/Clippy and
nextest need different compiler outputs; unchanged repeats can reuse their own
outputs, but switching between them can still require compilation.

### Windows build storage

Generated CI tests, PR builds and release builds share a Windows-only composite action at `.github/actions/setup-windows/`.
It is rendered only when Windows is a supported platform.
It disables Defender on the disposable runner, configures ReFS build storage and exports `TAR_OPTIONS` once for the job.
An ordinary directory on the volume is linked at the checkout's `target/`, keeping coverage, test reports and release staging
paths intact while excluding protected volume metadata from Cargo-cache traversal. Windows cache steps dereference that
junction on save and preserve it on restore; a pre-build check rejects a restore that replaces it with an ordinary directory.
The dynamically allocated volume has a 64 GB logical ceiling, but its actual growth still needs free space on the host disk.
The setup action exports native Windows `TMP`, `TEMP` and `TMPDIR` paths to a separate `test-temp` directory on ReFS.
All subsequent steps and their child processes inherit this temporary storage, outside cached build outputs.
Toolchains and mise bootstrap before storage setup: mise's installer must not rename files across volumes.
Cargo caches initialize afterward so their post hooks finish before the Dev Drive is dismounted.
The template's own Windows smoke jobs exercise x64 and ARM runners with both cache backends, including archive round trips.

### Development prereleases

Opt in with `rolling_prerelease = true`. Successful main-push CI builds and publishes
raw release binaries at `releases/download/development/<crate>_development_<asset>`
(with `.exe` for Windows), plus `SHA256SUMS` and the same configured Unix archives/man pages as stable releases.
PRs build every selected
target in debug mode without publication credentials or artifact uploads; superseded PR runs are cancelled.

Main skips CI's PR-only Build matrix. The `prerelease` job calls
`publish-release.yaml` with `ref: github.sha`; publication depends only on its release build.
It has two jobs: an optimized build matrix
that stages final filenames, then one publisher with shared packaging, checksums and uploads.
Both matrices use `matrix.build` objects and short platform labels such as `linux-amd64`.

CI runs of main are independent: each push is tested without waiting for the previous one.
Only the `prerelease` job queues, so an older commit cannot overwrite a newer prerelease.
GitHub keeps a single pending job in that queue: when several pushes arrive during a
publication, only the latest one is published next.

Every checkout uses the recorded run SHA. gh-ship dispatches on the version tag with
a qualified ref such as `refs/tags/0.1.2`; main CI passes its run SHA for prereleases.
For manual housekeeping, select main in Run workflow and leave ref blank: the run's
recorded SHA is rebuilt even if main advances.

Set the optional repository variable `PRERELEASE_NAME` to change the rolling channel's
tag, release name and filename label; it defaults to `development`. Use a single
Git-valid tag/filename component without spaces, slashes or `#`. The URLs above show the default.

Both workflow entry points accept only `ref`. `.github/ship.yml` opts into gh-ship 0.6's
`release.publish_input: ref`, which dispatches stable releases with a qualified tag ref.
gh-ship owns the stable draft-release lifecycle. Prereleases use `gh release view` or
`gh release create`; both channels upload with `gh release upload "$TAG" dist/* --clobber`.
Both channels use the selected `gh_ship_token_mode` credentials. The development release
never becomes Latest or publishes to crates.io. With App or PAT authentication,
Homebrew/AUR automatically run on stable `released` events, with manual tag-based
reruns available to maintainers.

Downloads are mutable and asset replacement is not atomic. Verify checksums,
retry mismatches during updates, and record the source SHA from release notes and the rolling tag.
Pin a stable release for immutable downloads. A binary's package version still
comes from Cargo.toml. After all uploads succeed, a conditional step moves the rolling channel tag
to the published binaries' source SHA.

This draft proposal is being trialled independently in Bee before upstream acceptance.
Bee uses its existing reduced-debug `ci` profile for PR builds; the template uses
the dev profile with line-table debug information. Main release builds use the
same optimized settings.

### Release authentication

`gh_ship_token_mode` selects `app` (the default) or `token`, matching python.tpl.
App mode uses the `release` environment's `APP_CLIENT_ID` variable and
`APP_PRIVATE_KEY` secret. Install the App with Contents, Actions, Pull requests
and Issues read/write permissions. gh-ship refreshes its orchestration tokens,
and preparation uses `gh ship sign` for a verified release commit.

Token mode uses the optional `SHIP_TOKEN` PAT from the `release` environment,
falling back to `github.token`. A fine-grained PAT needs Contents, Actions,
Pull requests and Issues read/write permissions; a classic PAT needs `repo` and
`workflow` scopes. To use the default token, enable **Allow GitHub Actions to
create and approve pull requests** in repository settings and organization policy.
Release PRs and branch pushes made with the default token do not trigger CI;
use a PAT when those runs are required. Token mode does not automatically sign
preparation commits, since `gh ship sign` requires a bot token and fails with a PAT.
Releases created with the default token also do not trigger Homebrew/AUR workflows;
use a PAT for automatic packaging updates or dispatch those workflows manually.

## What it does not render

Deliberately left to each project: `gh` extension packaging, artwork
(`icons`/`social`) tasks, and architecture-guard hooks.

With `archive` on, the Homebrew formula and the AUR `-bin` package install from
the tarball instead of the raw binary, which is how they get man pages,
completions and the service unit. The raw binaries are published either way
(cargo-binstall and `gh` extensions fetch them by name). Man pages and
completions come from `build.rs` when `man_pages` is on; a project that
generates them another way (a `completions` subcommand, say) adds a step to
`publish-release.yaml` filling `stage/man` and `stage/completions` before the
archive step, and the archive picks them up.

OS packaging is opt-in rather than out of scope: the `homebrew`/`aur`
questions render a formula/PKGBUILD skeleton and the workflow that keeps it
current on every release, but creating and owning the tap repository or the
AUR account itself is still the project's own work.

`aur_package_name` sets the complete AUR package name, defaulting to
`{{ crate }}-bin`. Override it when the crate name is already occupied on AUR;
this leaves the executable and release asset names unchanged. The default
package provides and conflicts with the crate-named source package. Overrides
infer neither relationship: add any required dependencies or file conflicts
below the PKGBUILD's project-specific marker. Changing the answer also changes
the PKGBUILD directory; preserve project-specific additions when integrating
that rename into an existing project.

## Project-specific additions

`mise.toml`, `prek.toml` and `Cargo.toml` end with
project-specific section markers. Add below them. Global mise tools belong
between `# --- begin project-specific tools ---` and
`# --- end project-specific tools ---` inside `[tools]`; task-only tools belong
on their tasks below the footer. Git's 3-way merge keeps these additions across
template updates; the markers document ownership rather than special merge rules.

`Cargo.toml`'s `[dependencies]` are seeded once and then abandoned by the
template — Dependabot bumps them weekly in every consumer, and a template that
propagated its own versions would conflict with every one of those PRs.

## Working on the template

```bash
mise lint             # git tpl lint -D warnings, actionlint, typos
mise test             # git tpl test: every case, in full — see below
mise test:write       # re-record every case's snapshot
mise render minimal   # render one case into a scratch directory, for a look
mise render full
mise check:tasks DIR  # are any task names shadowed by a mise builtin? (manual use)
```

Two layers, cheapest first.

`git tpl lint` asks whether the template is a valid *template* — see its own
`-D warnings` rationale in `mise.toml`.

`git tpl test` asks whether each case renders *what it should*, and whether
the result actually works. `[expect]` and `snapshot = true` cover the first;
each case's own `[commands]` covers the second, rendering it into a sandbox
and running `mise test`, `prek -a` and `gh ship validate` against it —
There is one case per project shape (`binary`, `library`, `minimal`/`full` for
library + binary, `workspace`). `workspace` runs `mise build` instead of `mise test` and stubs a member crate
first, since an empty workspace has nothing else to build.

CI (`.github/workflows/ci.yaml`) calls this directly, once: `mise run test`.

### The cases are also the answer files

The `tests/*.toml` cases are read twice: by `git tpl test`,
which uses `[answers]` and `[expect]`, and by `--answers-from`, which reads the
`[answers]` table and ignores the rest. One file, so the runner and the render
tasks cannot drift onto different inputs.

### Updating a snapshot

```bash
mise test:write                  # re-record every case's snapshot
git diff tests/__snapshots__      # review it — a generated project's own diff
```

`--write` never blesses a broken case: `[expect]` still runs and still fails.
Review the diff, then commit it alongside the template change that caused it.

Snapshots were deliberately not committed here before git-tpl 0.9.0: this
template renders a `mise.toml` `.gitignore` negation that used to break
snapshot read-back — see
[git-tpl#51](https://github.com/noirbizarre/git-tpl/issues/51), fixed in 0.9.0.

### Snapshots and prek's workspace mode

A recorded snapshot is a full rendered project, so it carries its own
`prek.toml`. prek's workspace mode auto-discovers *any* `prek.toml` in the
tree and runs it as an independent nested project (`prek list` shows one per
case) — which means, left unchecked, `prek run --all-files` would run generated
project hooks against frozen recordings that aren't projects to lint or
rewrite.
`.prekignore` at the repository root stops that, and also keeps these files
out of this repository's own hooks — no per-hook `exclude` needed. See
[prek's workspace mode docs](https://prek.j178.dev/workspace/) if a hook ever
starts running against `tests/__snapshots__/` again.

### The mise shorthand hazard

`mise <task>` is shorthand for `mise run <task>`, and a builtin subcommand of
the same name wins it **silently** — `mise fmt` formats `mise.toml` and says
nothing about the task it shadowed. That is why the rendered tasks are `format`
rather than `fmt`, and `cli` rather than `run`.

mise's own documentation warns that new subcommands can claim a name in any
release, so `mise check:tasks DIR` asks the installed mise which names are
taken (`mise help <name>` exits 0 only for a builtin or an alias) rather than
comparing against a list written down here that would go stale. Manual use,
against a `mise render` output.

### Conditional files

A path segment that renders **empty** skips the entry, and that is git-tpl's
only whole-file include mechanism. Where the `{% endif %}` goes decides whether
it works, and getting it wrong produces a real file rather than an error:

```text
{% if docs %}docs.yaml{% endif %}                 ✅ renders to nothing
{% if docs %}docs{% endif %}.yaml                 ❌ renders to `.yaml`
{% if docs %}zensical.toml{% endif %}.jinja       ✅ renders to nothing
```

The third looks like the second and is correct, because the `.jinja` suffix is
stripped from the path *before* the segments are rendered — so for a template
file the suffix is already gone by the time the conditional collapses, and for a
verbatim file it is not. Both forms are in `template/`.

`git tpl lint` reports the middle one as `tpl::lint::degenerate_path` and knows
not to flag the third. Before it existed, one gated file produced `.yaml` in
silence; two produced a collision that named them both, which is the only reason
it was ever caught.

### The `${{ }}` hazard

git-tpl renders with stock MiniJinja delimiters, so GitHub's `${{ … }}` is
inside the templating language's syntax. Two rules follow:

1. **Prefer verbatim workflows.** A file not named `.jinja` is copied
   byte-for-byte, so its `${{ }}` is never at risk. A job that is merely
   optional does not need to be one: `ci.yaml.jinja` carries the MSRV job behind
   `{% if msrv %}` and wraps the rest in `{% raw %}`, which is what keeps it one
   `CI / MSRV` check rather than a workflow of its own.
2. **A `.jinja` workflow wraps every GitHub expression in `{% raw %}`,** or
   escapes it as `${{ '{{' }} … {{ '}}' }}`. Forgetting is silent:
   `${{ github.ref }}` resolves to `$` and the YAML stays valid.

`git tpl lint` enforces the second as `tpl::lint::foreign_expression`, checking
every occurrence rather than merely that a raw block was opened somewhere, and
recognising the escape idiom. It replaced a hand-written prek hook that did
neither, missed `cliff.toml.jinja` — also Tera-bodied — entirely, and once
shipped inert.

## License

MIT — see [LICENSE](LICENSE).
