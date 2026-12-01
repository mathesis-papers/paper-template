# Mathesis paper template

One repository for one exact Mathesis paper version. This template has no selected paper or public books. The pinned upstream examples remain in `books/` for local reference and are hidden from every publication command.

Authors can start from the [Mathesis LaTeX manuscript template](docs/layer-mathesis/MANUSCRIPT.md) for papers and short notes. Our own short notes use it as their default reference; sections and length follow the mathematical argument.

Start an executable Lean workspace with pinned Mathlib and trusted proof CI:

```sh
bash docs/layer-mathesis/mathesis harness-setup --repository OWNER/PAPER --branch main
```

[Runnable harness, exact source admission and tests](docs/layer-mathesis/HARNESS.md) ·
[Contribute a proof with your editor or AI · 提交证明](docs/layer-mathesis/CONTRIBUTE.md).
One main theorem is optional; a paper may have multiple targets. Trureturing is
an optional pinned profile. The included Lean demo is a non-credit engineering
test, separate from the research registry.

The upstream books template supplies the machinery; the Mathesis layer supplies the publisher adapter and the [enforced four-zone layout](docs/layer-mathesis/LAYOUT.md).

Use [the publisher pipeline](docs/layer-mathesis/PIPELINE.md) to import a public projection with `bash docs/layer-mathesis/mathesis fill`. It creates the paper record, one bilingual content skeleton and a generated paper README. Upgrade with `tbook template update`; keep preparation run records outside the repository.
