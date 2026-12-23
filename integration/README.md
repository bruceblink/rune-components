# 产品源码验证

本目录包含两个隔离的实验消费者，用于核对组件接口与产品源码中的状态、颜色和交互语义。它们不是完整产品构建。组件 `0.1.0` 仍未发布，候选锁不表示产品已经集成。

## 当前源码基线

版本策略固定 Rune `080b6271e3f0d3e15b2d7c0a718265217a6a8084`，并记录源码探针使用的产品提交。Siftivra G4.2 当前源码为 `3a6e84c75670525e16d9d6bfe07bec06c2b6179e`。RoamSend 主线参考为 `2a050cf6dfde11746c296f049b369288ab31b37d`，源码探针使用开放 PR #9 的 `a073c577be17219466dcbe7ea9cb049457611735`。本地消费者测试需要仓库同级 `source/siftivra` 和 `source/roamsend-pr9` 下的对应干净检出。[版本策略](../compatibility-policy.json)

G3.3 与 G4.1 的 Siftivra 探针基线仍是 `efebfc344ae18397d2c218ee18735858fd86b619`。它们的结果不会代替 G4.2 对当前 `3a6e84c` 源码的复验。Siftivra 从历史基线到 G4.2 来源的提交比较见[当前源码差异](https://github.com/bruceblink/Siftivra/compare/efebfc344ae18397d2c218ee18735858fd86b619...3a6e84c75670525e16d9d6bfe07bec06c2b6179e)。

- Siftivra 深色 separator 与 surface 是不同颜色，产品主题源码的 OKLCH lightness 分别为 `0.317953` 和 `0.251994`。旧共享审计要求 separator 不完全不透明，历史主题值实际 alpha 是 `0.055`，当前值为 `1.0`。浅色值为 `0.13`。首次复验源码成功编译，但旧 alpha 断言失败。根据候选清单分别检查新旧源码后，当前和历史共享主题审计各通过 `1/1`。合成后测得浅色 separator 与 surface/sidebar 的边框对比度均为 `1.35:1`，深色分别为 `1.24:1` 和 `1.32:1`。[当前主题值](https://github.com/bruceblink/Siftivra/blob/3a6e84c75670525e16d9d6bfe07bec06c2b6179e/apps/desktop/src/design_system.rs#L138-L162)
- Siftivra 当前侧栏直接构造 Rune `El`，承担 `36×36pt` 尺寸、名称、Return 激活和 Tab 顺序。G4.2 的 Rune Kit Core 探针只导入 `ThemeTokens` 与 `Appearance`，使用合成宿主 Runtime 比较语义，并未实例化 Siftivra 侧栏或产品按钮适配器。[当前侧栏实现](https://github.com/bruceblink/Siftivra/blob/3a6e84c75670525e16d9d6bfe07bec06c2b6179e/apps/desktop/src/ui_sidebar.rs#L15-L43)
- RoamSend 开放 PR #9 的第 9 节仍处于 Rune 重构规划阶段。现有探针从产品模型读取传输阶段并生成合成状态消息，不代表 Rune 客户端集成。[PR #9 第 9 节](https://github.com/bruceblink/roamsend/blob/a073c577be17219466dcbe7ea9cb049457611735/docs/MAINLINE.md#L379)

G4.2 当前修订由 probe_source_commit 绑定到 Siftivra `3a6e84c`。RoamSend 来源、Rune pin 和 G3.3 候选清单与锁保持原值。实际产品仓库仅作为只读需求来源。Siftivra 产品实现和产品接入由其产品会话负责。

## 共享源码检查

运行当前 G4.2 消费者探针前，执行共享源码检查。它验证 `source/siftivra` 与 `source/roamsend-pr9` 同当前策略记录的提交一致，并检查依赖图。

```sh
python scripts/verify_baseline.py --consumers
```

命令失败时，先检查产品目录、检出提交和未提交修改。基线更新需要先完成源码审查，再配套更新策略及探针。只有候选锁结构检查时无需准备产品源码。

## G3.3 不可变候选

两个候选清单和锁文件固定相同 Rune 来源与 G3.2 组件提交 `d6cbe264d1fae5b2d55b3f8d2134270f02bbd930`。它们共用测试源码，各自保留独立清单和锁文件。此候选没有 G4.1 Notice，也没有生产资格。

候选锁结构检查只读取候选策略、清单和锁文件，因此无需产品源码检出。

历史 G3.3 候选回放已在独立临时环境完成。该环境由 `7a90954` 的 Rune Components 隔离导出，以及同级 Siftivra `efebfc3` 和 RoamSend `a073c57` 的干净检出组成。回放使用导出目录内固定旧来源策略运行共享源码检查，然后运行下面的两个候选测试。该来源组合只用于复验 G3.3 历史证据。

```sh
python scripts/check_candidate_locks.py
```

```sh
python3 scripts/verify_baseline.py --consumers --offline
python3 scripts/check_candidate_locks.py
cargo test --locked --manifest-path integration/candidate-siftivra/Cargo.toml -- --nocapture
cargo test --locked --manifest-path integration/candidate-roamsend/Cargo.toml -- --nocapture
```

历史回放中，四条命令均在隔离导出目录运行。共享源码检查和候选锁检查通过，Siftivra 候选为 `12/12`，RoamSend 候选为 `3/3`。

候选检查验证两组精确依赖来源，并确认生产发布检查拒绝未发布候选。失败时检查候选策略、依赖来源和测试输出。批准新候选后，同时更新两份清单、锁文件和候选记录。

## G4.1 本地 Notice 探针

两个本地 Notice 探针使用当前工作区组件 crate，测试固定产品快照的语义并保留原有 G3.3 探针。共享源码检查通过后，分别运行 Siftivra 和 RoamSend 的探针。

```sh
cargo test --locked --manifest-path integration/siftivra/Cargo.toml
cargo test --locked --manifest-path integration/roamsend/Cargo.toml
```

结果仅覆盖固定快照的本地语义探针。产品集成、品牌视觉、系统输入法和辅助技术仍需单独验收。

## G4.2 主题按钮探针

G4.2 单独的 `theme_toggle` 测试通过固定来源 Siftivra `3a6e84c` 的 `ThemeTokens` 和 `Appearance`，再以合成宿主 Runtime 验证 Rune Kit Core `IconButton` 的 action 与 toggle 语义。测试没有实例化 Siftivra 完整侧栏或产品适配器。它输出两种主题的 separator alpha 和有效边框对比度。action 用例检查动态 label/help、Tab、Return、鼠标激活和普通 Button 语义。toggle 用例检查 `.pressed(on)` 在 Runtime 辅助树中的 `Toggled::False` 到 `Toggled::True` 状态转换。

Siftivra 当前快照的完整本地探针为 `32/32`，由 lib `13/13`、`design_system`/`ui_kit` 与 Notice 目标 `12/12`、独立 `theme_toggle` `7/7` 组成。`design_system` 和 `ui_kit` 模块测试共 11 项，Notice 探针为 1 项。`theme_toggle` 包含 2 项 G4.2 检查和 5 项固定产品主题模块导入测试。两个新增检查分别覆盖 action/toggle 交互和主题对比度。RoamSend 当前快照为 `4/4`，由基线 `3/3` 与 Notice `1/1` 组成。当前和历史 Siftivra 共享主题审计分别通过 `1/1`。G4.2 结果支持复用 Rune Kit Core 现有 API，不需要新建公共 facade。

```sh
python3 scripts/verify_baseline.py --consumers --offline
python3 scripts/check_candidate_locks.py
cargo test --locked --manifest-path integration/siftivra/Cargo.toml
cargo test --locked --manifest-path integration/roamsend/Cargo.toml
cargo test --locked --manifest-path integration/siftivra/Cargo.toml --test theme_toggle -- --nocapture
```

完整来源图、候选锁检查及 Python 脚本测试已通过。历史候选回放在隔离 `7a90954` 代码导出和 Siftivra `efebfc3`、RoamSend `a073c57` 固定检出中进行。`verify_baseline.py --consumers --offline`、`check_candidate_locks.py` 和 Python 脚本测试通过。两个历史候选本地测试分别为 `12/12` 和 `3/3`。它们保持 G3.3 历史来源范围，不代表生产接入。

## G5 实际产品锁检查

正式发布仍未完成，实际产品锁检查当前为 `NOT_RUN`。发布时需使用获批策略和两个产品实际生成的锁文件，执行以下检查。

```sh
python scripts/check_consumer_locks.py /path/to/siftivra/Cargo.lock /path/to/roamsend/Cargo.lock --policy /path/to/approved-release-policy.json
```

只有发布策略、版本和组件提交获批后，此检查才适用于发布验收。候选锁和本地探针锁不作为实际产品锁。

阶段记录见 [G3.3 配对候选](../docs/g33-paired-consumers.md)、[G4.1 Notice](../docs/g41-status-notice.md) 和 [发布策略](../docs/release-policy.md)。
