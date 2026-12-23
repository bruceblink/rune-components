# 产品源码验证

本目录包含两个隔离的实验消费者，用于核对组件接口与产品源码中的状态、颜色和交互语义。它们不是完整产品构建。组件 `0.1.0` 仍未发布，候选锁不表示产品已经集成。

## 当前源码基线

版本策略固定 Rune `080b6271e3f0d3e15b2d7c0a718265217a6a8084`，并记录源码探针使用的产品提交。Siftivra 探针基线为 `efebfc344ae18397d2c218ee18735858fd86b619`。RoamSend 主线参考为 `2a050cf6dfde11746c296f049b369288ab31b37d`，源码探针参考开放 PR #9 的 `a073c577be17219466dcbe7ea9cb049457611735`。本地消费者测试需要仓库同级 `source/siftivra` 和 `source/roamsend-pr9` 下的对应干净检出。[版本策略](../compatibility-policy.json)

2026-12-23 只读检查发现 Siftivra 主线快照 `1a95f06` 比探针基线前进 18 个提交。本次只比较了源码，没有运行新快照的探针。[两快照提交比较](https://github.com/bruceblink/Siftivra/compare/efebfc344ae18397d2c218ee18735858fd86b619...1a95f062e023ca492dc94dd7a23aff787d917b86)

- 当前 Siftivra 本地[主题断言](siftivra/src/lib.rs)要求深浅主题的 separator 都是半透明。主线快照 `1a95f06` 把深色主题 separator 改为不透明。更新探针前，应审查它现在代表装饰线还是控件边框，并重新核对控件边框至少 3:1 的对比度。旧探针结果只适用于原固定快照。[深色主题令牌源码](https://github.com/bruceblink/Siftivra/blob/1a95f062e023ca492dc94dd7a23aff787d917b86/apps/desktop/src/design_system.rs)
- Siftivra 主线快照 `1a95f06` 的按钮适配器按 selected 和 pressed 状态改变文字颜色。新快照复验应覆盖普通、选中和按下状态，并核对文字与填充色的对比度。[按钮适配器源码](https://github.com/bruceblink/Siftivra/blob/1a95f062e023ca492dc94dd7a23aff787d917b86/apps/desktop/src/ui_kit/mod.rs)
- RoamSend 开放 PR #9 的第 9 节仍处于 Rune 重构规划阶段。现有探针从产品模型读取传输阶段并生成合成状态消息，不代表 Rune 客户端集成。[PR #9 第 9 节](https://github.com/bruceblink/roamsend/blob/a073c577be17219466dcbe7ea9cb049457611735/docs/MAINLINE.md#L379)

将新 Siftivra 快照纳入验证时，应先审查完整源码差异，再配套更新源码基线、主题断言和按钮状态测试，并对两个固定消费者重新运行本地验证。只移动 `compatibility-policy.json` 中的 SHA 不会更新测试含义或生成新证据。失败后先确认使用的提交和源码，再修正测试前提或保留阻塞状态。

## 共享源码检查

运行源码探针或 G3.3 候选测试前，执行共享源码检查，确认两个产品检出、工作树状态和依赖图符合固定策略。

```sh
python scripts/verify_baseline.py --consumers
```

命令失败时，先检查产品目录、检出提交和未提交修改。基线更新需要先完成源码审查，再配套更新策略及探针。只有候选锁结构检查时无需准备产品源码。

## G3.3 不可变候选

两个候选清单和锁文件固定相同 Rune 来源与 G3.2 组件提交 `d6cbe264d1fae5b2d55b3f8d2134270f02bbd930`。它们共用测试源码，各自保留独立清单和锁文件。此候选没有 G4.1 Notice，也没有生产资格。

候选锁结构检查只读取候选策略、清单和锁文件，因此无需产品源码检出。

```sh
python scripts/check_candidate_locks.py
```

共享源码检查通过后，运行两个固定 G3.2 候选的测试。

```sh
cargo test --locked --manifest-path integration/candidate-siftivra/Cargo.toml -- --nocapture
cargo test --locked --manifest-path integration/candidate-roamsend/Cargo.toml -- --nocapture
```

候选检查验证两组精确依赖来源，并确认生产发布检查拒绝未发布候选。失败时检查候选策略、依赖来源和测试输出。批准新候选后，同时更新两份清单、锁文件和候选记录。

## G4.1 本地 Notice 探针

两个本地 Notice 探针使用当前工作区组件 crate，测试固定产品快照的语义并保留原有 G3.3 探针。共享源码检查通过后，分别运行 Siftivra 和 RoamSend 的探针。

```sh
cargo test --locked --manifest-path integration/siftivra/Cargo.toml
cargo test --locked --manifest-path integration/roamsend/Cargo.toml
```

结果仅覆盖固定快照的本地语义探针。产品集成、品牌视觉、系统输入法和辅助技术仍需单独验收。

## G5 实际产品锁检查

正式发布仍未完成，实际产品锁检查当前为 `NOT_RUN`。发布时需使用获批策略和两个产品实际生成的锁文件，执行以下检查。

```sh
python scripts/check_consumer_locks.py /path/to/siftivra/Cargo.lock /path/to/roamsend/Cargo.lock --policy /path/to/approved-release-policy.json
```

只有发布策略、版本和组件提交获批后，此检查才适用于发布验收。候选锁和本地探针锁不作为实际产品锁。

阶段记录见 [G3.3 配对候选](../docs/g33-paired-consumers.md)、[G4.1 Notice](../docs/g41-status-notice.md) 和 [发布策略](../docs/release-policy.md)。
