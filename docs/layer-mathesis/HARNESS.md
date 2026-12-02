# Executable paper Lean workspace

Use this repository's **Use this template** button, clone your new paper
repository, and run setup at its root. Existing paper repositories install the
Mathesis layer through their existing `tbook template update` interface first.
Rustup, a system C linker, Git, curl and tar are needed for the core checker;
the existing layer launcher can bootstrap Rustup when Cargo is absent and
build its own small native adapter. The native setup installs the exact Rust
1.95.0 minimal toolchain through Rustup if missing. Setup downloads a
SHA-256 checked archive of the exact published Mathesis core commit and builds
its locked `sdk/proof-harness` package once in `.cache/`. It does not install or
build Lean, Mathlib, Trureturing, Docker or media tools locally.

```sh
bash docs/layer-mathesis/mathesis harness-setup --repository OWNER/PAPER --branch main
bash docs/layer-mathesis/mathesis check --layout-only
```

This standalone route needs no Mathesis catalog `paper.json`, book mapping or
publication metadata. The installed `lean/targets.json` file establishes layout
ownership of `lean/` and the two exported proof workflows. Layout checks enforce
the existing file boundaries; registry presence does not validate target contents,
source correspondence or proofs. An empty registry remains `research_ready: false`.
Catalog selection still requires the publisher's paper record, and
`check --complete` still rejects a workspace without a selected paper.

The installed [Mathesis consistency workflow](../../.github/workflows/layer-mathesis-check.yml)
builds `docs/layer-mathesis/native/Cargo.toml` with `cargo build --locked --jobs 1`
and runs `mathesis check --layout-only` on a standalone host. All tracked paths
go through the layout rules, including new and moved files. With a selected
paper it runs `mathesis check` and `./tbook check` for the record and the book.
The source repository runs the template regression suites and checks the layer
release inventory. Each opted-in host's installed `paper-proof.yml` verifies
proof submissions using its fixed core and admitted target.

When the launcher bootstraps repository-private Rust, later wrapper calls restore
that same `.cache/mathesis-rust/` environment automatically, including calls that
reuse a cached or supplied layer binary. The parent shell needs no PATH or
profile change. An already available caller Cargo keeps its existing environment.
Repeat the same setup command from a new shell to replay installation; authored
paper files remain unchanged. The launcher does not bootstrap Rust on a layer
cache hit or in explicit checker-binary mode.

This creates real `lean/environment/lean-toolchain`, `lakefile.toml` and
`lake-manifest.json`, the native `lean/targets.json` registry, concrete
`.github/workflows/paper-proof.yml` and `paper-publish.yml`, the core's current
`lean/README.md`, `PROPOSITION.md` and `PROOF_SUBMISSION.md`, and a selected
Chrono Harness tool configuration under `lean/engineering/`. It also installs a
complete Lake demo at `lean/demo/`, with `Target` and `Solution` library targets.
The Mathlib-only
profile is independent of Trureturing. For a new installation that needs the
already prepared library, add `--profile trureturing`; this uses the core's
exact library revision and module declaration. Neither profile changes the
upstream book's `trureturing.lock.json`.

If you already have a clean tools checkout at the exact `core.revision` in
[harness.lock.json](harness/harness.lock.json), pass
`--checker-source /absolute/path/to/mathesis`. Setup checks its HEAD and clean
status before using the existing locked package. It never clones, commits,
pushes, creates repositories or changes GitHub settings. Conflicting existing
files cause setup to stop before writing the overlay. Reruns preserve registry
targets, authored proofs, source records and receipts; policy upgrades require
owner maintenance. An installed empty registry is only installation success.

If that exact clean checkout already supplied a built checker, also pass
`--checker-binary /absolute/path/to/mathesis-proof-harness` before the delegated
`paper-…` command. This explicitly trusts the caller's tool binary; the checkout
must still match the locked revision, and both paths must be outside the paper.
Setup still compares its exported environment, workflows and guides to the locked assets.
This mode performs no Cargo build, download or toolchain installation. Ordinary
builds honor `CARGO_TARGET_DIR`; without it they use the paper's `.cache/`.
For example, from the paper root:

```sh
bash docs/layer-mathesis/mathesis harness-setup --repository OWNER/PAPER \
  --checker-source /absolute/path/to/exact-clean-core \
  --checker-binary /absolute/path/to/mathesis-proof-harness
bash docs/layer-mathesis/mathesis harness \
  --checker-source /absolute/path/to/exact-clean-core \
  --checker-binary /absolute/path/to/mathesis-proof-harness paper-prepare . TARGET_ID
```

## From the manuscript to a public target

The [machine-readable stages](harness/stages.json) name the actual authorities,
schemas, commands and evidence at every step. They describe the existing
protocol and are not a second task, proof or credit registry. A real target
needs its original manuscript member at a full ancestral Git revision, exact
source bytes/hash, full definitions, domains, quantifiers, assumptions, values,
conclusions, boundaries, nonvacuity and mathematical use. A known written
result and a genuinely open question have different `kind` values. One target
may be `primary`; any number of other named targets may remain open.

The Rust [`paper-pipeline` in mathesis-papers/catalog](https://github.com/mathesis-papers/catalog/blob/cabfee7a8cbf617f676ee9477f52ad83d149b606/docs/PAPER_PIPELINE.md)
reads the complete manuscript and appendices, inventories the main theorem,
useful lemmas and explicit open questions, and obtains a separate whole-source
audit. Supported candidates then enter its existing one-target-at-a-time
preparation and independent audit. Each target carries the full definitions,
domains, quantifiers, assumptions, conclusions, boundary cases, nonvacuity and
mathematical use described in [the proposition standard](PROPOSITION.md).

Start with a source-selection JSON following the catalog's
[`mathesis.whole-paper-input.v1` schema](https://github.com/mathesis-papers/catalog/blob/cabfee7a8cbf617f676ee9477f52ad83d149b606/contracts/whole-paper-v2.schema.json#L21):
repository, branch, exact base revision, every manuscript/appendix member's
revision/path/SHA-256, authors and prior credit. The theorem inventory is produced
from those complete sources; the input does not ask for hand-written theorem
briefs. With the catalog's two admitted native binaries available, this read-only
entry works from the paper root:

```sh
export MATHESIS_PROOF_HARNESS_BINARY=/absolute/path/to/mathesis-proof-harness
export MATHESIS_CATALOG_CONTROL_BINARY=/absolute/path/to/mathesis-catalog-control
"$MATHESIS_CATALOG_CONTROL_BINARY" paper-pipeline resources --whole-paper
"$MATHESIS_CATALOG_CONTROL_BINARY" paper-pipeline plan \
  --input /absolute/path/to/whole-paper-input.json --paper-repository "$PWD"
```

The catalog binary and source-selection file are supplied separately; template
setup installs the paper workspace and its pinned checker, not the catalog.
Use the linked catalog instructions for `run`, `status`, `resume` and protected
publication. The plan uses the catalog's admitted checker; that executable is
separate from the checker's version pinned in an individual paper registry.
New plans use the V2 whole-paper resources, proposal, audit and
handoff contract while their source-selection input remains v1. The original
inventory, raw proposal/audit bytes and dependency-aware candidate handoff remain
in the pipeline's ledger. Per-target original packets are staged under
`owner-maintenance/ID/lean/preparation/ID/` for the paper owner's maintenance PR;
after admission the paper repository owns `lean/preparation/ID/proposal.json`
and `audit.json`. Incomplete sources retain a precise preparation gap.

The template's pinned core is `7f5206515b35c1a57609f388aa4e51fbe54191d6` (merged
PR #196). Its shared `preparation-check` JSON interface provides the
`paper-registry` and `paper-validate` actions consumed by the native catalog
producer. The latter prepares a source/audit-bound maintenance candidate with
`admitted: false` and `proof_credit: false`; protected owner admission and pinned
elaboration still belong to the existing authorities. These are core preflight
actions, not extra `paper-…` CLI commands or a template-owned validation policy.
The delegated layer command remains limited to the existing paper CLI.

The following are executable core commands, using the pinned native package:

```sh
bash docs/layer-mathesis/mathesis harness paper-source-review . FULL_REVISION TARGET_ID
bash docs/layer-mathesis/mathesis harness paper-targets . FULL_REVISION /absolute/absent/target-output
bash docs/layer-mathesis/mathesis harness paper-prepare . TARGET_ID
```

Target extraction checks original Git source and exact target/profile bytes.
Run `paper-elaborate TARGET_OUTPUT PREPARED_WORKSPACE OUTPUT/elaboration.json`
on the configured Linux validation resource. The exported fixed workflow does
this in its pinned image, including the closed-Prop guard. The owner admits
the exact source/audit/policy in protected maintenance; its PR identity belongs
in `review.evidence.owner_pull_request`. The existing receipt publisher
preserves actual default-branch elaboration as a release, and the existing
Mathesis catalog discovers compatible paper registries and original evidence.
The book landing panel reads that same registry. A new repository still needs
the existing catalog's paper/source intake; setup alone cannot publish it into
the global pool. No shared request registration or library export is required.

## Prove a target with your own tools

Choose a ready target from the paper's registry or the global task pool, read
its source and value, and use your editor or your own AI. Optional
`harness paper-prepare . ID` creates a Lake editor workspace linked to
`lean/proofs/ID/Solution.lean` and helper modules. Its first starter is unfinished;
replace it completely. Open one ordinary proof-only PR against this paper's
protected default branch. Local Rust/Lean is optional for this route; the real
**Mathesis paper proof** check appears on the exact PR head.

The unchanged core workflow reads the immutable base, plans one affected target,
and runs Lean, Comparator and NanoDa in an offline unprivileged container. A
different theorem, changed target/policy/environment, proof hole or new axiom
cannot obtain a proof receipt. Source/target/CI maintenance remains owner work.
The publisher retains original plan, kernel report, receipt, contributor and
run/attempt/artifact identity before compatible discovery and eligible credit.
See [proof submission](PROOF_SUBMISSION.md) for proof and helper module names.

For configured automatic merge on a new installation, add `--auto-merge` to
setup. This records `auto_merge: true` in the initial native registry; it does
not alter repository protection. The existing publisher only merges the exact
checked head after provider-confirmed strict, up-to-date protection requires
**Mathesis paper proof** and all other configured gates pass. The Actions token
must have the existing policy's read/merge permissions. A protection failure
leaves original evidence preserved and the PR unmerged; use the exported
receipt recovery inputs to retry. Ordinary proofs need no repeated mathematical
approval after source/policy admission. Existing required book checks remain.

## Engineering tools and template acceptance

The engineering reference is **Chrono Harness template v0.1.9** at
`7c8b0875776262b7004401285bac738c83e284df`. The official existing-project
Copier adapter is **v0.1.59** at
`707bdb974fb34b35e4e0c8ff571d10dec0f72d41`, the same adapter generation already
adopted by Mathesis core. The runner-only assets were actually rendered from
that fixed recipe with `copier==9.19.1`, `features=[harness]`, pinned installation,
and business workflow/roadmap/instruction/release generation disabled. The
installer and Mise download/checksum projections are original rendered bytes.
Repository/branch answers are filled during native setup. The selected runner
version and both platform SHA-256 values are in the tracked Mise configuration;
`harness.lock.json` binds the complete payload. No rule refresh or extra
formal-verification project is required by this layer.

After installing Mise, the actual official setup interface is:

```sh
mise -C lean/engineering trust
mise -C lean/engineering run harness-setup
# Run this line from the paper root; Mise executes in lean/engineering/.
mise -C lean/engineering exec -- chrono-harness run-command-v1 < lean/engineering/paper-layout.json
```

The declaration resolves the installed layer relative to `lean/engineering/`.
The runner emits a JSON header followed by stdout/stderr; inspect the header's
`exit_code`. A zero runner process code by itself does not establish the inner
command's success. For an adapter update, run the official Copier update from
the engineering directory, preserving the paper's answers, then review the
generated diff. This namespaced adoption keeps upstream-managed root guides,
book machinery and existing business CI intact. Upstream tool formalization
and tool behavior remain their owners' responsibility.

The real `.lean` [demo](harness/demo/Target.lean) is a labeled, non-credit
integer binomial identity. Its complete solution uses `ring`; the failing
starter, wrong theorem and weakened target are separate files. The demo never
enters the production registry, catalog or publisher. On a machine selected for
Lean development, `cd lean/demo && lake exe cache get && lake build Solution`
builds this exact demo; setup itself does not run those commands. The demo
uses the same pinned independent Mathlib resources even when the paper opts
into Trureturing. Native integration tests
materialize an isolated synthetic Git fixture, use the actual core installer,
source audit and planner, and reject mixed proof/target edits. They require a
caller-supplied exact core binary and make no network/Lean calls:

```sh
export MATHESIS_TEST_PAPER_HARNESS=/absolute/path/to/pinned/mathesis-proof-harness
export MATHESIS_TEST_PAPER_HARNESS_SOURCE=/absolute/path/to/exact-clean-core
cargo test --locked --manifest-path docs/layer-mathesis/native/Cargo.toml --test harness_assets --jobs 1
```

The source checkout must be clean at the locked core revision, outside the paper
repository. The caller explicitly trusts that binary as built from that source;
the tests reuse setup's source/binary checks. They
compare installed and prepared guides to the exact core snapshots, exercise both
shared preflight actions with source/audit/target failures, and preserve the
existing exact-target, maintenance, tampering and optional-library checks. The
standalone layout regression copies the actual installed template inventories
and repository front into a fresh directory, calls `harness-setup` with the real
supplied checker, then invokes the native `check --layout-only` CLI. Both profiles
must preserve original template files, authored proof/source files, registry and
environment pins on repeat setup. Uninstantiated proof paths, workflow conflicts,
unknown files, debris and unregistered publication files must still fail. To
replay a pristine published template snapshot instead of the candidate inventory,
set `MATHESIS_TEST_PAPER_TEMPLATE` to its existing local root; the test creates no
catalog metadata and performs no download or tool installation. Run only this
regression with the existing source/binary inputs:

```sh
cargo test --locked --manifest-path docs/layer-mathesis/native/Cargo.toml --test harness_assets --jobs 1 \
  real_core_setup_from_pristine_template_owns_standalone_layout_and_preserves_inputs -- --nocapture
```

For the composed engineering route, prepare the same exact core source/binary
and a precompiled Mise **2026.12.0**, then explicitly opt in:

```sh
export MATHESIS_TEST_MISE=/absolute/path/to/prepared/mise
export MATHESIS_TEST_HARNESS_EVIDENCE=/absolute/external/ci-artifact-directory
cargo test --locked --manifest-path docs/layer-mathesis/native/Cargo.toml --test harness_assets --jobs 1 \
  real_engineering_first_use_reports_inner_layout_success -- --exact --ignored --nocapture
test -s "$MATHESIS_TEST_HARNESS_EVIDENCE/real-engineering-first-use/receipt.json"
```

This ignored fixture copies the actual template inventory, calls native
`harness-setup` with the explicit checker source/binary, checks the pinned Mise
version with `mise -C <engineering-dir> version`, runs the official shipped
`lean/engineering/` Mise installer and feeds the unchanged `paper-layout.json`
to `chrono-harness run-command-v1`. It requires outer process success, framed
inner `exit_code: 0`, exact stdout/stderr byte counts and the actual layout-success
body. It verifies the installed runner against the shipped platform hash,
engineering working directory, unchanged child `HOME`, absent `paper.json`, empty
target registry, `research_ready: false`, and repeat preservation of authored
source/proofs and every installed pin. Setup uses the prepared native executables;
the fixture invokes no Cargo, bootstrap, Lean or model. The official installer
may download only its selected pinned runner.

Use the `version` subcommand for this probe: Mise 2026.12.0 recognizes the
`--version` shortcut only as its sole argument, so combining it with `-C` prints
Usage and exits before the installer runs.

Mise config, data, cache, state, temporary storage, system paths and trust are
scoped to disposable fixture directories through `MISE_*`; no global trust or
configuration is written. Original process outputs, framed bytes and the fixture
inventory are retained before assertions. The passing non-credit receipt is
written only after every assertion. Ordinary native tests do not select this
fixture or install external tools.

Only `the-omega-institute/mathesis-paper-template` opts in through the existing **Runnable
paper harness assets** job in `layer-mathesis-check.yml`, reusing that job's native
target and pinned Core 550 checkout. The job verifies the official Mise Linux
archive hash from the [2026.12.0 release](https://github.com/jdx/mise/releases/tag/v2026.12.0),
requires the receipt to reject a zero-test filter, and uploads original evidence
even on failure. Paper repositories keep the existing ordinary tests without
this download. This candidate needs a fresh remote run; source/static checks
alone do not establish composed runtime acceptance.

The clean-parent replay test reuses the caller's installed Rust homes and release
target through one stable repository-private layout. Its parent PATH retains
real host utilities and the system C linker and excludes Cargo, Rustup and rustc.
A one-time setup prepares the checker under those private home aliases in the
same shared target. This fixture preparation may compile: Cargo fingerprints
include lexical registry source paths, so the CI build under global Rust homes
does not establish a warm private-user cache. The test records that preparation
separately; it does not count it as a user replay.

After preparation, fresh parent processes clear the environment and exercise
cached and supplied layer binaries with `MATHESIS_LAYER_NO_BUILD=1`, repeat setup
without `--checker-binary`, and delegate `paper-prepare` to the actual pinned
core. All calls keep the same private homes, cached core source path and target;
the parent needs no manual Rust environment changes. Every replay must compile
no crates, preserve Cargo fingerprint bytes and invocation timestamps, and
preserve the prepared checker's bytes and mtime. The test also
checks authored/admitted bytes, workspace links and unchanged installed toolchains.
It creates no second toolchain or target cache. Prepare the locked Rust toolchain
and release checker first, as in the existing CI job. To run only this regression:

```sh
cargo test --locked --manifest-path docs/layer-mathesis/native/Cargo.toml --test harness_assets --jobs 1 \
  clean_parent_replays_private_rust_through_cached_and_supplied_runtimes -- --nocapture
```

The owned **Runnable paper harness assets** job builds and tests this same pin.
Results previously obtained with `3e1873a…` do not accept this pin; rerun the
current-core tests and the existing CI gates. No current-core runtime, kernel or
CI acceptance is inferred from the static asset comparison.

The real kernel test is opt-in on the caller's prepared **Linux**
Lean/Comparator/NanoDa resource, under its existing sandbox configuration:

```sh
export MATHESIS_TEST_LEAN_WORKSPACE=/opt/lean-workspace
export MATHESIS_TEST_HARNESS_EVIDENCE=/absolute/external/ci-artifact-directory
cargo test --locked --manifest-path docs/layer-mathesis/native/Cargo.toml --test harness_assets --jobs 1 \
  demo_kernel_accepts_exact_proof_and_rejects_wrong_statement -- --ignored --nocapture
```

This verifies the exact demo through `paper-plan`, `paper-verify` and
`paper-aggregate`, requires original kernel evidence for success, and requires
rejection of the wrong statement. It does not call `paper-publish`. Without
the supplied binary the regular live replay tests explicitly skip; the ignored
kernel test fails if its required inputs are absent. Passing static checks,
rendering the adapter, empty-registry elaboration and the non-credit demo do
not establish source-faithful research admission or completion of the full
proposition-to-publication goal.
