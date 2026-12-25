# G4.3：三消费者公共状态标签与版本兼容评估

日期：2026-12-26。状态：组件候选；产品迁移及发布仍未通过。

## 1. 固定实际源码

本轮所有者要求从 Siftivra、RoamSend 和 PAP 的 Rune 桌面候选提取确有复用价值的组件。以下为已核验 GitHub 默认分支和在途候选完整提交，不能将 PR 视为已合并生产功能。

- Rune Components [main 76f03286c2d715700f2954274367765aee7808b2](https://github.com/bruceblink/rune-components/tree/76f03286c2d715700f2954274367765aee7808b2)：`Cargo.toml` 固定 Rune/Rune Kit Core canonical Git URL、revision `080b6271e3f0d3e15b2d7c0a718265217a6a8084`，Rust 1.99.1，组件与合同 0.1.0 未发布，GPL-3.0-or-later。
- Siftivra [main 08224deeff12a51ee028ba9f5d123c44a2afcb7b](https://github.com/bruceblink/Siftivra/tree/08224deeff12a51ee028ba9f5d123c44a2afcb7b)，[PR #17 head 33f1720155f6e054791ef3154cac0ead0e57f93f](https://github.com/bruceblink/Siftivra/tree/33f1720155f6e054791ef3154cac0ead0e57f93f)：`apps/desktop/Cargo.toml`、独立 Cargo.lock 固定 Rune `32ca207562f0f043d00773373f914f389ac7dc34`（URL 无 .git），Rust 1.100.1，AGPL-3.0-only；仍使用产品 `apps/desktop/src/ui_kit/mod.rs`，没有正式引入 Rune Components。PR #17 为独立 VNext Feed 领域切片，不是新的 Rune 桌面界面。
- RoamSend [main 7113595c978ca6b14d7588fc995506eceeb27470](https://github.com/bruceblink/roamsend/tree/7113595c978ca6b14d7588fc995506eceeb27470)，[PR #12 head 3e186cba3ec71cc9d387619536b3cd92a9ae987c](https://github.com/bruceblink/roamsend/tree/3e186cba3ec71cc9d387619536b3cd92a9ae987c)：`experiments/rune-r0/Cargo.toml` 固定 Rune/Rune Kit Core `080b6271e3f0d3e15b2d7c0a718265217a6a8084`、组件及合同 `bc7a5291bcbfc8a2a7564adae6aaf68c41b417f2`、Rust 1.99.1。根 Cargo.toml 声明 AGPL-3.0，LICENSE 为 AGPLv3。生产 client 仍为旧基线；R0 未整体验收。已批准视觉原型 `prototypes/native-transfer-workspace` 的 Git tree `6948e6781113b2362464352446f0ba721c968261`。
- PAP [main 8b51082f560b6ad6db88593ea39926e7e6f8fc71](https://github.com/bruceblink/personal-agent-platform/tree/8b51082f560b6ad6db88593ea39926e7e6f8fc71)，[PR #82 head ee9d69640b0238f6bd6d61b4fcc257f8db5df173](https://github.com/bruceblink/personal-agent-platform/tree/ee9d69640b0238f6bd6d61b4fcc257f8db5df173)：主线只已批准 Rune 重写 ADR 0010，旧 GPUI 客户端仍保留。PR #82 内独立 `apps/desktop/rune-du0/Cargo.toml` 使用 Rune `080b6271e3f0d3e15b2d7c0a718265217a6a8084`、组件 `76f03286c2d715700f2954274367765aee7808b2`、Rust 1.100.1、GPL-3.0-only；只连接合成数据合同，未接入真实 Manager 或 SQLite。

Rune 上游使用 MIT。本轮只核对上述实际源码许可证声明。与 PAP 组合时从 GPL-3.0-or-later 选 GPLv3，与 Siftivra/RoamSend 的 AGPLv3 组合应符合 [GPLv3 第 13 节](https://www.gnu.org/licenses/gpl-3.0.html#section13) 及 AGPLv3 第 13 节相应网络交互义务。保留各组件版权、原始许可和第三方通知；不将 PAP 或其他自有代码重新许可、不把源声明等同完整分发或法律审查。不得把 AGPL 产品专属代码抽取到 GPL 库中。本实现只以行为需求为依据独立编写，并委托已固定 MIT Rune 的 Badge，不复制任何消费产品代码。

## 2. 重叠与取舍

- Button：Siftivra `ui_kit/mod.rs`、RoamSend R0 `src/main.rs`、PAP DU0 `src/main.rs` 都有用户操作、忙碌/禁用或导航。复用现有 Button 和官方 IconButton；产品决定请求许可、动作、选择状态。不能将 UI 禁用当作后端授权。
- TextInput：Siftivra 搜索、RoamSend 票据、PAP 后续筛选/选择（当前 DU0 没有输入框）；保持现有输入语义、焦点、IME、只读、disabled 和无效状态。暂不添加产品专有输入。
- Progress：Siftivra 后台读取和持久化状态、RoamSend R0 合成 Progress/后续传输、PAP 未来真实执行显示（DU0 没有真实进度）；既有 Progress 区分 unknown/measured/verified，不能用同一产品状态词推断最终结果。
- Notice：Siftivra `ui_layout.rs` Partial/Stale/Offline 等持久反馈、RoamSend R0 worker Notice、PAP DU0 `source-notice` 都需持久消息；保留已有 Notice 明确的静态/Polite/Assertive 规则。
- 紧凑状态标签：Siftivra `apps/desktop/src/ui_components.rs::bounded_status_label` 与 `ui_layout.rs`、RoamSend 批准原型 `index.html` 的 `transport-badge` 和 decorative status-dot、PAP DU0 `connection-disconnected` 与任务状态文字均有同类需求。应使用官方 Badge 的可审计语义封装，而不是另外复制排版与渲染。
- 页头、导航、列表及数据页：Siftivra 的 Feed/history/detail、RoamSend 的发送/接收/历史/设置、PAP 的六页不同；优先官方容器、虚拟列表/表格、菜单与语义主题。暂不复制造成产品业务耦合的通用 Shell、导航模型或任务模型。后续有两个以上实际相同契约且上游不足的证据再决定封装。

## 3. 本轮最小组件

`status_badge` 与 `status_badge_with_locale` 在 `crates/components/src/status_badge.rs` 使用 Rune Kit Core `Badge`。保持既有 `NoticeTone` 与 key/message 校验；不增加新的域状态枚举、颜色体系或渲染器。五种 tone 映射已有 neutral/success/warning/danger 样式；Info 与 Offline 均使用 neutral，由完整宿主文字区分。状态标签非交互、静态 note，不焦点、不点击、不附加 live region，避免列表状态反复播报；需要即时公告时使用 Notice。标签的完整本地化文本、语言 metadata、可折行、不截断由包装器和上游 Badge 共同处理。宿主仍负责实际显示内容、网络授权、数据来源和状态结算。

Gallery 的独立 `GALLERY_STORY=status-badge` 展示三个合成消费者状态样例及信息/故障样例。两参考主题、四种现有语言、窄宽、增大字号及高对比使用合成数据；不承诺新的产品色板或物理设备验证。实际测试覆盖 blank identity/text 拒绝、语义树 stable key/role/label/language/Live Off/no focus/no action、CPU 截图几何、完整文字。保留既有 Notice 与组件视觉矩阵，新增独立 CPU 检查。真实设备读屏、IME、GPU/窗口验证仍另行验收。

## 4. 三消费者共同版本迁移

当前没有三产品共同生产版本。**不修改任何消费者的在途 PR 或现有 pin。**

1. 保持当前组件基线 080b… 和 Rust 1.99.1 的固定工程门禁。候选 A 为该 revision + 本组件候选 immutable SHA；候选 B 为 Siftivra 已固定 32ca… + 独立兼容候选（实际源码适配后才能比较）。不能为了统一将 Siftivra 降级，或将其他产品未经验证升级；记录 canonical Git URL、唯一 Rune/Rune Kit Core/组件/合同 Git 来源及完整锁。
2. 独立兼容实验双 toolchain 1.99.1 与 1.100.1；对每个候选分别从三个 consumer 固定 commit 建隔离 workspace，保留原测试合同与合成数据，以各自工具链运行 clean locked check/build、全部适用测试、headless 树和真实平台证据。若 1.100.1 不能与整个共同组件候选兼容，不宣布迁移；按实际错误修复或择另一完整 revision。不得跳过真实窗口、生命周期或现有产品安全门禁。
3. 单独完成三产品批准迁移：Siftivra 独立 V1 UI/API 候选及产品回归后引入；RoamSend 必须先通过 R0–R3 再进入 R4 原型界面；PAP 必须按 DU0–DU3 逐步实现与旧 GPUI 等价，D4 依赖 S5。可先把兼容结果写入文档，不提前合并产品 UI 或替换产品独有功能。
4. 只有一组完整 immutable 组件源码与一致 release 版本和 Rune revision 获得三产品独立验收，才将三产品真实 production Cargo.lock 纳入生产版本验证。当前自动化历史双消费者门禁保留；在三消费者真实生产接入的发布候选中，必须扩展该门禁及负向测试并通过，旧双锁通过不能作为三产品发布凭证。任何产品不兼容则暂停正式迁移，不维持无证据的分叉长期版本，不发布。

## 5. 本地真实执行证据

macOS 27.2.1 ARM64 / Apple M5 Pro，Cargo/Rust 1.99.1，固定 Cargo.lock 未更改。本候选在隔离工作区实际通过 Rust workspace 全量测试（41 项）、严格 Clippy、fmt、Gallery `visual,native-perf` 构建、12 项 Python gate 回归及原双候选锁核查（未发布状态正确拒绝生产 gate）。原 32 局部化、32 主题和 16 Notice CPU 视觉矩阵均通过。

新增 16 StatusBadge CPU stories（四种 locale × 两参考产品主题 × 浅/深），240 逻辑宽，增强场景启用高对比、增大字号和 2x。实际检查标签完整、ink/rect 在框内、静态 Note、本文语言与无焦点/点击、非空 PNG 和正确尺寸。三个产品的文字只是合成需求样例，并不证明各产品正式接入、真实任务状态或 PAP 独立色板已验收。物理原生窗口、屏幕阅读器、GPU 及生产应用状态接入本轮 NOT_RUN；不能替代后续三产品和设备门禁。

SHA-256：Cargo.lock `f66ccb3354a4e9d696d3b970290ae50c3c0d173ddb27d73ed939964ff577719f`；Gallery binary `4f039cb74e39dac3a1e435b821e95187617482d7d38a9995d37ff97737777d90`；新增 CPU visual log `04f8754706ed4cbc40a95c260e997205ac2bc2e9c350fe1ce3293de15bdbfb74`；Rust test log `55dc5c5248be3c20910c5d5a9791cdb7f9c10f52edfa0054a863ccec9a5cd43d`。新增 16 场景的检查已加入原三平台 CI，旧检查不削弱。尚无新候选托管结果或正式版本。
