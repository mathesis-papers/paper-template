# Contribute a Lean proof · 提交 Lean 证明

1. Pick a ready target. Read its exact statement, source and mathematical value. Written results ask for formalization. Open questions accept a proof or disproof. [Mathesis task pool and contribution leaderboard](https://mathesis-omega-research.apps.chrono-ai.fun/formalizations?view=list)
2. Fork the paper repository. Add `lean/proofs/<id>/Solution.lean` and any Lean helpers under `lean/proofs/<id>/Modules/`. Import `Target` and prove `wishpool_solution : wishpool_target_prop` or `wishpool_disproof : ¬ wishpool_target_prop`. Run `mathesis-proof-harness paper-prepare . <id>` from the repository root to prepare the local workspace.
3. Open one PR for that target. Read the check on your PR head and follow its link to the original evidence. A successful fixed-target proof check qualifies the contribution for Mathesis credit under the board's policy. The repository's merge settings govern when the proof lands.

1. 在总任务榜选择一项可参与的命题，阅读确切命题、原文出处及数学意义。书面结果需要形式化证明，原文开放问题可提交证明或反证。[Mathesis 总任务榜与贡献榜](https://mathesis-omega-research.apps.chrono-ai.fun/formalizations?view=list)
2. Fork 论文仓库。新建 `lean/proofs/<id>/Solution.lean`，辅助 Lean 文件放在同一命题的 `Modules/` 中。导入 `Target`，证明 `wishpool_solution : wishpool_target_prop` 或 `wishpool_disproof : ¬ wishpool_target_prop`。在仓库根目录运行 `mathesis-proof-harness paper-prepare . <id>`，准备本地工作区。
3. 每个 PR 只提交一项命题的证明及辅助文件。查看 PR 最新提交上的检查及原始凭据。通过固定命题证明检查的贡献可按总榜规则计入，合并遵循论文仓库设置。

## Enable proof support · 启用证明支持

Run these commands from the root of your paper repository. In a Mathesis
template, select the paper before installing proof support. Set
`MATHESIS_HARNESS_REV` to the full admitted harness commit, `PAPER_REPOSITORY`
to the GitHub owner and repository name, and `PAPER_BRANCH` to its protected
default branch. Independent authors use the same commands in their repositories.

在论文仓库根目录运行以下命令。使用 Mathesis 模板时，先选定论文，再安装证明支持。
`MATHESIS_HARNESS_REV` 填已审定的工具完整提交，`PAPER_REPOSITORY` 填 GitHub
所有者及仓库名，`PAPER_BRANCH` 填受保护的默认分支。外部作者可在自己的仓库运行同样的命令。

```sh
cargo install --locked --git https://github.com/the-omega-institute/mathesis \
  --rev "$MATHESIS_HARNESS_REV" mathesis-proof-harness
mathesis-proof-harness paper-init . "$PAPER_REPOSITORY" "$PAPER_BRANCH" \
  "$MATHESIS_HARNESS_REV" mathlib
```

The command installs an empty registry, pinned Lean and Mathlib files, and
the workflows for fixed-target checks and original receipts. Use the paper's
existing protected-branch rules for the `Mathesis paper proof` check. The
`trureturing` profile optionally supplies the pinned prepared library for
proofs and helpers. Shared requests and upstream export are optional.
[Native commands and protocol](https://github.com/the-omega-institute/mathesis/blob/develop/docs/contract/36-paper-target-contributions.md)

安装生成空命题清单、固定的 Lean 和 Mathlib 环境、命题检查和凭据工作流。在论文仓库现有分支保护
规则中使用 `Mathesis paper proof` 检查。可选的 `trureturing` 配置为证明及辅助文件提供
固定的上游库。公共请求与上游导出均可选。

Keep `lean/targets.json` and `lean/targets/<id>/Target.lean` in the paper
repository. Register real targets with immutable source locations and hashes,
bilingual statements and significance, and their source kind. Set the optional
`primary` field to one existing target ID to highlight it. Admit the exact
statement only after independent source correspondence and pinned elaboration.
Keep statement, source binding, environment and workflow changes in owner
maintenance PRs. Ready proof PRs go through fixed CI without another statement
review. The global board publishes the checked proof or disproof, contributor,
PR, CI run and original receipt when the evidence is available. A checked
negation of a written result flags a conflict with the source for review.

在论文仓库维护 `lean/targets.json` 和 `lean/targets/<id>/Target.lean`。每项命题须有
固定原文位置及哈希、双语命题及数学意义，并标明原文类别。可用 `primary` 指向一项已有命题。
经独立核对原文并在固定环境中验证命题后，再开放证明贡献。命题、原文绑定、环境及工作流由维护者
单独更新。符合规范的证明 PR 通过固定 CI 后即可取得贡献资格。原始凭据可用后，总榜会展示证明或
反证、贡献者、PR 和 CI 运行记录。书面结果的反证通过检查后，会标明与原文的冲突，供维护者复核。
