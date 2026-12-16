//! 仅在用户主动打开搜索时调用。不记录剪贴板内容，非贴吧链接不传给界面。
use crate::error::ErrorPayload;

fn candidate(text: &str) -> Option<String> {
    if text.len() > 8192 {
        return None;
    }
    for word in text.split_whitespace() {
        let Some(start) = word.find("https://").or_else(|| word.find("http://")) else {
            continue;
        };
        let raw = word[start..]
            .split([
                '】', '）', '，', '。', '！', '？', '、', '”', '》', '」', '>', '"',
            ])
            .next()?;
        let raw = raw.trim_end_matches([')', ']', ',', '.', '!']);
        let Ok(mut link) = url::Url::parse(raw) else {
            continue;
        };
        if !matches!(
            link.host_str(),
            Some(
                "tieba.baidu.com"
                    | "www.tieba.baidu.com"
                    | "m.tieba.baidu.com"
                    | "c.tieba.baidu.com"
                    | "tieba.baidu.cn"
                    | "tieba.com"
                    | "static.tieba.baidu.com"
            )
        ) || link.port().is_some()
            || !link.username().is_empty()
            || link.password().is_some()
        {
            continue;
        }
        let path = link.path().trim_end_matches('/');
        let post = path
            .strip_prefix("/p/")
            .is_some_and(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()));
        if !post && !matches!(path, "/f" | "/mo/q" | "/mo/q/m" | "/mo/q/m/post") {
            continue;
        }
        let params = link
            .query_pairs()
            .filter(|(key, value)| match key.as_ref() {
                "kw" | "word" => !post && !value.is_empty() && value.len() <= 200,
                "tid" | "kz" | "pn" | "pid" | "spid" | "cid" => {
                    value.len() <= 16 && value.bytes().all(|c| c.is_ascii_digit())
                }
                _ => false,
            })
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect::<Vec<_>>();
        link.set_query(None);
        if !params.is_empty() {
            link.query_pairs_mut().extend_pairs(params);
        }
        if !link
            .fragment()
            .is_some_and(|f| f.len() <= 16 && f.bytes().all(|c| c.is_ascii_digit()))
        {
            link.set_fragment(None);
        }
        return Some(link.into());
    }
    None
}

#[tauri::command]
#[specta::specta]
pub async fn read_tieba_link() -> Result<Option<String>, ErrorPayload> {
    let link = tauri::async_runtime::spawn_blocking(|| {
        arboard::Clipboard::new()
            .ok()?
            .get_text()
            .ok()
            .and_then(|text| candidate(&text))
    })
    .await
    .ok()
    .flatten();
    Ok(link)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_public_coordinates_are_returned() {
        assert_eq!(
            candidate("分享：https://tieba.baidu.com/p/42?pid=88&share=test#88 后续文字")
                .as_deref(),
            Some("https://tieba.baidu.com/p/42?pid=88#88")
        );
        for input in [
            "ordinary clipboard",
            "https://tieba.baidu.com.example.net/p/42",
            "https://test@tieba.baidu.com/p/42",
            "https://tieba.baidu.com/settings",
        ] {
            assert_eq!(candidate(input), None);
        }
    }
}
