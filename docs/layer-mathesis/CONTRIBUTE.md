# Contribute a Lean proof · 提交 Lean 证明

1. Pick a ready target. Read its exact statement, source and mathematical value. Written results ask for formalization. Open questions accept a proof or disproof. [Mathesis task pool and contribution leaderboard](https://mathesis-omega-research.apps.chrono-ai.fun/formalizations?view=list)
2. In GitHub's browser editor, create or edit `lean/proofs/<id>/Solution.lean` and, if needed, Lean helpers under `lean/proofs/<id>/Modules/`. Replace `<id>` with the exact key in `lean/targets.json`. Import `Target` and prove `wishpool_solution : wishpool_target_prop` or `wishpool_disproof : ¬ wishpool_target_prop`. A helper at `Modules/Helpers/Bounds.lean` is imported as `Helpers.Bounds`. Submit only these proof/helper files, with no `sorry`, proof holes or new axioms. No local Rust or Lean build is required. See [GitHub's file-creation instructions](https://docs.github.com/en/repositories/working-with-files/managing-files/creating-new-files).
3. Open one PR for that target. Read the check on your PR head and follow its link to the original evidence. A successful fixed-target proof check qualifies the contribution for Mathesis credit under the board's policy. The repository's merge settings govern when the proof lands.

1. 在总任务榜选择一项可参与的命题，阅读确切命题、原文出处及数学意义。书面结果需要形式化证明，原文开放问题可提交证明或反证。[Mathesis 总任务榜与贡献榜](https://mathesis-omega-research.apps.chrono-ai.fun/formalizations?view=list)
2. 在 GitHub 浏览器编辑器中新建或编辑 `lean/proofs/<id>/Solution.lean`，需要时将辅助 Lean 文件放在 `lean/proofs/<id>/Modules/` 中。将 `<id>` 替换为 `lean/targets.json` 中的确切键名。导入 `Target`，证明 `wishpool_solution : wishpool_target_prop` 或 `wishpool_disproof : ¬ wishpool_target_prop`。`Modules/Helpers/Bounds.lean` 对应导入 `Helpers.Bounds`。只提交这些证明及辅助文件，不得保留 `sorry`、证明空洞或新增公理。无需在本地构建 Rust 或 Lean。参见 [GitHub 新建文件说明](https://docs.github.com/zh/repositories/working-with-files/managing-files/creating-new-files)。
3. 每个 PR 只提交一项命题的证明及辅助文件。查看 PR 最新提交上的检查及原始凭据。通过固定命题证明检查的贡献可按总榜规则计入，合并遵循论文仓库设置。

## Optional local workspace · 可选本地工作区

For a local editor, follow the central [pinned CLI setup](https://github.com/the-omega-institute/mathesis/blob/develop/sdk/proof-harness/README.md#optional-native-cli-for-paper-workspaces), using the paper's `harness_revision` from `lean/targets.json`. Then run `mathesis-proof-harness paper-prepare . <id>` from the repository root, using the binary's full path if it is not on `PATH`. Preparation creates `lean/.proof-work/<id>/` and preserves an existing solution. A new starter contains `sorry`; replace it with a complete proof. Rerun preparation after adding helper roots and submit only the proof/helper files. Local preparation and compilation are optional; read the **Mathesis paper proof** check on the current PR revision for the verified outcome.

如需本地编辑器工作区，请按统一的[固定版本 CLI 配置说明](https://github.com/the-omega-institute/mathesis/blob/develop/sdk/proof-harness/README.md#optional-native-cli-for-paper-workspaces)操作，使用论文 `lean/targets.json` 中的 `harness_revision`。随后在仓库根目录运行 `mathesis-proof-harness paper-prepare . <id>`；若程序所在目录不在 `PATH` 中，请使用程序的完整路径。准备命令会创建 `lean/.proof-work/<id>/`，并保留已有解答。新建的证明骨架含 `sorry`，须替换为完整证明。新增辅助模块根目录后重新运行准备命令，PR 只提交证明及辅助文件。本地准备与编译均为可选；验证结果以 PR 当前提交上的 **Mathesis paper proof** 检查为准。

## Enable proof support · 启用证明支持

The paper's `lean/targets.json`, `lean/README.md` and **Mathesis paper proof**
check identify the paper-owned route above. It requires neither a shared-request
registration nor an upstream-library export. The API attempt path in
`sdk/contribute` remains available for legacy platform targets.

论文的 `lean/targets.json`、`lean/README.md` 和 **Mathesis paper proof** 检查确定上文的
论文内证明流程，无需登记共享请求或导出到上游库。`sdk/contribute` 的 API 提交流程仍用于
原有平台命题。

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

## Keep repository entry points consistent · 同步仓库入口

The publisher generates the root `CONTRIBUTING.md` and the catalog portion of
`README.md`; they belong to the frozen catalog inventory. When adopting or
refreshing paper proof support, the paper owner must refresh those instructions
through the current catalog publisher in the same maintenance update. The root
guide must lead to this paper's proof files and current PR check, and scope API
attempt instructions to platform targets. A layer update refreshes this guide;
it preserves the catalog inventory, targets, proofs, environment and proof CI.
Do not repair an old root guide by editing its stored digest or receipt.

根目录 `CONTRIBUTING.md` 和 `README.md` 的目录记录部分由发布器生成，并列入固定目录清单。
启用或更新论文内证明支持时，论文维护者须在同一次维护更新中使用当前目录发布器刷新这些说明。
根指南须指向本论文的证明文件及当前 PR 检查，API 提交说明只适用于平台命题。层更新会刷新本指南，
并保留目录清单、命题、证明、环境及证明 CI。不得靠修改已有摘要或凭据修补旧的根指南。
