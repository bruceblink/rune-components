use rune::rune_a11y::Role;
use rune::tok::TextStyle;
use rune::{Color, Cx, El, Env, Ime, Runtime, TextEdit, col, el, text, text_input};
use rune_component_contracts::{
    ButtonState, Density, EditMode, InputState, Intent, Locale, ProgressState, ThemePreferences,
    roam_theme, sift_theme,
};
use rune_kit_core::{Button, ButtonVariant, Progress, TextInput};
#[derive(Clone, Copy, Debug)]
enum Variant {
    Raw,
    Kit,
    Wrapped,
}
#[derive(Clone, Copy, Debug)]
enum Consumer {
    Siftivra,
    RoamSend,
}
struct Fixture {
    consumer: Consumer,
    variant: Variant,
    dark: bool,
    mode: EditMode,
    enabled: bool,
    busy: bool,
    presses: u32,
    edit: TextEdit,
    progress: ProgressState,
    intent: Intent,
    button_size: rune_components::ControlSize,
    input_width: rune_components::InputWidth,
    toggled: Option<bool>,
    locale: Locale,
    perf: Option<NativeWorkload>,
    preferences: ThemePreferences,
    components_story: bool,
    notice_story: bool,
}
impl Fixture {
    fn new(
        consumer: Consumer,
        variant: Variant,
        dark: bool,
        mode: EditMode,
        progress: ProgressState,
    ) -> Self {
        Self {
            consumer,
            variant,
            dark,
            mode,
            progress,
            enabled: true,
            busy: false,
            presses: 0,
            edit: TextEdit::default(),
            intent: Intent::Secondary,
            button_size: rune_components::ControlSize::Regular,
            input_width: rune_components::InputWidth::KitDefault,
            toggled: None,
            locale: Locale::En,
            perf: None,
            preferences: ThemePreferences::default(),
            components_story: false,
            notice_story: false,
        }
    }
}
fn activate(s: &mut Fixture) {
    if s.enabled && !s.busy {
        s.presses += 1;
        s.busy = true;
    }
}
fn edit(s: &mut Fixture) -> &mut TextEdit {
    &mut s.edit
}
fn labels(locale: Locale, roam: bool) -> (&'static str, &'static str, &'static str, &'static str) {
    match (locale, roam) {
        (Locale::En, false) => ("Refresh", "Search", "Progress", "Search"),
        (Locale::En, true) => (
            "Receive",
            "Ticket",
            "Progress",
            "Enter a valid transfer ticket",
        ),
        (Locale::ZhHans, false) => ("刷新", "搜索", "进度", "搜索"),
        (Locale::ZhHans, true) => ("接收", "传输票据", "进度", "请输入有效的传输票据"),
        (Locale::ZhHant, false) => ("重新整理", "搜尋", "進度", "搜尋"),
        (Locale::ZhHant, true) => ("接收", "傳輸票據", "進度", "請輸入有效的傳輸票據"),
        (Locale::Ja, false) => ("更新", "検索", "進捗", "検索"),
        (Locale::Ja, true) => (
            "受信",
            "転送チケット",
            "進捗",
            "有効な転送チケットを入力してください",
        ),
    }
}
#[derive(Debug)]
struct NativeWorkload {
    hz: u32,
    start: Option<f64>,
    last_slot: u64,
    updates: u64,
}
impl NativeWorkload {
    fn new(hz: u32) -> Option<Self> {
        matches!(hz, 10 | 60).then_some(Self {
            hz,
            start: None,
            last_slot: 0,
            updates: 0,
        })
    }
}
fn native_poll(s: &mut Fixture, now: f64, tx: &mut rune::Tx) -> bool {
    use std::time::Duration;
    let Some(w) = s.perf.as_mut() else {
        return false;
    };
    let start = *w.start.get_or_insert(now);
    let elapsed = (now - start).max(0.);
    let slot = (elapsed * f64::from(w.hz)).floor() as u64;
    if elapsed >= 12.0 {
        println!(
            "native_workload_end,{},elapsed_s={elapsed:.6},slots={slot},updates={}",
            w.hz, w.updates
        );
        s.perf = None;
        tx.quit();
        return false;
    }
    let next = (slot + 1) as f64 / f64::from(w.hz);
    tx.wake_after(Duration::from_secs_f64((next - elapsed).max(0.001)));
    if slot <= w.last_slot {
        return false;
    }
    let skipped = slot - w.last_slot - 1;
    w.last_slot = slot;
    w.updates += 1;
    s.progress = ProgressState::Measured {
        done: slot % 100,
        total: 100,
    };
    if elapsed >= 2.0 {
        println!(
            "native_workload_sample,{},{slot},{elapsed:.6},{skipped}",
            w.hz
        );
    }
    true
}
fn theme_spec(s: &Fixture) -> rune_components::ThemeSpec {
    if matches!(s.consumer, Consumer::RoamSend) {
        roam_theme(s.dark)
    } else {
        sift_theme(s.dark)
    }
}
fn view(s: &Fixture, cx: &mut Cx<Fixture>) -> El {
    let k = rune_components::view_theme_kit(theme_spec(s).into(), s.preferences, cx)
        .expect("validated reference product theme");
    component_view(s, &k)
}
fn component_view(s: &Fixture, k: &rune_kit_core::Kit) -> El {
    let roam = matches!(s.consumer, Consumer::RoamSend);
    let spec = theme_spec(s);
    let semantic = spec.semantics();
    let (action, field, progress_label, description) = labels(s.locale, roam);
    let state = ButtonState {
        enabled: s.enabled,
        busy: s.busy,
        toggled: s.toggled,
    };
    let input = InputState {
        mode: s.mode,
        invalid: roam,
        required: roam,
    };
    let fraction = s.progress.fraction().expect("fixture validated");
    let value = if s.locale == Locale::En && !matches!(s.variant, Variant::Wrapped) {
        match s.progress {
            ProgressState::Measured { done, total } => format!("{done} / {total}"),
            _ => s.progress.value_text().unwrap(),
        }
    } else {
        s.progress.value_text_for(s.locale).unwrap()
    };
    let color = |[r, g, b]: [u8; 3]| Color::srgb_u8(r, g, b);
    let (b, i, p) = match s.variant {
        Variant::Raw => {
            let b = el()
                .key("action")
                .role("button")
                .label(action)
                .disabled(!state.accepts_activation())
                .focusable(state.accepts_activation())
                .busy(s.busy)
                .size(180., 44.)
                .radius(spec.control_radius)
                .fill(color(semantic.surface))
                .center()
                .child(text(action).color(color(semantic.text)))
                .on_press(activate);
            let i = text_input(&s.edit, TextStyle::new(14., 400.))
                .key("field")
                .label(field)
                .single_line()
                .focusable(input.focusable())
                .disabled(s.mode == EditMode::Disabled)
                .read_only(s.mode == EditMode::ReadOnly)
                .invalid(input.invalid)
                .required(input.required)
                .on_edit(edit)
                .size(280., 32.);
            let mut p = col()
                .key("progress")
                .role("progressbar")
                .label(progress_label)
                .a11y_value(value.clone())
                .child(text(value.clone()).color(color(semantic.text)));
            if let Some(f) = fraction {
                p = p
                    .range_value(f as f64, 0., 1.)
                    .child(el().w(180. * f).h(6.).fill(color(spec.accent)));
            }
            (b, i, p)
        }
        Variant::Kit => (
            Button::new(action)
                .variant(if s.busy {
                    ButtonVariant::Loading
                } else {
                    ButtonVariant::Neutral
                })
                .disabled(!state.accepts_activation())
                .on_press(activate)
                .build(k)
                .key("action"),
            TextInput::new(&s.edit)
                .label(field)
                .required(input.required)
                .invalid(input.invalid)
                .disabled(s.mode == EditMode::Disabled)
                .read_only(s.mode == EditMode::ReadOnly)
                .on_edit(edit)
                .build(k)
                .key("field"),
            Progress::new(fraction)
                .label(progress_label)
                .value_text(value)
                .show_value()
                .build(k)
                .key("progress"),
        ),
        Variant::Wrapped => (
            rune_components::button_with_presentation(
                "action",
                action,
                state,
                rune_components::ButtonPresentation {
                    intent: s.intent,
                    size: s.button_size,
                    help: None,
                },
                k,
                activate,
            ),
            rune_components::input_with_config(
                "field",
                field,
                &s.edit,
                input,
                rune_components::InputConfig {
                    presentation: rune_components::InputPresentation {
                        options: rune_components::InputOptions {
                            placeholder: field,
                            description: if roam { Some(description) } else { None },
                        },
                        direction: Some(if roam {
                            rune::Direction::Ltr
                        } else {
                            rune::Direction::Auto
                        }),
                        language: Some(s.locale),
                    },
                    width: s.input_width,
                },
                k,
                edit,
            ),
            rune_components::progress_with_locale(
                "progress",
                progress_label,
                s.progress,
                s.locale,
                k,
            )
            .unwrap(),
        ),
    };
    let group = col();
    let group = if s.input_width == rune_components::InputWidth::Fill
        && matches!(s.variant, Variant::Wrapped)
    {
        group.w_full()
    } else {
        group.w(280.)
    };
    group
        .gap(s.preferences.density.spacing().normal)
        .fill(color(spec.canvas))
        .child(b)
        .child(i)
        .child(p)
}
fn probe(c: Consumer, v: Variant, dark: bool, mode: EditMode, progress: ProgressState, width: f32) {
    let mut rt = Runtime::new(
        Fixture::new(c, v, dark, mode, progress),
        view,
        (width, 240.),
        Env::new(dark, 1.),
    );
    rt.frame(0.);
    let (x, y) = rt.find("action").expect("button mounted");
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.016);
    assert_eq!(rt.state.presses, 1);
    let (x, y) = rt.find("action").unwrap();
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.032);
    assert_eq!(rt.state.presses, 1);
    rt.update(|_, tx| tx.focus("field", false));
    rt.frame(0.048);
    rt.ime(Ime::Preedit("汉".into(), None, Vec::new()));
    rt.frame(0.064);
    rt.ime(Ime::Commit("汉字".into()));
    rt.frame(0.080);
    assert_eq!(
        rt.state.edit.text,
        if mode == EditMode::Editable {
            "汉字"
        } else {
            ""
        }
    );
    let t = rt.accessibility_tree();
    if width == 390. && mode == EditMode::Editable && progress == ProgressState::Unknown {
        println!("tree={c:?}/{v:?}/dark={dark}: {t:?}");
    }
    let node = |role| {
        &t.nodes
            .iter()
            .find(|(_, n)| n.role() == role)
            .expect("role")
            .1
    };
    let b = node(Role::Button);
    let i = node(Role::TextInput);
    let p = node(Role::ProgressIndicator);
    assert!(b.is_disabled());
    assert_eq!(b.is_busy(), !matches!(v, Variant::Kit));
    if mode != EditMode::Disabled {
        assert_eq!(i.is_read_only(), mode == EditMode::ReadOnly);
    }
    assert_eq!(i.is_disabled(), mode == EditMode::Disabled);
    assert_eq!(
        p.numeric_value(),
        progress.fraction().unwrap().map(f64::from)
    );
    if matches!(v, Variant::Wrapped) {
        assert_eq!(p.value(), Some(progress.value_text().unwrap().as_str()));
    }
    println!(
        "case={c:?}/{v:?}/dark={dark}/{mode:?}/{progress:?}/width={width} busy={} presses={} input={:?} progress={:?} value={:?}",
        b.is_busy(),
        rt.state.presses,
        rt.state.edit.text,
        p.numeric_value(),
        p.value()
    );
}
fn suite() {
    for c in [Consumer::Siftivra, Consumer::RoamSend] {
        for v in [Variant::Raw, Variant::Kit, Variant::Wrapped] {
            for dark in [false, true] {
                for mode in [EditMode::Editable, EditMode::ReadOnly, EditMode::Disabled] {
                    for p in [
                        ProgressState::Unknown,
                        ProgressState::Measured {
                            done: 0,
                            total: 100,
                        },
                        ProgressState::Measured {
                            done: 50,
                            total: 100,
                        },
                        ProgressState::Measured {
                            done: 100,
                            total: 100,
                        },
                        ProgressState::Verified,
                    ] {
                        for width in [320., 390., 900.] {
                            probe(c, v, dark, mode, p, width);
                        }
                    }
                }
            }
        }
    }
}
fn init() -> Fixture {
    let consumer = if std::env::var("GALLERY_PRODUCT").as_deref() == Ok("roam") {
        Consumer::RoamSend
    } else {
        Consumer::Siftivra
    };
    let dark = std::env::var("GALLERY_THEME").as_deref() != Ok("light");
    let progress = if matches!(consumer, Consumer::RoamSend) {
        ProgressState::Measured {
            done: 50,
            total: 100,
        }
    } else {
        ProgressState::Unknown
    };
    let mode = match std::env::var("GALLERY_INPUT").as_deref() {
        Ok("readonly") => EditMode::ReadOnly,
        Ok("disabled") => EditMode::Disabled,
        _ => EditMode::Editable,
    };
    let progress = match std::env::var("GALLERY_PROGRESS").as_deref() {
        Ok("unknown") => ProgressState::Unknown,
        Ok("zero") => ProgressState::Measured {
            done: 0,
            total: 100,
        },
        Ok("full") => ProgressState::Measured {
            done: 100,
            total: 100,
        },
        Ok("verified") => ProgressState::Verified,
        _ => progress,
    };
    let mut s = Fixture::new(consumer, Variant::Wrapped, dark, mode, progress);
    s.busy = std::env::var("GALLERY_BUSY").as_deref() == Ok("1");
    s.enabled = std::env::var("GALLERY_DISABLED").as_deref() != Ok("1");
    s.intent = match std::env::var("GALLERY_INTENT").as_deref() {
        Ok("primary") => Intent::Primary,
        Ok("destructive") => Intent::Destructive,
        _ => Intent::Secondary,
    };
    s.button_size = match std::env::var("GALLERY_BUTTON_SIZE").as_deref() {
        Ok("mini") => rune_components::ControlSize::Mini,
        Ok("small") => rune_components::ControlSize::Small,
        Ok("large") => rune_components::ControlSize::Large,
        Ok("extra-large") => rune_components::ControlSize::ExtraLarge,
        _ => rune_components::ControlSize::Regular,
    };
    s.input_width = if std::env::var("GALLERY_INPUT_WIDTH").as_deref() == Ok("fill") {
        rune_components::InputWidth::Fill
    } else {
        rune_components::InputWidth::KitDefault
    };
    s.toggled = match std::env::var("GALLERY_TOGGLED").as_deref() {
        Ok("1") => Some(true),
        Ok("0") => Some(false),
        _ => None,
    };
    if let Ok(tag) = std::env::var("GALLERY_LOCALE") {
        s.locale = Locale::from_tag(&tag).unwrap_or_else(|| {
            eprintln!("unsupported GALLERY_LOCALE={tag}; explicit English fallback");
            Locale::En
        });
    }
    if let Ok(rate) = std::env::var("GALLERY_PERF_HZ") {
        s.perf = rate.parse().ok().and_then(NativeWorkload::new);
        if s.perf.is_none() {
            eprintln!("GALLERY_PERF_HZ must be 10 or 60");
        }
    }
    s.components_story = std::env::var("GALLERY_STORY").as_deref() == Ok("components");
    s.notice_story = std::env::var("GALLERY_STORY").as_deref() == Ok("notice");
    s.preferences = ThemePreferences {
        density: match std::env::var("GALLERY_DENSITY").as_deref() {
            Ok("compact") => Density::Compact,
            Ok("comfortable") => Density::Comfortable,
            _ => Density::Reference,
        },
        larger_text: std::env::var("GALLERY_LARGER_TEXT").as_deref() == Ok("1"),
        increased_contrast: std::env::var("GALLERY_HIGH_CONTRAST").as_deref() == Ok("1"),
        reduced_motion: std::env::var("GALLERY_REDUCED_MOTION").as_deref() == Ok("1"),
    };
    s
}
// Gallery chrome is localized independently of the library's progress catalog.
fn local(locale: Locale, values: [&'static str; 4]) -> &'static str {
    values[match locale {
        Locale::En => 0,
        Locale::ZhHans => 1,
        Locale::ZhHant => 2,
        Locale::Ja => 3,
    }]
}
fn notice_gallery(s: &Fixture, k: &rune_kit_core::Kit) -> El {
    use rune_components::{
        NoticeAnnouncement as A, NoticeState, NoticeTone as T, notice_with_locale,
    };
    let l = |values| local(s.locale, values);
    let entries = [
        (
            "notice-info",
            T::Info,
            A::Static,
            l([
                "Information: local cache is available",
                "提示：本地缓存可用",
                "提示：本機快取可用",
                "情報：ローカルキャッシュを利用できます",
            ]),
        ),
        (
            "notice-success",
            T::Success,
            A::Polite,
            l([
                "Success: settings saved",
                "成功：设置已保存",
                "成功：設定已儲存",
                "成功：設定を保存しました",
            ]),
        ),
        (
            "notice-warning",
            T::Warning,
            A::Polite,
            l([
                "Warning: waiting for connection",
                "警告：等待连接",
                "警告：等待連線",
                "警告：接続を待っています",
            ]),
        ),
        (
            "notice-error",
            T::Error,
            A::Assertive,
            l([
                "Error: invalid transfer ticket",
                "错误：传输票据无效",
                "錯誤：傳輸票據無效",
                "エラー：転送チケットが無効です",
            ]),
        ),
        (
            "notice-offline",
            T::Offline,
            A::Static,
            l([
                "Offline: local data remains available",
                "离线：本地数据仍可用",
                "離線：本機資料仍可用",
                "オフライン：ローカルデータは引き続き利用できます",
            ]),
        ),
    ];
    col()
        .w_full()
        .gap(s.preferences.density.spacing().normal)
        .children(entries.map(|(key, tone, announcement, message)| {
            notice_with_locale(
                key,
                message,
                NoticeState::new(tone, announcement),
                s.locale,
                k,
            )
            .expect("nonblank gallery notice")
        }))
}
fn gallery_view(s: &Fixture, cx: &mut Cx<Fixture>) -> El {
    let k = rune_components::view_theme_kit(theme_spec(s).into(), s.preferences, cx)
        .expect("validated reference product theme");
    if s.notice_story {
        return col()
            .w_full()
            .padding(16.)
            .fill(k.c.page)
            .child(notice_gallery(s, &k))
            .lang(s.locale.tag());
    }
    if s.perf.is_some() || s.components_story {
        return col()
            .gap(16.)
            .padding(16.)
            .fill(k.c.page)
            .child(text(format!("{:?} / {:?}", s.consumer, s.intent)).color(k.c.text_base))
            .child(component_view(s, &k))
            .lang(s.locale.tag());
    }
    let l = |values| local(s.locale, values);
    let control = |key: &str, label: &str, action: fn(&mut Fixture)| {
        Button::new(label).on_press(action).build(&k).key(key)
    };
    let toggle = |key: &str, label: &str, on: bool, action: fn(&mut Fixture)| {
        let status = if on {
            l(["On", "开", "開", "オン"])
        } else {
            l(["Off", "关", "關", "オフ"])
        };
        Button::new(format!("{label}: {status}"))
            .pressed(on)
            .on_press(action)
            .build(&k)
            .key(key)
    };
    let spacing = s.preferences.density.spacing();
    let density = match s.preferences.density {
        Density::Reference => l(["Reference", "参考", "參考", "標準"]),
        Density::Compact => l(["Compact", "紧凑", "緊湊", "コンパクト"]),
        Density::Comfortable => l(["Comfortable", "宽松", "寬鬆", "ゆったり"]),
    };
    col()
        .h_full()
        .w_full()
        .scroll(rune::ScrollSpec::default())
        .gap(spacing.normal)
        .padding(spacing.normal)
        .fill(k.c.page)
        .lang(s.locale.tag())
        .child(
            text(format!(
                "Rune Components / {:?} / {:?}",
                s.consumer, s.variant
            ))
            .color(k.c.text_base),
        )
        .child(component_view(s, &k))
        .child(
            text(l([
                "Theme and accessibility",
                "主题与无障碍",
                "主題與無障礙",
                "テーマとアクセシビリティ",
            ]))
            .color(k.c.text_base),
        )
        .child(control(
            "theme-density",
            &format!("{}: {density}", l(["Density", "密度", "密度", "密度"])),
            |s| {
                s.preferences.density = match s.preferences.density {
                    Density::Reference => Density::Compact,
                    Density::Compact => Density::Comfortable,
                    Density::Comfortable => Density::Reference,
                }
            },
        ))
        .child(toggle(
            "theme-text",
            l([
                "Larger text (125%+)",
                "放大文字（至少 125%）",
                "放大文字（至少 125%）",
                "文字拡大（125%以上）",
            ]),
            s.preferences.larger_text,
            |s| s.preferences.larger_text = !s.preferences.larger_text,
        ))
        .child(toggle(
            "theme-contrast",
            l([
                "Increase contrast",
                "增强对比度",
                "增強對比度",
                "コントラストを上げる",
            ]),
            s.preferences.increased_contrast,
            |s| s.preferences.increased_contrast = !s.preferences.increased_contrast,
        ))
        .child(toggle(
            "theme-motion",
            l([
                "Reduce motion",
                "减少动态效果",
                "減少動態效果",
                "視差効果を減らす",
            ]),
            s.preferences.reduced_motion,
            |s| s.preferences.reduced_motion = !s.preferences.reduced_motion,
        ))
        .child(control(
            "theme-language",
            &format!(
                "{}: {}",
                l(["Language", "语言", "語言", "言語"]),
                s.locale.tag()
            ),
            |s| {
                s.locale = match s.locale {
                    Locale::En => Locale::ZhHans,
                    Locale::ZhHans => Locale::ZhHant,
                    Locale::ZhHant => Locale::Ja,
                    Locale::Ja => Locale::En,
                }
            },
        ))
        .child(control(
            "theme-scheme",
            l([
                "Switch light/dark",
                "切换亮暗主题",
                "切換亮暗主題",
                "明暗テーマ切替",
            ]),
            |s| s.dark = !s.dark,
        ))
        .child(control(
            "product",
            l(["Switch product", "切换产品", "切換產品", "製品切替"]),
            |s| {
                s.consumer = match s.consumer {
                    Consumer::Siftivra => Consumer::RoamSend,
                    Consumer::RoamSend => Consumer::Siftivra,
                }
            },
        ))
        .child(control(
            "implementation",
            l(["Switch implementation", "切换实现", "切換實作", "実装切替"]),
            |s| {
                s.variant = match s.variant {
                    Variant::Raw => Variant::Kit,
                    Variant::Kit => Variant::Wrapped,
                    Variant::Wrapped => Variant::Raw,
                }
            },
        ))
        .child(control(
            "input-mode",
            l([
                "Cycle input mode",
                "切换输入模式",
                "切換輸入模式",
                "入力モード切替",
            ]),
            |s| {
                s.mode = match s.mode {
                    EditMode::Editable => EditMode::ReadOnly,
                    EditMode::ReadOnly => EditMode::Disabled,
                    EditMode::Disabled => EditMode::Editable,
                }
            },
        ))
        .child(control(
            "progress-state",
            l(["Cycle progress", "切换进度状态", "切換進度狀態", "進捗切替"]),
            |s| {
                s.progress = match s.progress {
                    ProgressState::Unknown => ProgressState::Measured {
                        done: 50,
                        total: 100,
                    },
                    ProgressState::Measured { done: 50, .. } => ProgressState::Measured {
                        done: 100,
                        total: 100,
                    },
                    ProgressState::Measured { .. } => ProgressState::Verified,
                    ProgressState::Verified => ProgressState::Unknown,
                }
            },
        ))
        .child(control(
            "reset-action",
            l(["Reset action", "重置操作", "重設操作", "操作リセット"]),
            |s| {
                s.busy = false;
                s.presses = 0;
            },
        ))
        .child(toggle(
            "enable-action",
            l(["Enable action", "启用操作", "啟用操作", "操作を有効にする"]),
            s.enabled,
            |s| s.enabled = !s.enabled,
        ))
        .child(control(
            "intent",
            l([
                "Cycle button intent (wrapped)",
                "切换按钮语义（封装）",
                "切換按鈕語義（封裝）",
                "ボタン用途切替（ラッパー）",
            ]),
            |s| {
                s.intent = match s.intent {
                    Intent::Primary => Intent::Secondary,
                    Intent::Secondary => Intent::Destructive,
                    Intent::Destructive => Intent::Primary,
                };
            },
        ))
        .child(control(
            "size",
            l([
                "Cycle button size (wrapped)",
                "切换按钮尺寸（封装）",
                "切換按鈕尺寸（封裝）",
                "ボタンサイズ切替（ラッパー）",
            ]),
            |s| {
                use rune_components::ControlSize::*;
                s.button_size = match s.button_size {
                    Mini => Small,
                    Small => Regular,
                    Regular => Large,
                    Large => ExtraLarge,
                    _ => Mini,
                };
            },
        ))
        .child(control(
            "toggle",
            l([
                "Cycle toggle state (wrapped)",
                "切换开关状态（封装）",
                "切換開關狀態（封裝）",
                "トグル状態切替（ラッパー）",
            ]),
            |s| {
                s.toggled = match s.toggled {
                    None => Some(false),
                    Some(false) => Some(true),
                    Some(true) => None,
                };
            },
        ))
        .child(control(
            "width",
            l([
                "Toggle input width (wrapped)",
                "切换输入宽度（封装）",
                "切換輸入寬度（封裝）",
                "入力幅切替（ラッパー）",
            ]),
            |s| {
                use rune_components::InputWidth::*;
                s.input_width = match s.input_width {
                    KitDefault => Fill,
                    Fill => KitDefault,
                };
            },
        ))
        .child(notice_gallery(s, &k))
}
fn benchmark() {
    use std::time::Instant;
    let variants = [Variant::Raw, Variant::Kit, Variant::Wrapped];
    let mut seed = 0x22a17_u64;
    let fixture = |v| {
        Fixture::new(
            Consumer::RoamSend,
            v,
            true,
            EditMode::Editable,
            ProgressState::Measured {
                done: 50,
                total: 100,
            },
        )
    };
    let mut order = [0usize, 1, 2];
    // Randomized blocks; each implementation receives identical warmup and measured workloads.
    for block in 0..36 {
        for i in (1..3).rev() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            order.swap(i, ((seed >> 32) as usize) % (i + 1));
        }
        for idx in order {
            let v = variants[idx];
            let start = Instant::now();
            let mut rt = Runtime::new(fixture(v), view, (390., 240.), Env::new(true, 1.));
            rt.frame(0.);
            std::hint::black_box(rt.accessibility_tree());
            let us = start.elapsed().as_micros();
            if block >= 6 {
                println!("sample,create,{v:?},{block},0,{us}");
            }
            for rate in [10u32, 60] {
                for i in 0u32..12 {
                    let start = Instant::now();
                    rt.update(|s, _| {
                        s.progress = ProgressState::Measured {
                            done: u64::from(i + 1),
                            total: 100,
                        }
                    });
                    rt.frame(1.0 / f64::from(rate));
                    std::hint::black_box(rt.accessibility_tree());
                    let us = start.elapsed().as_micros();
                    if block >= 6 {
                        println!("sample,update{rate},{v:?},{block},{i},{us}");
                    }
                }
            }
        }
    }
}
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("--native") => {
            let mut spec =
                rune::AppSpec::new("Rune Components Gallery", (420., 650.), init, gallery_view);
            spec.min_size = Some((320., 300.));
            spec.poll = Some(native_poll);
            rune::App::new(spec).args(std::env::args().skip(2)).run()
        }
        Some("--bench") => benchmark(),
        _ => suite(),
    }
}
#[test]
fn three_way_gallery() {
    suite();
}

#[test]
fn wrapper_rejects_invalid_progress_before_render() {
    let k = rune_components::kit(sift_theme(true));
    for p in [
        ProgressState::Measured { done: 0, total: 0 },
        ProgressState::Measured { done: 2, total: 1 },
    ] {
        assert!(rune_components::progress("p", "Progress", p, &k).is_err());
    }
}
#[test]
fn keyboard_activation_and_readonly_focus() {
    use rune::{Key, KeyEvent, Mods};
    for variant in [Variant::Raw, Variant::Kit, Variant::Wrapped] {
        let mut rt = Runtime::new(
            Fixture::new(
                Consumer::RoamSend,
                variant,
                true,
                EditMode::ReadOnly,
                ProgressState::Unknown,
            ),
            view,
            (390., 240.),
            Env::new(true, 1.),
        );
        rt.frame(0.);
        rt.update(|_, tx| tx.focus("action", true));
        rt.frame(0.016);
        rt.key(KeyEvent {
            key: Key::Text(" ".into()),
            mods: Mods::default(),
        });
        rt.key_up(KeyEvent {
            key: Key::Text(" ".into()),
            mods: Mods::default(),
        });
        rt.frame(0.032);
        assert_eq!(rt.state.presses, 1);
        rt.key(KeyEvent {
            key: Key::Text(" ".into()),
            mods: Mods::default(),
        });
        rt.key_up(KeyEvent {
            key: Key::Text(" ".into()),
            mods: Mods::default(),
        });
        rt.frame(0.048);
        assert_eq!(rt.state.presses, 1);
        rt.update(|_, tx| tx.focus("field", true));
        rt.frame(0.064);
        let t = rt.accessibility_tree();
        let focused = t.nodes.iter().find(|(id, _)| *id == t.focus).unwrap();
        assert_eq!(focused.1.role(), Role::TextInput);
        assert!(focused.1.is_read_only());
        println!(
            "keyboard={variant:?} presses={} focus={:?}",
            rt.state.presses,
            focused.1.role()
        );
    }
}

#[test]
fn stable_public_api_intents_toggle_and_input_description() {
    for intent in [Intent::Primary, Intent::Secondary, Intent::Destructive] {
        for toggled in [None, Some(false), Some(true)] {
            for enabled in [false, true] {
                for busy in [false, true] {
                    let mut s = Fixture::new(
                        Consumer::RoamSend,
                        Variant::Wrapped,
                        true,
                        EditMode::Editable,
                        ProgressState::Measured {
                            done: 100,
                            total: 100,
                        },
                    );
                    s.intent = intent;
                    s.toggled = toggled;
                    s.enabled = enabled;
                    s.busy = busy;
                    let mut rt = Runtime::new(s, view, (390., 240.), Env::new(true, 1.));
                    rt.frame(0.);
                    let t = rt.accessibility_tree();
                    let b = t
                        .nodes
                        .iter()
                        .find(|(_, n)| n.role() == Role::Button)
                        .unwrap()
                        .1
                        .clone();
                    assert_eq!(b.is_disabled(), !enabled || busy);
                    assert_eq!(b.is_busy(), busy);
                    assert_eq!(
                        b.toggled(),
                        toggled.map(|on| if on {
                            rune::rune_a11y::Toggled::True
                        } else {
                            rune::rune_a11y::Toggled::False
                        }),
                        "{intent:?} {toggled:?} {enabled} {busy}"
                    );
                    let i = t
                        .nodes
                        .iter()
                        .find(|(_, n)| n.role() == Role::TextInput)
                        .unwrap()
                        .1
                        .clone();
                    assert_eq!(i.description(), Some("Enter a valid transfer ticket"));
                    assert!(i.is_required());
                    let p = t
                        .nodes
                        .iter()
                        .find(|(_, n)| n.role() == Role::ProgressIndicator)
                        .unwrap()
                        .1
                        .clone();
                    assert_eq!(p.value(), Some("Awaiting verification"));
                    let (x, y) = rt.find("action").unwrap();
                    rt.pointer_down(x, y);
                    rt.pointer_up(x, y);
                    rt.frame(0.016);
                    assert_eq!(rt.state.presses, u32::from(enabled && !busy));
                }
            }
        }
    }
}

#[test]
fn locale_switch_keeps_state_and_accessible_progress() {
    for locale in Locale::ALL {
        for consumer in [Consumer::Siftivra, Consumer::RoamSend] {
            for dark in [false, true] {
                let mut s = Fixture::new(
                    consumer,
                    Variant::Wrapped,
                    dark,
                    EditMode::Editable,
                    ProgressState::Measured {
                        done: 100,
                        total: 100,
                    },
                );
                s.locale = locale;
                let mut rt = Runtime::new(s, view, (320., 240.), Env::new(dark, 1.));
                rt.frame(0.);
                let t = rt.accessibility_tree();
                let p = &t
                    .nodes
                    .iter()
                    .find(|(_, n)| n.role() == Role::ProgressIndicator)
                    .unwrap()
                    .1;
                assert_eq!(
                    p.value(),
                    Some(
                        ProgressState::Measured {
                            done: 100,
                            total: 100
                        }
                        .value_text_for(locale)
                        .unwrap()
                        .as_str()
                    )
                );
                assert_eq!(p.numeric_value(), Some(1.));
                rt.update(|_, tx| tx.focus("field", true));
                rt.frame(0.016);
                rt.ime(Ime::Commit("日本語汉字".into()));
                rt.frame(0.016);
                rt.update(|s, _| {
                    s.locale = Locale::En;
                    s.progress = ProgressState::Verified;
                });
                rt.frame(0.016);
                assert_eq!(rt.state.edit.text, "日本語汉字");
                let t = rt.accessibility_tree();
                let p = &t
                    .nodes
                    .iter()
                    .find(|(_, n)| n.role() == Role::ProgressIndicator)
                    .unwrap()
                    .1;
                assert_eq!(p.value(), Some("Verified"));
                println!(
                    "locale_case={:?}/{consumer:?}/{dark} state preserved",
                    locale
                );
            }
        }
    }
}
#[test]
fn synthetic_ime_cancel_reconversion_and_paste_modes() {
    use rune::ClipboardContent;
    for mode in [EditMode::Editable, EditMode::ReadOnly, EditMode::Disabled] {
        let mut s = Fixture::new(
            Consumer::Siftivra,
            Variant::Wrapped,
            true,
            mode,
            ProgressState::Unknown,
        );
        s.locale = Locale::Ja;
        let mut rt = Runtime::new(s, view, (390., 240.), Env::new(true, 1.));
        rt.frame(0.);
        rt.update(|_, tx| tx.focus("field", true));
        rt.frame(0.016);
        rt.ime(Ime::Preedit("にほん".into(), None, Vec::new()));
        rt.frame(0.016);
        assert!(rt.state.edit.text.is_empty());
        rt.ime(Ime::Preedit("".into(), None, Vec::new()));
        rt.frame(0.016);
        assert!(rt.state.edit.text.is_empty());
        rt.ime(Ime::Commit("日本".into()));
        rt.frame(0.016);
        if mode == EditMode::Editable {
            assert_eq!(rt.state.edit.text, "日本");
            rt.ime(Ime::Select(0.."日本".len()));
            rt.frame(0.016);
            rt.ime(Ime::Commit("你好".into()));
            rt.frame(0.016);
            assert_eq!(rt.state.edit.text, "你好");
        } else {
            assert!(rt.state.edit.text.is_empty());
        }
        rt.update(|_, tx| tx.request_paste());
        rt.frame(0.016);
        for req in rt.take_paste_requests() {
            rt.complete_paste(req.id, Some(ClipboardContent::new(" العربية é 🧪")));
        }
        rt.frame(0.016);
        if mode == EditMode::Editable {
            assert_eq!(rt.state.edit.text, "你好 العربية é 🧪");
        } else {
            assert!(rt.state.edit.text.is_empty());
        }
        println!("synthetic_ime_paste={mode:?} pass");
    }
}

#[test]
fn scoped_api_layout_and_state_remain_compatible() {
    use rune_components::button::{ButtonPresentation, ControlSize, button_with_presentation};
    use rune_components::text_input::{InputConfig, InputWidth, input_with_config};
    fn custom_view(s: &Fixture, _: &mut Cx<Fixture>) -> El {
        let kit = rune_components::theme::kit(sift_theme(s.dark));
        col().child(
            col()
                .key("layout")
                .w(350.)
                .gap(8.)
                .child(button_with_presentation(
                    "action",
                    "Refresh",
                    ButtonState::new(s.enabled)
                        .with_busy(s.busy)
                        .with_toggle(s.toggled),
                    ButtonPresentation {
                        size: s.button_size,
                        help: Some("Refresh feed"),
                        ..Default::default()
                    },
                    &kit,
                    activate,
                ))
                .child(input_with_config(
                    "field",
                    "Search",
                    &s.edit,
                    InputState::new(s.mode).with_validation(true, true),
                    InputConfig {
                        width: s.input_width,
                        ..Default::default()
                    },
                    &kit,
                    edit,
                ))
                .child(
                    rune_components::progress::progress("progress", "Progress", s.progress, &kit)
                        .unwrap(),
                ),
        )
    }
    let mut s = Fixture::new(
        Consumer::Siftivra,
        Variant::Wrapped,
        false,
        EditMode::Editable,
        ProgressState::measured(1, 2).unwrap(),
    );
    s.button_size = ControlSize::Mini;
    let mut rt = Runtime::new(s, custom_view, (390., 240.), Env::new(false, 1.));
    rt.frame(0.);
    let rect = |rt: &Runtime<Fixture>, key: &str| {
        rt.elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(key))
            .expect(key)
            .rect
    };
    let mini = rect(&rt, "action")[3];
    let width = rect(&rt, "field")[2];
    rt.update(|s, _| {
        s.button_size = ControlSize::Regular;
        s.input_width = InputWidth::Fill;
        s.toggled = Some(true);
    });
    for _ in 0..90 {
        rt.frame(1.0 / 60.0);
    }
    assert!(rect(&rt, "action")[3] > mini);
    assert!(rect(&rt, "field")[2] > width);
    assert!(
        (rect(&rt, "field")[2] - rect(&rt, "layout")[2]).abs() < 1.,
        "field {:?}, layout {:?}",
        rect(&rt, "field"),
        rect(&rt, "layout")
    );
    let tree = rt.accessibility_tree();
    let b = &tree
        .nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Button)
        .unwrap()
        .1;
    assert_eq!(b.toggled(), Some(rune::rune_a11y::Toggled::True));
    let i = &tree
        .nodes
        .iter()
        .find(|(_, n)| n.role() == Role::TextInput)
        .unwrap()
        .1;
    assert!(i.is_required());
    rt.update(|_, tx| tx.focus("field", true));
    rt.frame(0.032);
    rt.ime(Ime::Commit("测试".into()));
    rt.frame(0.048);
    rt.update(|s, _| {
        s.mode = EditMode::ReadOnly;
        s.input_width = InputWidth::KitDefault;
    });
    rt.frame(0.064);
    rt.ime(Ime::Commit("拒绝".into()));
    rt.frame(0.080);
    assert_eq!(rt.state.edit.text, "测试");
    let (x, y) = rt.find("action").unwrap();
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.096);
    assert_eq!(rt.state.presses, 1);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.112);
    assert_eq!(rt.state.presses, 1);
}

#[test]
fn theme_changes_preserve_edit_focus_and_progress() {
    for consumer in [Consumer::RoamSend, Consumer::Siftivra] {
        let mut s = Fixture::new(
            consumer,
            Variant::Wrapped,
            false,
            EditMode::Editable,
            ProgressState::measured(100, 100).unwrap(),
        );
        s.input_width = rune_components::InputWidth::Fill;
        let mut rt = Runtime::new(s, view, (390., 360.), Env::new(false, 1.));
        rt.frame(0.);
        rt.update(|_, tx| tx.focus("field", true));
        rt.frame(0.016);
        rt.ime(Ime::Commit("日本語 العربية".into()));
        rt.frame(0.032);
        rt.set_system_reduced_motion(true);
        rt.set_system_increased_contrast(true);
        rt.set_system_text_scale(1.5);
        rt.update(|s, _| {
            s.preferences.density = Density::Comfortable;
            s.locale = Locale::Ja;
            s.dark = true;
        });
        rt.frame(0.048);
        assert!(rt.reduced_motion());
        assert_eq!(rt.state.edit.text, "日本語 العربية");
        let tree = rt.accessibility_tree();
        let focused = tree.nodes.iter().find(|(id, _)| *id == tree.focus).unwrap();
        assert_eq!(focused.1.role(), Role::TextInput);
        let p = tree
            .nodes
            .iter()
            .find(|(_, n)| n.role() == Role::ProgressIndicator)
            .unwrap();
        assert_eq!(p.1.value(), Some("検証待ち"));
        assert_eq!(p.1.numeric_value(), Some(1.));
        rt.set_system_reduced_motion(false);
        rt.update(|s, _| s.preferences.reduced_motion = true);
        rt.frame(0.064);
        assert!(rt.reduced_motion());
        rt.update(|s, _| s.preferences.reduced_motion = false);
        rt.frame(0.080);
        assert!(!rt.reduced_motion());
    }
}

#[test]
fn gallery_controls_are_interactive_and_localized() {
    let s = Fixture::new(
        Consumer::Siftivra,
        Variant::Wrapped,
        false,
        EditMode::Editable,
        ProgressState::Unknown,
    );
    let mut rt = Runtime::new(s, gallery_view, (420., 900.), Env::new(false, 1.));
    rt.frame(0.);
    for key in [
        "theme-density",
        "theme-text",
        "theme-contrast",
        "theme-motion",
        "theme-language",
    ] {
        for _ in 0..30 {
            rt.frame(0.016);
        }
        let (x, y) = rt.find(key).unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.016);
    }
    assert_eq!(rt.state.preferences.density, Density::Compact);
    assert!(
        rt.state.preferences.larger_text
            && rt.state.preferences.increased_contrast
            && rt.state.preferences.reduced_motion
    );
    assert_eq!(rt.state.locale, Locale::ZhHans);
    let tree = rt.accessibility_tree();
    assert!(
        tree.nodes
            .iter()
            .any(|(_, n)| n.label() == Some("减少动态效果: 开"))
    );
    assert!(rt.reduced_motion());
}

#[test]
fn coarse_touch_floor_is_applied_to_actual_controls() {
    let mut s = Fixture::new(
        Consumer::Siftivra,
        Variant::Wrapped,
        false,
        EditMode::Editable,
        ProgressState::Unknown,
    );
    s.button_size = rune_components::ControlSize::Mini;
    s.preferences.density = Density::Compact;
    let mut rt = Runtime::new(s, view, (390., 360.), Env::new(false, 1.));
    rt.set_touch_controls(true);
    rt.frame(0.);
    for key in ["action", "field"] {
        let rect = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(key))
            .unwrap()
            .rect;
        assert!(rect[2] >= 44. && rect[3] >= 44., "{key}: {rect:?}");
    }
}

#[test]
fn notice_accessibility_and_live_policy() {
    use rune::rune_a11y::Live;
    use rune_components::{
        NoticeAnnouncement as A, NoticeState, NoticeTone as T, notice_with_locale,
    };

    fn view(s: &Fixture, _: &mut Cx<Fixture>) -> El {
        let k = rune_components::kit(theme_spec(s));
        notice_with_locale(
            "notice",
            if s.busy {
                "Error: connection failed"
            } else {
                "Offline: local data remains available"
            },
            NoticeState::new(
                if s.busy { T::Error } else { T::Offline },
                if s.enabled { A::Polite } else { A::Assertive },
            ),
            s.locale,
            &k,
        )
        .unwrap()
    }
    for dark in [false, true] {
        let s = Fixture::new(
            Consumer::RoamSend,
            Variant::Wrapped,
            dark,
            EditMode::Editable,
            ProgressState::Unknown,
        );
        let mut rt = Runtime::new(s, view, (320., 180.), Env::new(dark, 1.));
        rt.frame(0.);
        let tree = rt.accessibility_tree();
        let (id, n) = tree
            .nodes
            .iter()
            .find(|(_, n)| {
                n.role() == Role::Status && n.label().is_some_and(|l| !l.trim().is_empty())
            })
            .unwrap();
        assert_eq!(n.live(), Some(Live::Polite));
        assert_eq!(n.label(), Some("Offline: local data remains available"));
        let id = *id;
        rt.update(|s, _| {
            s.busy = true;
            s.enabled = false;
        });
        rt.frame(0.016);
        let tree = rt.accessibility_tree();
        let (next, n) = tree
            .nodes
            .iter()
            .find(|(_, n)| n.role() == Role::Alert)
            .unwrap();
        assert_eq!(*next, id);
        assert_eq!(n.live(), Some(Live::Assertive));
        assert_eq!(n.label(), Some("Error: connection failed"));
    }
}

#[test]
fn notice_gallery_has_static_and_live_roles_and_wraps() {
    use rune::rune_a11y::Live;
    for locale in Locale::ALL {
        for dark in [false, true] {
            let mut s = Fixture::new(
                Consumer::Siftivra,
                Variant::Wrapped,
                dark,
                EditMode::Editable,
                ProgressState::Unknown,
            );
            s.locale = locale;
            s.notice_story = true;
            s.preferences.larger_text = true;
            s.preferences.increased_contrast = true;
            let mut rt = Runtime::new(s, gallery_view, (320., 650.), Env::new(dark, 1.));
            rt.frame(0.);
            let tree = rt.accessibility_tree();
            for (role, live, count) in [
                (Role::Note, Live::Off, 2),
                (Role::Status, Live::Polite, 2),
                (Role::Alert, Live::Assertive, 1),
            ] {
                let nodes: Vec<_> = tree
                    .nodes
                    .iter()
                    .filter(|(_, n)| {
                        n.role() == role && n.label().is_some_and(|l| !l.trim().is_empty())
                    })
                    .collect();
                assert_eq!(nodes.len(), count, "{locale:?}/{dark}/{role:?}");
                for (_, n) in nodes {
                    assert_eq!(n.live().unwrap_or(Live::Off), live);
                    assert!(n.label().is_some_and(|label| !label.trim().is_empty()));
                }
            }
            let elements = rt.elements();
            for key in [
                "notice-info",
                "notice-success",
                "notice-warning",
                "notice-error",
                "notice-offline",
            ] {
                let r = elements
                    .iter()
                    .find(|e| e.key.as_deref() == Some(key))
                    .unwrap()
                    .rect;
                assert!(
                    r[0] >= 0. && r[0] + r[2] <= 320.1 && r[3] > 0. && r[1] + r[3] <= 650.1,
                    "{key}: {r:?}"
                );
            }
        }
    }
}
