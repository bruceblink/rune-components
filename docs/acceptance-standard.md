# 验收标准

验收记录分别标注源码、编译、无头 Runtime、CPU 视觉、原生窗口、真实设备和真实产品证据。每项使用 `PASS`、`FAIL`、`BLOCKED` 或 `NOT_RUN`。不同类型的证据不能互相替代。

## 阶段验收

- G3.0 检查独立 Git 固定 Workspace、许可证、锁文件约束、编译、测试、格式、lint、Gallery 和三平台托管 CI。初次 Windows CPU 视觉检查失败在 G3.1 修复，之后通过 UTF-8 处理和回归检查。
- G3.1 检查旧 API 兼容、新增控件配置、Progress 精确完成语义、两个历史消费者探针、Windows UTF-8 视觉检查和三平台托管 CI。
- G3.2 检查默认主题兼容、系统偏好优先级、状态和焦点保持、32 个参考场景和 32 个主题 CPU 场景，以及三平台托管 CI。
- G3.3 只证明当时固定的消费者源码快照和不可变候选锁。它不代表当前产品提交或生产集成。
- G4.1 工程证据来自 PR #4 head `9509760` 的托管 CI 运行 `51334316018`，其中 Ubuntu、macOS 和 Windows 检查全部通过。该次验收代码树绑定到 `ed8817c` 和 `940a14d`。这项证据不表示当前 `main` 的独立 push CI 已三平台通过。
- G4.2 在固定消费者源码和 Rune revision 上检查 API 适用性与主题按钮行为。Siftivra `3a6e84c` 共 `32/32`，RoamSend PR #9 `a073c57` 共 `4/4`。Siftivra 的对比度数值与合成 Runtime 范围见[G4.2 复核记录](g42-consumer-controls.md)。组件探针验证 API 表达能力，不表示产品已迁移。
- Gallery 的 Progress 回归检查会通过实际 Gallery 控件依次展示 Unknown、Measured 零值、Measured 部分值、Measured 完成但等待验证、Verified，再返回 Unknown。检查同时核对同一无障碍节点的值文本、数值、不可编辑操作和英文与简体中文切换。
- G5 需要三个桌面平台的原生窗口、键盘/鼠标、英文键盘与简体中文输入法、视觉、辅助技术和真实性能证据。日语 UI 和兼容性场景继续保留，日语物理输入法不是当前验收条件。G5 也需要两个真实产品构建、生产锁文件一致性、许可证审查、发布清单和可执行回滚记录。

## 标准本地检查

```sh
rustc -Vv
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --features rune-components-gallery/visual --no-deps -- -D warnings
cargo test --locked --workspace --features rune-components-gallery/visual -- --test-threads=1
python scripts/verify_baseline.py
python scripts/check_candidate_locks.py
python -m unittest discover -s scripts -p 'test_*.py'
```

G4.1 还必须核对 G3.3 候选锁、两个固定产品源码快照和各自的探针结果；验证 Notice 稳定 key、显式 `Static`/`Polite`/`Assertive` 策略，以及额外 16 个 CPU 演示场景。当前消费者源码变更后，先更新来源快照和探针，再报告通过。

视觉检查使用下面的命令顺序。三组共验证 32 个本地化参考场景、32 个主题场景和 16 个 Notice 场景。

```sh
cargo build --locked -p rune-components-gallery --features visual,native-perf
python scripts/run_localized_visual.py target/debug/rune-components-gallery
python scripts/check_localized_visual.py
python scripts/run_theme_visual.py target/debug/rune-components-gallery
python scripts/run_notice_visual.py target/debug/rune-components-gallery
```

在 Windows 上，Gallery 二进制名为 `target/debug/rune-components-gallery.exe`。三平台托管 CI 还必须执行 Gallery 构建和上述视觉场景。原生窗口与设备验收按 [原生平台手册](native-platform.md) 执行。

视觉检查要求 Python 3.11+ 和 `Pillow==11.3.0`。缺少 Pillow 时，先安装 `python -m pip install Pillow==11.3.0`，再运行上述场景。

消费者源码探针要求产品检出与 `compatibility-policy.json` 中的探针提交一致且工作树干净。Siftivra G3.3/G4.1 的历史探针绑定 `efebfc344ae18397d2c218ee18735858fd86b619`。G4.2 的测试来源是 Siftivra `3a6e84c75670525e16d9d6bfe07bec06c2b6179e` 和 RoamSend PR #9 `a073c577be17219466dcbe7ea9cb049457611735`。两者当前适用探针已通过。具体来源、命令和记录见[产品源码验证](../integration/README.md)。

## 原生和真实产品证据

托管 CI 可以证明托管环境中的编译、无头运行和 CPU 视觉路径。它不能证明物理设备、真实窗口、实际 IME、屏幕阅读器或设备端性能。缺少这些证据时，保持 `BLOCKED` 或 `NOT_RUN`。移动平台当前没有验收证据。

设计边界和当前阶段顺序见 [设计与开发计划](01-design-development-plan.md)。设备执行细节见 [原生平台手册](native-platform.md)。
