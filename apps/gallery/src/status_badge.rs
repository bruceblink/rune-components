use crate::model::{Fixture, local};
use rune::{El, col, text};
use rune_components::{NoticeTone as T, status_badge_with_locale};

pub(super) fn badge_gallery(s: &Fixture, k: &rune_kit_core::Kit) -> El {
    let l = |values| local(s.locale, values);
    // Synthetic examples drawn from the three consumers' status concepts.
    // No product state machine, enabled feature or real connection is implied.
    let entries = [
        (
            "badge-siftivra",
            "Siftivra",
            T::Warning,
            l([
                "Stale cache · refresh recommended",
                "缓存陈旧 · 建议刷新",
                "快取過期 · 建議重新整理",
                "キャッシュが古い · 更新を推奨",
            ]),
        ),
        (
            "badge-roamsend",
            "RoamSend",
            T::Success,
            l([
                "Verified (synthetic)",
                "已校验（合成）",
                "已驗證（合成）",
                "検証済み（合成）",
            ]),
        ),
        (
            "badge-pap",
            "PAP",
            T::Offline,
            l([
                "Manager not connected",
                "未连接 Manager",
                "未連線 Manager",
                "Manager 未接続",
            ]),
        ),
        (
            "badge-info",
            "Neutral",
            T::Info,
            l([
                "Waiting (synthetic)",
                "等待（合成）",
                "等待（合成）",
                "待機中（合成）",
            ]),
        ),
        (
            "badge-error",
            "Error",
            T::Error,
            l([
                "Unavailable (synthetic)",
                "不可用（合成）",
                "無法使用（合成）",
                "利用不可（合成）",
            ]),
        ),
    ];
    col()
        .key("status-badge-gallery")
        .w_full()
        .gap(s.preferences.density.spacing().normal)
        .children(entries.map(|(key, owner, tone, label)| {
            col()
                .w_full()
                .gap(4.)
                .child(text(owner).color(k.c.text_base))
                .child(
                    status_badge_with_locale(key, label, tone, s.locale, k)
                        .expect("nonblank synthetic badge"),
                )
        }))
}
