# Useful proposition · 有用命题模板

Paper owners complete this worksheet for each target **before** opening proof
contributions. Use the actual manuscript and the existing Rust harness registry;
this is a preparation template, not another schema or admission authority.
论文维护者应在开放证明贡献前逐项填写，依据真实原文及现有 Rust 工具清单。

## Copy and complete per target · 逐目标填写

| Item · 项目 | Required content · 必填内容 |
| --- | --- |
| Identity / 类型与身份 | Stable ID; `written-result` for a known source result or `open-question` for an unresolved source question. 可选 `primary` 指向一个目标，其他目标分别保留。 |
| Source / 来源与署名 | Real full commit in trusted base history, manuscript member path, SHA-256 of its exact bytes, theorem/section/equation locator, authors and prior credit. 固定原文版本、成员文件、哈希、准确位置及原作者和前人成果。 |
| Definitions / 定义 | Define every symbol, object, operation and convention; give each variable's domain and quantifier in order, including dependencies and encoding choices. 定义全部符号、对象、运算及约定，写明变量范围、量词顺序、依赖及编码。 |
| Statement / 完整命题 | All parameters, assumptions and conclusions; every conjunct, both directions of an equivalence and any equality characterization. State absent hypotheses explicitly. 保留全部参数、假设、结论、合取项、等价双向及等号条件，无额外假设也须说明。 |
| Boundaries / 边界 | Zero, empty, degenerate, endpoint and equality cases, or explain why inapplicable. 检查零、空集、退化、端点及等号情形；不适用时说明原因。 |
| Nonvacuity / 非空泛性 | A compatible instance or inhabited-domain argument; explain why added premises do not assume the conclusion. 给出相容实例或非空论证，排除将结论藏入假设。 |
| Correspondence / 原文对应 | Quote every source clause and required definition; map each to exact Lean fragments. Explain equivalence and excluded scope. 逐条引用原文与定义，对应准确 Lean 片段，解释等价性及未覆盖范围。 |
| Value / 具体用途 | Name the source step enabled, reusable fact supplied, or precise question resolved; say what a checked proof adds. 写明原文哪一步需要它、可复用事实或解决的具体问题，以及形式化的增量。 |
| Dependencies / 依赖与入手点 | Exact admitted definitions/lemmas and environment pins; prerequisites and a source-supported first step. 准确依赖与版本、先修知识、原文支持的入手点及实际准备缺项。 |

Copyable statement and value / 可复制结构：

> For every [object/domain, definitions and quantifiers in order], if [all
> assumptions], then [complete conclusion]. At [boundaries/equality], [behavior].
> The source uses this at [locator] for [specific step], or it supplies [precise
> reusable fact/question]. A formal proof adds [bridge]; its scope is [limits].
>
> 对每个［对象、范围、定义与有序量词］，若［全部假设］，则［完整结论］。
> 在［边界/等号］时［准确行为］。原文［位置］用它完成［步骤］，或它提供［具体事实/问题］。
> 形式化补足［桥梁］，范围为［界限］。

A general theorem's mathematical role can explain its value. Give a reason for
a special instance; do not invent importance, novelty, difficulty scores or
applications. Search existing admitted evidence before soliciting duplicate work.
已有结果的形式化也有价值；一般定理可解释其数学作用，特例须说明选择原因，不能虚构重要性或新意。

## Use the existing admission protocol · 复用现有准入

| Existing artifact / field | What belongs there |
| --- | --- |
| `lean/targets.json` | Repository, protected `branch`, full `harness_revision`, pinned `environment`, optional `primary`, separate target IDs. Each target has `kind`, `state`, `source`, `target_digest`, bilingual `reading`, and ready-target `review`. |
| `source` | Exactly `revision`, `path`, `sha256`, `locator`, `authors`, `prior_credit`. Bind the entire original manuscript member, including definitions, not a quotation hash or archive hash. |
| `lean/targets/<id>/Target.lean` | Permitted fixed Mathlib imports/definitions and closed `def wishpool_target_prop : Prop := ...`; no holes or new axioms. `target_digest` hashes these exact UTF-8 bytes, including the final newline. |
| `reading.en`, `reading.zh` | Each has `title`, full `statement`, concrete `value`. Preserve equivalent mathematical scope in both languages. |
| `review` | Source/target digests, original `preparer` and separate `reviewer` operation IDs, `domains`, `boundary_cases`, `nonvacuity`, `dependencies`, `correspondence`, `evidence`. |
| `review.correspondence` | `reviewer`, complete `source_statement`, `definitions`, `hypotheses`, `conclusion`, `correspondence`, `scope`. |
| `lean/preparation/<id>/proposal.json`, `audit.json` | Original native proposal and separate clause-level audit. Preserve bytes, operation identities, complete source reasoning and omissions. Use the existing `mathesis.paper-target-proposal.v1` / `mathesis.paper-target-audit.v1` protocol. |
| `review.evidence` | Exact `proposal_sha256`, `audit_sha256`, actual protected `owner_pull_request`. Strings alone do not authenticate independent review or owner acceptance. |

Use the pinned harness's
[native packet validator](https://github.com/the-omega-institute/mathesis/blob/develop/sdk/proof-harness/src/paper/source_review.rs)
and [protocol §36](https://github.com/the-omega-institute/mathesis/blob/develop/docs/contract/36-paper-target-contributions.md)
for full packets. Do not add worksheet fields to strict JSON. New paper targets
need no invented request ID or alias. Optional existing-request aliases retain
canonical completion rules.

1. Preserve the exact source, proposal and separate audit; the audit accounts
   for the complete statement, boundaries, dependencies and nonvacuity. A
   `supported` label or successful elaboration cannot establish correspondence.
2. Admit those exact bytes and scope through the protected owner maintenance PR.
   Existing provider merge/account/permission evidence authenticates owner admission.
3. Run the pinned default-branch closed-Prop elaboration and preserve its actual
   run/attempt, `elaboration.json` and `admission.json` at
   `paper-elaboration-<revision>`. Mathesis also checks the published source
   edition/member. Only complete evidence opens the public proof action; otherwise
   keep `preparing` and report the precise repair. Maintenance gives no proof credit.

保存原始提案与独立逐条审查，经受保护维护 PR 审定准确字节及范围；固定环境验证的原始运行、
`elaboration.json` 与 `admission.json` 由现有发布器保留。Mathesis 还核对已出版版本的原文成员。
证据不完整则保持准备状态并列明修复项；维护检查不产生证明贡献。模型结论、URL、哈希或编译通过
都不能独立认定语义忠实。具体字段遵循所钉版本的原生协议。

Once source, target and policy are admitted, ordinary conforming proof PRs follow
[the exact-proof CI standard](PROOF_SUBMISSION.md) automatically, without another
importance/source review. A paper receipt preserves proof credit separately from
original mathematical authorship and optional upstream frozen-library admission.
源文、命题和策略准入后，普通证明 PR 按固定 CI 自动处理；数学原作者、证明贡献者及可选上游库准入分别保留。
