# Contribute a Lean proof · 提交 Lean 证明

Paper owners can install the [executable Lean workspace and fixed CI](HARNESS.md)
with `bash docs/layer-mathesis/mathesis harness-setup --repository OWNER/PAPER`.
论文维护者可用同一命令安装真实 Lean 工程与固定 CI；研究命题须先完成原文审查与准入。

Use your editor, your own AI, or both. The paper repository contains the exact
target and runs the trusted proof check. Mathesis brings paper targets and
existing request-backed tasks together in one
[task pool and contribution leaderboard](https://mathesis-omega-research.apps.chrono-ai.fun/formalizations?view=list).

1. **Choose one ready target.** In `lean/targets.json`, read its English or
   Chinese `statement`, `value` and immutable `source` locator; open
   `lean/targets/<id>/Target.lean` for the exact proposition. A `written-result`
   asks for formalization of a known result; an `open-question` asks for a proof
   or disproof. Check that the target is still available.
2. **Work in Git with your editor or AI.** Fork if needed, clone, and branch
   from the paper's protected branch named in the registry. Edit only
   `lean/proofs/<id>/Solution.lean` and optional helpers under
   `lean/proofs/<id>/Modules/`. Import `Target`; prove
   `wishpool_solution : wishpool_target_prop` or
   `wishpool_disproof : ¬ wishpool_target_prop`. Include all helpers, with no
   `sorry`, proof holes or new axioms. Local Lean/Rust builds are optional;
   GitHub's browser editor is another optional editor.
3. **Open one proof PR to this paper repository and its registered branch.**
   Read **Mathesis paper proof** on the PR's current head and follow its workflow
   link. Fix failures in the same PR. Conforming exact-target CI success leads
   to automatic preservation of original evidence and eligible contribution
   credit under the board's rules, without another mathematical approval or
   mandatory library merge. Evidence publication must succeed; a green badge
   alone is insufficient. Repository gates govern merge.

中文参与步骤：

1. **选择一个已就绪的目标。** 在 `lean/targets.json` 阅读中英文 `statement`、
   `value`、固定原文 `source` 及定位，并打开 `lean/targets/<id>/Target.lean`
   查看准确命题。`written-result` 是已有书面结果的形式化；`open-question`
   接受证明或反证。确认该目标仍可参与。
2. **用 Git 和自己的编辑器或 AI 工作。** 按需 fork、clone，从清单指定的受保护分支
   建工作分支。只修改 `lean/proofs/<id>/Solution.lean` 和可选的
   `lean/proofs/<id>/Modules/` 辅助文件。导入 `Target`，证明
   `wishpool_solution : wishpool_target_prop`，或
   `wishpool_disproof : ¬ wishpool_target_prop`。提交所有辅助文件，清除 `sorry`、
   证明空洞及新增公理。本地 Lean/Rust 构建可选，浏览器编辑器也只是可选工具。
3. **每个 PR 只向本论文仓库及清单指定分支提交一个目标的证明。** 查看 PR 当前提交上的
   **Mathesis paper proof** 及其工作流链接；失败后在同一 PR 修正。符合固定命题检查的
   证明会自动保存原始证据，并按总榜规则取得贡献资格，无需再次进行数学审批或强制合入上游库。
   凭据须成功发布，单个绿勾不足以认定贡献；合并仍遵循仓库门禁。

Use [the proof-submission template](PROOF_SUBMISSION.md) for copyable Git steps,
an own-AI task, a PR description and exact CI outcomes/repairs.
可复制的 Git 步骤、自有 AI 任务、PR 说明及 CI 结果与修复办法见[证明提交模板](PROOF_SUBMISSION.md)。

## Optional local workspace · 可选本地工作区

With the CLI at the paper's exact `harness_revision` already installed, run
`mathesis-proof-harness paper-prepare . <id>` from the paper root; use its full
path if absent from `PATH`. It creates `lean/.proof-work/<id>/`, preserves an
existing solution and links the proof/helpers for your editor. Replace the new
starter's `sorry`; rerun after adding helper roots. Submit only proof/helpers.
The central [pinned CLI setup](https://github.com/the-omega-institute/mathesis/blob/develop/sdk/proof-harness/README.md#optional-native-cli-for-paper-workspaces)
documents optional setup. Preparation or local compilation issues no proof receipt.

若已有论文 `harness_revision` 对应的 CLI，在论文根目录运行
`mathesis-proof-harness paper-prepare . <id>`；不在 `PATH` 时使用完整路径。
命令建立 `lean/.proof-work/<id>/`、保留已有解答并链接证明及辅助文件。
替换骨架中的 `sorry`，新增辅助模块根目录后重新准备，PR 仅提交证明及辅助文件。
可选配置见上述统一说明；准备或本地编译不产生证明凭据。

## Paper owners: admit targets once · 论文维护者：先审定目标

Complete [the useful-proposition template](PROPOSITION.md) before opening intake:
definitions, full quantified statement, boundaries, nonvacuity, precise source
correspondence and a concrete reason to care. Preserve the independent proposal
and audit, actual protected owner admission and pinned elaboration evidence.
Incomplete targets stay `preparing` with actionable gaps. A paper may have one
optional `primary` theorem and any number of other named targets.

开放前完成[有用命题模板](PROPOSITION.md)：定义、完整量化命题、边界、非空泛性、
准确原文对应及具体用途。保存独立提案与审查、真实受保护维护者准入和固定环境验证证据。
有缺项则保持 `preparing` 并列明待办。可指定一个 `primary` 主定理，也可有多个其他目标。

<details>
<summary>Enable or refresh the existing harness · 启用或更新现有工具</summary>

Use the layer's native setup and
[native protocol](https://github.com/the-omega-institute/mathesis/blob/develop/docs/contract/36-paper-target-contributions.md).
From the paper root, substitute its real repository and protected branch:

```sh
bash docs/layer-mathesis/mathesis harness-setup --repository OWNER/REPOSITORY --branch PROTECTED_BRANCH
```

The [runnable setup guide](HARNESS.md) documents the fixed core archive/build,
Chrono tool selection, optional Trureturing profile and exact acceptance tests.
The setup calls the existing Rust `paper-init` authority. It installs an empty
registry, pinned Lean/Mathlib environment and the
`paper-proof.yml` / `paper-publish.yml` workflows. Configure the existing protected
branch gates for **Mathesis paper proof**. If your admitted harness also installed
the standards in `lean/`, use those copies with this layer guide; inspect the
actual files at your pin. Use the native owner update path for differing existing
files. The optional `trureturing` profile supplies pinned library imports to
proofs/helpers; target statements
keep the fixed Mathlib proposition language. Shared-request registration and
upstream library export are optional for independent paper targets.

使用原生安装命令，将仓库与受保护分支换成真实值；工具版本和原件摘要由本层锁文件固定。
命令调用已有 Rust `paper-init`，安装空清单、固定 Lean/Mathlib 环境和两项工作流。
为 **Mathesis paper proof** 配置现有分支门禁。若已审定的工具也在 `lean/` 安装了标准，
可配合本层指南使用，以所钉版本实际文件为准；已有文件有差异时走维护者更新流程。
可选 `trureturing` 配置为证明和辅助文件提供固定库导入，目标仍使用固定 Mathlib 命题语言。
独立论文目标无需共享请求登记或上游库导出。

The catalog publisher owns root `CONTRIBUTING.md` and the catalog README
inventory. Refresh them through that publisher when enabling/updating proof
support, so their action reaches this paper's proof files and current check.
Layer updates preserve paper targets, proofs, environment, proof CI and frozen
catalog bytes. Never repair a guide by rewriting its stored digest or receipt.

根 `CONTRIBUTING.md` 及 README 目录记录由目录发布器管理。启用或更新证明支持时通过
发布器同步入口，指向本论文证明文件及当前检查。层更新保留论文目标、证明、环境、证明 CI
和固定目录字节；不得修改旧摘要或凭据来修补指南。

</details>

## Existing shared requests · 已有共享请求

Follow [REQUESTS.md](REQUESTS.md) and the existing canonical claim/completion
authority for request-backed work; `sdk/contribute` retains its platform-target
scope. An explicit validated alias preserves that identity and deduplicates
credit. This independent paper route does not redirect every historical request
to a paper PR. Book `written-proof` badges still obey the separate upstream
DOI/request contract; a paper CI receipt is not frozen-library admission.

已有请求工作遵循 [REQUESTS.md](REQUESTS.md) 及原有认领/完成权威；`sdk/contribute`
仍用于平台目标。经验证的显式别名保留原身份并去重贡献，不能将所有历史请求改送论文 PR。
书中 `written-proof` 徽章仍遵循上游 DOI/请求契约；论文 CI 凭据不等于冻结库准入。
