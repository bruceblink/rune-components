use crate::model::{Fixture, local};
use rune::{El, col};

pub(super) fn notice_gallery(s: &Fixture, k: &rune_kit_core::Kit) -> El {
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
