# Exact proof CI · 准确命题证明提交模板

Choose one available `ready` target in `lean/targets.json`. Read its full
statement, source and value, and `lean/targets/<id>/Target.lean`. Use your own
editor or AI. Submit to **this paper repository and its registered protected
branch**, one target per PR. Independent paper targets need no upstream claim,
shared-request registration or library export. For canonical request-backed
work retain [its existing route](REQUESTS.md).

选择一个仍可参与的 `ready` 目标，阅读完整命题、原文、用途与 `Target.lean`。
使用自己的编辑器或 AI，每个 PR 只向本论文仓库及其清单指定受保护分支提交一个目标。
独立论文目标无需先去上游认领；已有共享请求仍遵循原流程。

## Git and own-AI path · Git 与自有 AI

Fork if needed; replace the capitalized values with the actual fork, paper,
registry branch and target ID. 如需 fork 则先 fork，将大写占位换成实际值：

```sh
git clone YOUR_FORK_URL paper-proof
cd paper-proof
git remote add upstream PAPER_REPOSITORY_URL
git fetch upstream
git switch -c prove-TARGET_ID upstream/PROTECTED_BRANCH
```

Create/edit `lean/proofs/TARGET_ID/Solution.lean`. Helpers go in
`lean/proofs/TARGET_ID/Modules/**/*.lean`; `Modules/Helpers/Bounds.lean` imports
as `Helpers.Bounds`. Use the optional pinned `paper-prepare` command in
[CONTRIBUTE.md](CONTRIBUTE.md) for a linked local workspace, or edit the proof
files directly. Browser editing is optional.
只编辑此目标的 `Solution.lean` 和 `Modules` 辅助文件；本地工作区与浏览器编辑均可选。

Copy to your AI / 交给自己的 AI：

> Work only on TARGET_ID. Read lean/targets.json, its immutable source locator,
> full value/statement and lean/targets/TARGET_ID/Target.lean. Explain the exact
> obligation and admitted dependencies. Complete lean/proofs/TARGET_ID/Solution.lean
> and optional Modules helpers. Import Target; prove wishpool_solution :
> wishpool_target_prop, or wishpool_disproof : ¬ wishpool_target_prop. Submit no
> sorry, proof holes or new axioms. Preserve target, source, registry, environment
> and trusted workflows. Review the whole diff, report actual checks/failures,
> and prepare one ordinary proof PR. An AI success claim is not a kernel receipt.
>
> 只处理 TARGET_ID，先读完整命题、用途、固定来源与依赖，只完成对应证明及辅助文件。
> 保留准确目标、来源、清单、环境和 CI，不留空洞或新增公理；检查完整差异并报告真实检查及失败。

Review and stage only the intended proof/helper files, push, then open a PR to
the paper's registered branch. 检查差异，仅暂存需要的证明/辅助文件，推送后向论文指定分支开 PR：

```sh
git diff -- lean/proofs/TARGET_ID/
git add lean/proofs/TARGET_ID/Solution.lean
# If needed, stage the individual .lean helper files under this target's Modules/.
git diff --cached
git commit -m "Prove TARGET_ID"
git push -u origin prove-TARGET_ID
```

Copy to the PR description / PR 说明：

```text
Target ID and exact target digest (lean/targets.json):
Direction: proof / disproof
Proof idea and helper files:
Checks actually run (or "trusted CI pending"):
Source / target / environment / workflow changes: none
Remaining limitations:
```

## Fixed CI contract · 固定 CI 契约

The exported `paper-proof.yml` workflow **Paper target contribution** attaches
**Mathesis paper proof** to the actual PR head. Its Rust planner reads candidate
Git objects as data and selects the single affected target with its helpers.
The trusted base controls execution. `paper-publish.yml` runs **Preserve paper
proof receipts** after successful checks. These are the proof checks; the layer's
**Mathesis paper consistency** and book builds do not certify a proof.

| Enforced boundary · 检查边界 | Success / failure and repair · 结果与修复 |
| --- | --- |
| Immutable target and policy / 固定输入 | Base source bytes/revision, target/digest, pinned Lean/Mathlib/profile, checker and workflow policy bind repository, contributor, PR, base/head and input digest. If stale, update from the protected base. Changing statement or pins cannot rescue a proof. |
| Proof-only diff / 仅证明差异 | Only one ready target's `Solution.lean` and optional `Modules/**/*.lean`. Cross-target or mixed source/target/policy edits fail planning. Separate maintenance has zero proof shards and no proof credit. A preserved solution cannot be resubmitted for new credit. |
| Trusted execution / 可信执行 | Candidate Lean runs in the existing credential-free, offline, resource-bounded sandbox; candidate scripts/workflows do not run on the host. Missing sandbox/checker or an infrastructure failure fails closed; it is not a refutation. |
| Exact kernel obligation / 准确内核命题 | Comparator requires the exact proposition or negation, Lean kernel and NanoDa acceptance, allowed standard axioms and independent compiler checks. Wrong theorem type, holes, new axioms or forbidden imports/syntax fail. Fix the proof/helpers; preserve the target. |
| Original evidence / 原始证据 | Keep `plan.json`, `receipt.json`, `kernel.log`, actual workflow/run/attempt, contributor and artifact digest. Another target/head's green result or receipt fails identity checks. |

Read the current head's check and linked workflow logs. CI reports these exact
titles / 查看当前提交的检查与日志，结果标题如下：

| Outcome | Actual check title | Meaning / next action |
| --- | --- | --- |
| `proved` | Exact paper target proved | Exact proposition verified / 准确命题已核验。 |
| `disproved` | Exact paper target disproved | Negation of an open question verified / 开放问题的否定已核验。 |
| `source-conflict` | Verified negation of written result; source correspondence needs review | Evidence for owner investigation / 书面结果出现冲突，供维护者调查，不是原结果的正向证明。 |
| Maintenance | Target maintenance checked; owner review required | Target/policy maintenance, no proof credit / 维护检查，不产生证明贡献。 |
| Rejected / failed | Contribution checks failed | Read planning/kernel/infrastructure logs, repair in the same PR and check the new head / 查日志，在同一 PR 修复并检查新提交。 |

After conforming proof CI, the existing publisher automatically validates and
preserves original assets plus `mathesis.paper-accepted-proof.v1` at
`paper-proof-pr-<number>-<head>`, even for an open ready PR. No per-proof
mathematical approval or Trureturing merge is required. Mathesis consumes those
original receipts for attribution and eligible credit, applying existing
identity, exclusion and deduplication rules. Fixtures, replays and ineligible
self-work earn no new competitive points; unresolved eligibility keeps attribution.
For publication failure, retain the original run/attempt and recover through
the existing receipt workflow's PR-number dispatch; do not replace original
evidence. Optional `auto_merge` runs only after evidence preservation and all
configured strict branch gates pass. A book Lean badge still needs its qualifying
frozen declaration and upstream pin; this receipt does not supply one.

符合规范的证明 CI 后，现有发布器自动保存原始资产及接收记录，无需逐证明数学审批或上游库合并。
Mathesis 按原始凭据保留归属并依据现有身份、排除及去重规则处理贡献资格，绿勾不保证排名积分。
发布失败时保留原始运行/尝试，通过既有工作流按 PR 号恢复；自动合并仍须先保存证据并通过所有严格门禁。

## Worked route check · 流程示例

For the harness's **synthetic** target `∀ n : Nat, n + 0 = n`, a complete proof is:

```lean
import Target

theorem wishpool_solution : wishpool_target_prop := by
  intro n
  exact Nat.add_zero n
```

`theorem wishpool_solution : True := by trivial` must fail exact-type checking
even though it compiles. Leaving `sorry`, adding an axiom or editing `Target.lean`
must fail. The native workflow's `paper-self-test` exercises correct and wrong-type
proofs in the prepared Linux sandbox. This example documents the route; it is
not a new mathematical result, a record of running CI, or research credit.
示例只说明流程：错误类型、空洞、新公理或修改目标都应失败，不产生研究贡献积分。
