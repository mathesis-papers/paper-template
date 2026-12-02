# Upstream release requirement

The combined template uses books template `v1.31.0` at
`6dcdb62dce8a87f7a05541cca9382d79bdf45e16`. Use
`./tbook template update --layer upstream --to v1.31.0` for the book engine.
The Mathesis layer has its own version, manifest and update command.

When upgrading an existing selected paper from 0.8.2, upstream may report a
conflict at `CONTRIBUTING.md`. Keep the publisher's original file and verify its
digest against `.mathesis/generated.json` before removing the upstream
`CONTRIBUTING.md.template-new` copy. The v1.0.0 book migration also stages the
removal of reproducible assets from Git. Review its staged changes before
committing the update.

## Earlier book baseline

Mathesis layer **0.5.0 requires trureturing-books-template ≥ 0.8.2**.
Use ordinary upstream template releases; no pull-request heads are pinned.
The combined template and first paper were upgraded with:

```sh
./tbook template update --layer upstream --to v0.8.2 \
  --source https://github.com/the-omega-institute/trureturing-books-template.git
```

The verified release is `v0.8.2` at
`85e533c20bad105dbb6999b2919bda2a6ddcb1d1`. Its managed code includes the
independent layers, written-proof results, academic Beamer decks and optional
`site.post_build` argument-array interface previously integrated from PRs
#48, #50, #51 and #55.

## Compatibility review

The release already supplies the behavior of local compatibility commit
`690ec33`: academic citations accept written-proof results, check their
associated nonempty proof, render a purple badge without a Lean verification
link, and do not assign a GID. Upstream now also renders DOI, source location
and formalization-request links in the result and ledger. The badge name and
ledger wording differ from the earlier local implementation. Coverage lives in
`tools/tests/test_written_proof.py` and `tools/tests/test_academic.py`; the
earlier local regression test is superseded by these upstream tests.

The film test sandbox also contains the local fixture correction: the cached
site configuration is replaced with `root=self.root`, so inherited post-build
hooks run in the active sandbox. No local upstream-managed patch is needed.

## Written-proof migration

Upstream 0.8.2 requires each written-proof environment, in both editions, to
include a bare `doi`, an original theorem/section/page `source`, and a canonical
`request` issue URL in `the-omega-institute/trureturing-requests`, in addition
to the associated nonempty proof. The issue must have the upstream title format
and register the consuming repository, book and result. Existing papers must
provide real provenance and registration before their checks and deck build
can pass. Never invent a request URL or alter a catalog-owned projection to
satisfy this gate. See upstream `docs/FORMALIZATION-REQUESTS.md`.

## Executable paper harness pin

The Mathesis-owned [asset lock](harness/harness.lock.json) selects admitted core
`7f5206515b35c1a57609f388aa4e51fbe54191d6` (merged PR #196). Its official
`codeload.github.com/the-omega-institute/mathesis/tar.gz/<revision>` archive was
downloaded on 2026-12-02 (11,067,489 bytes, SHA-256
`517a95be52a474bf3aed0df6e93acde04c2759e00f4b7d51f1c519d121ac5062`).
The complete native proof harness, its verifier and shared paper-origin source
matched the clean donor at that revision. Both runnable asset and kernel
acceptance CI check out the same commit and Rust 1.95.0.

The native installer exported both profiles and all three guides at the new
revision. Relative to the previous `55048672a6a06975ea8b588e2d4e93f374581cda`
pin, the workflow templates and Lean environment profiles retain their original
hashes. The exported `PROPOSITION.md` now includes the required bilingual
proposal `reading` title. The workflow revision placeholders resolve to this
core during initial installation. Setup checks the actual exports and requires
owner maintenance for differing installed registry, guides and workflow files.

Core PR #189 adds authenticated same-repository location continuity, including
`paper-location` and `paper-init-at-location` within the delegated native paper
CLI. Follow the exact owner maintenance and provider-evidence procedure in the
[core contract](https://github.com/the-omega-institute/mathesis/blob/7f5206515b35c1a57609f388aa4e51fbe54191d6/docs/contract/36-paper-target-contributions.md).
Existing target identity, source packets and original proof receipts are
preserved by that protocol. Paper owners control updates to their installed
harness workspaces and proof workflows.

The published engineering reference remains Chrono Harness template **v0.1.9** at
`7c8b0875776262b7004401285bac738c83e284df`, with official existing-project
adapter **v0.1.59** at `707bdb974fb34b35e4e0c8ff571d10dec0f72d41`. Its locked
runner-only installer, answers and Mise assets retain their existing bytes.
The native catalog producer uses this core's `paper-registry` / `paper-validate`
shared preflight; source, mathematical admission, exact proof and original receipt
authority remain in the existing core protocol. See [HARNESS.md](HARNESS.md) for
first use and the current-core acceptance commands.
