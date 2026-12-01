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
`55048672a6a06975ea8b588e2d4e93f374581cda` (merged PR #188). Its exact official
`codeload.github.com/the-omega-institute/mathesis/tar.gz/<revision>` archive was
downloaded on 2026-12-01: 11,035,197 bytes, SHA-256
`1746a603982324a29c04be8ff8d50d73bbd9aa2a573f65b6e5491fa26db05161`.
The selected native installer, shared preflight, guide, workflow and resource
source members matched the clean donor at that revision. The layer's runnable
asset CI checks out the same commit and Rust 1.95.0.

Relative to the previous `3e1873a…` pin, both workflow templates and both pinned
Lean environment profiles have identical bytes. Keep their existing hashes;
workflow revision placeholders resolve to the current core during installation.
The lock additionally binds the three current core guides exported by
`paper-init` and `paper-prepare`. Setup checks those actual exports and preserves
different existing owner files through its conflict path. Upgrading an installed
registry or guide requires owner maintenance; this pin does not rewrite authored
targets, original proposal/audit packets, proof evidence or book pins.

The published engineering reference remains Chrono Harness template **v0.1.9** at
`7c8b0875776262b7004401285bac738c83e284df`, with official existing-project
adapter **v0.1.59** at `707bdb974fb34b35e4e0c8ff571d10dec0f72d41`. Its locked
runner-only installer, answers and Mise assets retain their existing bytes.
The native catalog producer uses this core's `paper-registry` / `paper-validate`
shared preflight; source, mathematical admission, exact proof and original receipt
authority remain in the existing core protocol. See [HARNESS.md](HARNESS.md) for
first use and the current-core acceptance commands.
