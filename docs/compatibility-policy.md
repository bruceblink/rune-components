# 兼容策略

## 固定规则

- `compatibility-policy.json` 保存开发版本、组件版本、Rune revision 和消费者源码探针提交。
- Rune 与 Rune Kit Core 必须使用同一个完整 Git revision。
- `rune-component-contracts` 和 `rune-components` 必须使用同一版本和同一不可变源码提交。
- 当前组件版本为 `0.1.0`，状态为未发布。正式发布清单生成前，不填写已发布组件提交。
- 两个产品必须成对使用同一个正式组件版本和源码提交。升级和回滚都要同时处理两个产品。
- 候选锁只记录开发候选，不是生产锁，也不能证明产品已经完成真实接入。
- `verify_baseline.py` 检查 Rune 与 Rune Kit Core 的 Git 来源、Workspace 组件 Cargo 依赖图和来源一致性。它不检查 Rust 版本。Rust 工具链单独用 `rustc -Vv` 核对，并记录目标平台。

## 检查顺序

1. 运行 `rustc -Vv`，记录 Rust 版本、提交信息和目标平台。再在组件工作区运行 `python scripts/verify_baseline.py`，检查 Rune 来源和本地组件依赖图。
2. 运行 `python scripts/check_candidate_locks.py`，检查两个候选 Cargo.lock 使用相同 Rune 和组件提交，并确认该候选不能通过生产检查。
3. 在产品源码快照与策略中记录的探针提交一致且工作树干净时，运行 `python scripts/verify_baseline.py --consumers` 和适用的本地探针测试。Siftivra G3.3 与 G4.1 历史结果绑定 `efebfc344ae18397d2c218ee18735858fd86b619`。G4.2 使用 Siftivra `3a6e84c75670525e16d9d6bfe07bec06c2b6179e` 和 RoamSend PR #9 `a073c577be17219466dcbe7ea9cb049457611735`，已分别通过 `32/32` 和 `4/4` 项本地探针。独立 `theme_toggle` 用例为 `7/7`。深色 separator alpha 从历史源码的 `0.055` 变为 `1.0`，浅色值为 `0.13`。合成后边框对比度见[产品源码验证](../integration/README.md)。
4. 正式发布冻结后，准备批准的发布策略 JSON 和两个真实产品 Cargo.lock。然后调用 `python scripts/check_consumer_locks.py`，按脚本要求传入 Siftivra 锁文件、RoamSend 锁文件和 `--policy` 发布策略路径。该检查要求组件状态为 `released`，源码为完整 40 位提交，两个产品解析的 Rune 与组件来源完全相同。

在第 4 步的条件满足前，生产锁检查记录为 `NOT_RUN`。不能用候选锁、源码探针、编译通过或仅单个产品锁文件代替该检查。

GitHub 提交与本地 Git Bundle 可能有不同提交哈希，但文件树可以相同。产品发布使用远端不可变提交，并记录版本、Rune revision、锁文件摘要、工具链和平台范围。

反向测试必须继续覆盖混用 Rune revision、错误 Git 仓库、重复依赖、组件版本不匹配、未发布状态和未固定的组件提交。对应测试用例见 `scripts/test_consumer_locks.py` 和 `scripts/test_candidate_locks.py`。

设计和阶段顺序见 [设计与开发计划](01-design-development-plan.md)。发布冻结和回滚要求见 [发布策略](release-policy.md)。

## 2026-12-26 三消费对象约束

PAP 已纳入真实需求范围，但尚处 DU0 候选。现有双锁检查和兼容策略 JSON 继续保持为原有开发证据，不得据此宣称三方生产接入或发布合格。三产品生产发布前必须扩展自动化锁检查与负例，实际核验三方 canonical Rune 源/revision、同一已发布组件版本与 immutable revision；同时独立验证各自固定 Rust、CI 和原生平台。共同候选 A/B 的实测与迁移顺序见 [G4.3](g43-triad-status-badge.md)。不提前改任何产品 pin。
