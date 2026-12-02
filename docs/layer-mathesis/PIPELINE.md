# Publisher and conversion pipeline

For paper-owned proof contributions, use [CONTRIBUTE.md](CONTRIBUTE.md), the
[useful-proposition admission worksheet](PROPOSITION.md) and the
[exact-proof CI contract](PROOF_SUBMISSION.md). Owners admit complete source-bound
targets once; contributors use Git/their own AI and a proof-only PR to that paper.
The existing Rust harness and receipt publisher supply verification and evidence;
Mathesis aggregates the global pool and eligible credit. Shared requests are an
optional source for new independent paper targets; historical request-backed work
keeps its canonical authority. The book publication/evidence gates below remain
separate. No book-layer pin update can turn a paper receipt into a frozen GID.

An existing collection may be migrated to authored reading with the catalog's
local native collection-promotion preparation command. Mathesis layer 0.7.0 retains
its publisher-owned `versions/vN/` snapshots using
`.mathesis/collection-history.json`. The source commit and every original byte
are preserved, along with root PDF/source URLs and old language reading links.
The catalog's `book_works` control must change with publication; do not let a
scheduled collection refresh replace the authored tree. Historical downloads
are separate from the current paper mapping and establish no proof coverage.

The publisher selects one exact public CC-BY-4.0 collected-paper version and
renders it with the existing `sdk/catalog` snapshot/fetch/render process. The
adapter consumes that rendered `papers/<repository-name>/` directory offline.
A new repository is created from `the-omega-institute/mathesis-paper-template`; an existing
books repository can instead install the layer:

```sh
./tbook template install mathesis --source /path/to/paper-template --to main --dry-run
./tbook template install mathesis --source /path/to/paper-template --to main
```

For the published layer use `--to mathesis-<version>` instead of `main`, or omit `--to` to
select the newest stable layer release. A plain directory source takes its
working tree; a git source reads a committed ref.
The host owns its README until the publisher fills a selected catalog paper.

Run the publisher adapter with explicit paper slug and titles. These are
parameters supplied by the publisher, not placeholders to edit by hand:

```sh
bash docs/layer-mathesis/mathesis fill \
  --input /path/to/catalog-output/papers/PAPER-REPOSITORY \
  --slug PAPER-SLUG --title-zh 'PUBLISHER CHINESE TITLE' \
  --title-en 'EXACT RECORDED TITLE' \
  --repository mathesis-papers/PAPER-REPOSITORY
bash docs/layer-mathesis/mathesis check
./tbook check
```

`fill` verifies the existing generated manifest, imports every frozen record path
and the manifest byte-for-byte, fills `site.toml` and `books/<slug>/book.toml`
from `skeleton/*.in`, and creates only title headings and SUMMARYs in `zh` and
`en`. Authors, licence, date and version come from `paper.json`. The two supported
upstream reference books stay in `books/` and are hidden from publication. The
generated README preserves the hashed catalog prefix and appends the repository
guide. See [the enforced layout](LAYOUT.md). The Chinese title
must come from the publisher's selected metadata; if no translation is supplied,
the publisher can explicitly reuse the recorded title pending translation.
There are no fabricated paper or node files in the layer source template.

The adapter creates `.mathesis/book.json`, separate from catalog data:
`book`, `work`, `version`, `titles`, `stage`, `results`, `pending_claims`.
`results` maps each stable book result id to an object with `claim` (the exact
catalog node identity) and `gids` (the same ordered GID list as the environment), plus the pilot's
`comparison_verdict` (`same`, `special case`, `variant`, `none`),
`compared_public_gid` (the inspected closest public frozen declaration; null for
`none`) and `comparison_commit` (the full inspected commit, even for `none`).
These field names preserve the pilot comparison vocabulary. Do not copy pilot
verdicts across versions without reviewing the statements. The closest GID is
formalization-pool context, never added to `lean`, the lock or a green badge just
because it is nearby. A `same` row requires that exact declaration as a book Lean
citation. Every other formal result requires written-proof and an empty `gids`
list; genuinely open items stay open. The checker validates syntax, consistency
and proof presence, not the truth of the verdict or the declaration's membership
at the recorded comparison commit; review against frozen state is required.
An uncovered result may additionally carry `formalization_request` with exactly
`label` (plain English source/result name) and `url` (canonical shared issue).
This exposes the same registered request in the materials manifest, including
for unbadged remarks from a paper without a DOI. It grants no written-proof
badge, verified coverage, receipt or points. A `same` row cannot request another
proof; use the broader uncovered row for a partial source claim. If the written
proof environment also has a request, the two URLs must agree.
Each mapped environment carries `mathesis="collected:<work>:<version>:<claim>"`.
This file is book integration metadata, never a replacement for nodes or receipts.
Every catalog node must be mapped or explicitly pending; several expository
results may refer to one node only if each states its own exact relationship.

The agent job runner is an external handoff, currently stubbed: give the selected
frozen manuscript, available exact-version public Chinese/English Mathesis
explanations, current pin and imported nodes to `layer-mathesis-paper-book`; synchronize through
`layer-mathesis-paper-sync`; then use `layer-mathesis-paper-media`. Do not supply
private referee/audit findings to the explanation job. Public exposition is
version-bound and is not verification evidence (Mathesis contract §21 and
CLAUDE.md §1). If explanations are absent, the content author writes the same
bilingual story directly from the frozen manuscript in the authored editions;
there is no sidecar prerequisite or duplicate explanation task. Keep absent
outputs pending until authored and checked. The mechanical adapter itself does
not run a book-writing job or generate paper text.

The Mathesis post-build hook
adapts the existing film index for paper readers: bilingual heading, original
player and downloads, language controls, author credit and expandable exact Lean
source links. It removes template build instructions and internal book codes;
the upstream media registry, film bytes, renderer and theme remain authoritative.

The normal check permits an explicitly unfinished skeleton, reports its pending
claim count, and checks all existing mappings. When conversion and all checks
are complete, the agent removes skeleton comments, maps every claim and sets
`stage = "complete"`. Then run:

```sh
bash docs/layer-mathesis/mathesis check --complete
./tbook check
./tbook build all
```

Use upstream skills to render and review the enabled outputs in both languages,
themes and phone widths. The layer does not constrain future upstream output
formats or replace the existing build-unit/cache mechanism. The skeleton uses
`[outputs] pdf = ["academic"]`, making academic its primary and only PDF variant;
screen and print are opt-in per paper. Follow figures → visualizations → academic
Beamer when available. Produce a Slidev deck only on explicit request, through
`book-slides`; use `book-figure` and `book-viz` for the preceding steps. Academic Beamer is
conditional on an upstream implementation being available; use its published
interface when merged, without modifying this layer's upstream runtime now.

The layer check verifies title/author/version/licence agreement across paper,
CFF, book and site, exact node identity and coverage, per-edition environment ids,
claim attributes and GIDs, and every generated SHA-256. It accepts only the
quoted scalar/name CFF syntax emitted by `sdk/catalog`, not arbitrary hand-edited
YAML. `files.source.sha256` and `bytes` describe `source.archive` before unpacking;
the projection contains the unpacked `manuscript/`, so the check verifies its
individual generated hashes and does not pretend to rehash the missing archive.
`./tbook check` separately validates GIDs against frozen state. Semantic equality
of a manuscript result and a Lean statement still requires the agent's explicit
mathematical review; string/mapping checks cannot prove it.

For a later publisher refresh, import a newly rendered projection in a reviewed
paper-owned change, retaining its generated manifest unchanged. Do not rerun
`fill` over a populated paper: it refuses. Reconcile book integration metadata
with the new exact version, keep old receipts in history, then rerun both checks.
Template update does not refresh paper data or rewrite books.

The paper owner can install [paper proof support](CONTRIBUTE.md) after selecting
a paper. Treat `lean/` and the harness-exported workflows as authored
repository files. Leave them outside the generated inventory and layer sync
set during fill, refresh, template update and reconciliation. Each target
binds its own source commit and digest. A new publication version can retain
earlier source-bound targets and proof evidence without rebinding their source
or rewriting the original hashes.

On a paper release tag (`<slug>-v<catalog version>` or `v<catalog version>`),
`layer-mathesis-zenodo.yml` runs the complete check and `./tbook check`, then
prepares `build/zenodo/metadata.json`, `files.json` and an exact copy of all
catalog-generated files plus `.mathesis/generated.json`. Hashes and byte counts
in `files.json` identify the upload bytes; manuscript paths are preserved under
`files/`. This artifact contains frozen paper files, not substitute rebuilt PDFs.
It is uploaded as a build artifact only. You can prepare it locally:

```sh
bash docs/layer-mathesis/mathesis zenodo \
  --tag "$PAPER_RELEASE_TAG" --output build/zenodo
```

No Zenodo request, deposit creation, DOI registration or secret is used. A later
publisher will need `ZENODO_TOKEN` with deposit write access (sandbox and live
credentials kept separate), preserve an existing exact-version DOI, reconcile
concept DOI and deposit identity, and decide whether to update an existing deposit
or create a new version. The Zenodo–GitHub automatic release integration stays
off to avoid a second DOI authority. The payload preparation is not authorization
to publish; validate the current API contract before adding that separate step.

Native regression checks use the actual external tbook and Pandoc interfaces.
The additional real-projection replay accepts an existing rendered projection:

```sh
export CARGO_TARGET_DIR="$PWD/.cache/mathesis-native-target"
MATHESIS_TEST_UPSTREAM=/path/to/upstream-with-written-proof \
MATHESIS_TEST_PAPER=/path/to/catalog-output/papers/PAPER-REPOSITORY \
  cargo test --locked --manifest-path docs/layer-mathesis/native/Cargo.toml --jobs 1
```

The optional real-projection test prints its missing-input reason when
`MATHESIS_TEST_PAPER` is absent. Structural fixtures carry no mathematical
assertion, real admission, receipt or credit. They cannot substitute for the
caller's real current-paper replay and publication gates.

## Layout and run records (0.5.0)

[LAYOUT.md](LAYOUT.md) defines the four zones for every paper repository.
Run `mathesis tidy --dry-run` then `mathesis tidy --apply` for a legacy tree;
archive destinations must be outside the repository. Paper-sync first condenses
the statement comparison into `.mathesis/REVIEW.md`. Tidy preserves paper-record
bytes, the selected book and the two hidden upstream references. Run
`mathesis front` when integration metadata or publication routes change.
`mathesis check --layout-only` isolates the layout
check from unresolved upstream evidence gates. Preparation logs, validation
dumps, handoffs, one-off scripts and builds never enter commits.

## Material handoff (0.6.0)

The post-build adapter reads upstream `films/films.json` and the site manifest's
`formalization_requests`. It advertises only built nonempty video files and
requests used by the selected book. These extend `mathesis-materials.json`
without changing its exact paper/version identity. Request links are work
registrations, not proof receipts or live completion claims. Do not infer
coverage from a closed issue. Main-site deployment and materials discovery must
be enabled independently of paper Pages publication.

Before a model run, use the catalog's native content-plan control against the local
paper and built site. Its stable paper/source and story-dependent media keys
identify missing work. It neither executes a model nor marks content as
mathematically verified. The upstream skills remain the content producer's
instructions; the mechanical publisher still does not write a story or render
a film merely because it opened a preparation issue. The complete downstream
ownership and validation plan lives in Mathesis `docs/PAPER_PIPELINE.md`.

The story is the plain-language explanation itself, for a curious high-school
student with school algebra and no university mathematics. Reuse or improve the
same exact-version text; do not schedule separate short-guide and full-story
generations. Missing sidecars do not prevent authoring from the frozen paper.
Mathesis maintains this academic-paper editorial policy in its own layer,
independently of the upstream monograph style, while reusing upstream tools.
[REQUESTS.md](REQUESTS.md) defines shared-request source registration and handoff.
Contributors on that route develop in their own forks and send focused PRs directly
to upstream trureturing `dev` under its current rules; permitted upstream
branches are also possible. The optional Mathesis fork serves only a named
collaboration, not a required staging merge or permanent sync/CI service. The
single shared request queue, upstream freeze authority and existing independent
Mathesis receipt/points authority remain separate. Paper-sync reviews exact
version/statement correspondence using existing mapping and comparison records;
unreviewed claims remain pending/unknown. No automatic semantic binding or
GitHub-to-platform credit reconciliation is implemented by these links.

Required products are that checked bilingual story, an academic presentation and
an actual narrated video. Interactive illustrations are selected for the
mathematical content. Use `book-film` and the real film build/QA, retaining
subtitles and source claim boundaries; a skipped render is pending, not done.
Editable PowerPoint export is not currently implemented by the template.
These content-completion goals do not add a video gate to publication/display
of an otherwise eligible public paper or its existing checked materials.

The next downstream work is to activate the existing material-discovery
interface and update released consumer pins, then read back exact-version
materials. Follow with one manual exact-claim/frozen-declaration mapping and,
only for an eligible author-confirmed target, the existing independent receipt
route. These are future tasks; no deployment, receipt or points are produced by
this layer documentation. Reuse reviewed content and generate only missing
products. Do not build a second queue, renderer or admission/credit authority.

## Native runtime and caller closure (0.8.0)

The Mathesis-owned runtime is the independent Rust crate in `native/`, with its
committed `Cargo.lock`. The installed entrypoint is `bash docs/layer-mathesis/mathesis`.
Run it from the paper checkout, or pass global `--root /absolute/paper/checkout`.
The normal default is the launcher's repository; `site` always defaults to the
hook's cwd and ignores a stale `TBOOK_ROOT`. No Python adapter is selected on
errors, old layer pins or missing executables.

| Retired production path / caller | Native command and preserved behavior |
|---|---|
| `scripts/paper.py fill`; catalog publisher and serial-content preparation | `mathesis fill --input DIR --slug SLUG --title-zh TEXT --title-en TEXT --repository OWNER/REPO [--short-slug-reason TEXT]`; frozen projection/hash/CFF/node checks, collision refusal, external example archive, bilingual skeleton, academic PDF default, original publisher identity |
| `scripts/paper.py front`; authored-content and collection promotion | `mathesis front`; unchanged hashed catalog prefix, deterministic repository guide and reviewed mapping context |
| `scripts/paper.py check`; consistency, agent/preparation and release callers | `mathesis check [--complete]`, or `mathesis check --layout-only`; installed ownership manifests, complete frozen inventory, every claim accounted for, both editions' claim/GID/verdict/request mapping, sole review record and release readiness |
| `scripts/paper.py tidy`; legacy-tree repairs | `mathesis tidy --dry-run`, then `mathesis tidy --apply [--archive FRESH-EXTERNAL-DIR]`; same plan, protected records/content/machinery/history, reversible external archive and explicit owner repairs |
| `scripts/site.py` and the old embedded Python post-build bootstrap | `mathesis site [--out DIR]`; guarded hook or `--strict` for explicit emission; existing site/film output discovery, relative root redirect, deterministic `mathesis.materials.v1`, real nonempty outputs only |
| `scripts/collection_history.py` | `history` Rust module; `mathesis history --work WORK [--out DIR]` checks/copies immutable version inventories without adding coverage/credit |
| `scripts/mathesis_requests.py` | `requests` Rust module; `mathesis requests [--mapping FILE]` emits sorted deduplicated canonical issue links, with same-result duplicate proof solicitation refused |
| `scripts/media_pages.py` | `media` Rust module under `site`; preserve original players, exact source links, language controls, story and download bytes; refuse ambiguous duration/source headings |
| Layer migrations | `mathesis migrate --version VERSION`; the supported versions include `0.8.1` and `all`. Versioned external tbook ABI bridges invoke the Rust command. |
| Installed update/operator path | `mathesis update-layer [--source SOURCE] [--to REF] [--dry-run]`; delegates ownership/conflict/download decisions to the released `tbook template update --layer mathesis`, then invokes the newly installed native checker. `./tbook template install/update` also runs native migrations through its existing ABI |
| Zenodo workflow and local payload preparation | `mathesis zenodo --tag TAG --output NEW-DIR`; complete check first, exact frozen upload files and catalog README prefix, original authors/affiliations and existing DOI/concept DOI; no network deposit or secret |

`mathesis` in the table abbreviates the installed Bash entrypoint above; it does
not assume a globally installed command. The five old Python runtime modules
and their import-based tests are retired. The durable README delimiter still
contains the historical text `paper.py front`: those exact bytes are consumed
by existing catalog readers and remain a data framing contract. The legacy
hook command arrays in `native/legacy-site-hooks.json` are compared as inert
migration data; no embedded Python is executed by native production controls.

The launcher checks `runtime-identity` against the installed Cargo manifest,
lockfile, build script, embedded legacy-hook data and every runtime Rust source.
`MATHESIS_LAYER_BIN=/absolute/mathesis-layer` may supply a prebuilt binary only
with that exact identity. Otherwise the launcher builds a locked release binary,
one compiler job, under ignored `.cache/mathesis-layer/<source digest>/`.
`MATHESIS_LAYER_NO_BUILD=1` makes a missing binary fail explicitly. Concurrent
builds use a portable directory lock; an existing lock reports the wait/recovery
condition and is never guessed stale from its age.

The existing upstream container deliberately has no compiler. When Cargo is
absent, the launcher reuses or bootstraps an isolated toolchain under ignored
`.cache/mathesis-rust/`; it does not alter the user's shell profile or upstream
image. When no caller Cargo is available, each invocation restores an existing
private installation's `CARGO_HOME`, `RUSTUP_HOME` and PATH before either the
cached-runtime or supplied-runtime fast path. Thus subsequent native harness
commands inherit the same Rust environment without another bootstrap. A layer
cache miss with `MATHESIS_LAYER_NO_BUILD=1` still fails, and an explicit checker
binary still bypasses core toolchain provisioning and compilation.
The rustup 1.28.2 installer is downloaded over HTTPS and checked against
host-specific SHA-256 values in the launcher, then installs Rust 1.91.1 with the
minimal profile. Linux x86-64/ARM64 and macOS x86-64/ARM64 are supported. A C
linker is required for a source build; unsupported hosts or unavailable build
dependencies report an actionable error and can use the matching prebuilt binary.
Nothing compiles as part of a skip for an absent layer. Published runtime
artifacts, if supplied later, must be built from the admitted exact source and
retain this source-identity check; no unverified release URL is invented here.

The layer uses the **actual** upstream `./tbook check --offline`, `./tbook books`
and `./tbook requests --json` interfaces. The normal layer check invokes them;
release/production gates still run online `./tbook check` separately. Pandoc's
published JSON AST exposes chapter links and fenced-div attributes for the
additional Mathesis mapping checks. The installed engine owns parsing/evidence
policy and bilingual parity; Rust does not import its Python model or assume a
nonexistent complete-model JSON CLI. A cross-check between Pandoc and tbook's
written-proof inventories refuses an ambiguous interpretation. `PANDOC` or PATH
may select the existing executable; discovery also recognizes the binary shipped
by the existing pypandoc dependency in normal virtualenv/container locations.
Missing capabilities or unexpected schemas fail instead of dropping a check.
No Markdown/HTML renderer, Lean installation or second theorem policy is added.
Mechanical mapping checks still require a separate substantive statement review.

The change affects the two **layer-owned** workflows only: `Mathesis paper
consistency` now tests the Rust adapter and applies the same layout/identity/book
gates; `Mathesis Zenodo payload` builds Rust and prepares artifacts after the
same complete/online tbook gates. Their Ubuntu runner, triggers, permissions,
secret boundary, timeout and publication behavior are preserved. The unchanged
upstream Pages, release, template-sync and build workflows consume the native
hook through `site.toml` after migration; upstream code/CI, branch protection and
required-check names are unchanged. Catalog publisher/serial-content/hosted
callers must select the admitted layer pin and invoke this command rather than
an old `.py` path. Do not switch those source pins before the native CI and
real-projection replay pass. This layer source was compared with production
pins `11468fdb` (before history/request/media additions), `88758` (same runtime
interfaces as the current base) and current main base `7aef55e8`; the independent
unmerged layout checkout was not used or changed.

## Registration and publication addresses

`site.repo` is the existing tbook source/registration identity. A repository
rename does not migrate the exact markers in canonical request issues and
comments. The catalog keeps a complete registered identity, resolved from those
existing marker/source pairs; missing or conflicting evidence requires an owner
repair rather than a synthetic marker. Do not override `TBOOK_REPO` with a public
route to bypass that distinction.

`site.base_url` supplies the public Mathesis route. The native paper check and
materials emitter validate its repository separately through the existing root
paper or hash-owned publication snapshot for the same work and version. Thus a
historical registration can coexist with canonical repository, reading, media
and download addresses. The built manifest's `site.repo` still has to match the
configured registration/source identity. Source bytes, DOI, attribution and
extracted-manuscript/archive requirements retain their existing checks.
