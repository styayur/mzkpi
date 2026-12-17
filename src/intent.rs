use crate::*;

// The provider sees a stable vocabulary. Its response must still match this turn.
#[derive(Clone, Copy, PartialEq)]
pub enum Scope {
    Blocked,
    Status,
    Pause,
    Resume,
    Stop,
    Search,
    Named,
    Guided,
    Explore,
    Online,
}

// Require an entire command frame. Quoted payloads are opaque data.
fn parse(input: &str) -> (Scope, Option<&str>) {
    use Scope::*;
    let blocked = (Blocked, None);
    if input.contains(char::is_control) {
        return blocked;
    }
    let text = input.trim().trim_end_matches(['.', '。', '!', '！']);
    let lower = text.to_ascii_lowercase();
    let cmd = lower
        .strip_prefix("please ")
        .or_else(|| lower.strip_prefix('请'))
        .unwrap_or(&lower);
    let raw = &text[text.len() - cmd.len()..];
    let control = match cmd.trim_end_matches(['?', '？']) {
        "what is playing"
        | "what is playing now"
        | "what's playing"
        | "what’s playing"
        | "what is the current playback status"
        | "is it paused"
        | "is it playing"
        | "status"
        | "now playing"
        | "播放状态"
        | "状态"
        | "正在播放什么"
        | "现在在播什么"
        | "在放什么"
        | "现在在放什么"
        | "暂停了吗" => Some(Status),
        s if s.ends_with("还在播放吗") || s.ends_with("是什么歌") => Some(Status),
        _ => None,
    };
    if let Some(scope) = control {
        return (scope, None);
    }
    for (verb, scope) in [
        ("pause", Pause),
        ("resume", Resume),
        ("stop", Stop),
        ("暂停", Pause),
        ("恢复", Resume),
        ("继续", Resume),
        ("停止", Stop),
    ] {
        if matches!(
            cmd.strip_prefix(verb),
            Some(
                "" | "一下"
                    | "音乐"
                    | "播放"
                    | " music"
                    | " playback"
                    | " the music"
                    | " the player"
            )
        ) {
            return (scope, None);
        }
    }
    for (open, close) in [('《', '》'), ('“', '”'), ('"', '"')] {
        if let Some((before, rest)) = raw.split_once(open) {
            let Some((title, after)) = rest.split_once(close) else {
                return blocked;
            };
            if title.trim().is_empty() || title.contains(['《', '》', '“', '”', '"']) {
                return blocked;
            }
            let frame = (
                before.trim().to_ascii_lowercase(),
                after.trim().to_ascii_lowercase(),
            );
            let scope = match (frame.0.as_str(), frame.1.as_str()) {
                (
                    "播放" | "点播" | "帮我播放" | "帮我点播" | "为我点播" | "我想听" | "再次播放"
                    | "换成" | "下一曲我选" | "播放本地曲目" | "放" | "听",
                    "" | "吧",
                )
                | (
                    "play"
                    | "play the song"
                    | "play the track"
                    | "put on"
                    | "play local"
                    | "play the song titled"
                    | "play the song named",
                    "" | "please" | "for me",
                )
                | ("能帮我点一首", "吗" | "吗？") => Named,
                ("播放本地曲目", suffix)
                    if suffix.strip_prefix("，歌名是")
                        == Some(title.to_ascii_lowercase().as_str()) =>
                {
                    Named
                }
                ("搜索" | "查找" | "search" | "search for", "") => Search,
                ("play on jamendo" | "在线播放", "") => Online,
                _ => return blocked,
            };
            return (scope, Some(title.trim()));
        }
    }
    for (scope, prefixes) in [
        (Search, &["搜索", "查找", "search for ", "search "][..]),
        (
            Guided,
            &[
                "随机播放一首",
                "随机播放一些",
                "随机播放本地",
                "播放一些",
                "来点",
                "放点",
                "shuffle local tracks matching ",
                "shuffle local music matching ",
                "shuffle some ",
                "shuffle music matching ",
                "shuffle ",
            ],
        ),
        (
            Explore,
            &[
                "探索一些",
                "探索本地",
                "explore local music matching ",
                "explore local ",
                "explore some ",
                "explore music matching ",
                "explore ",
            ],
        ),
        (Online, &["play on jamendo ", "play online ", "在线播放"]),
        (
            Named,
            &[
                "play the local song titled ",
                "play the song titled ",
                "play the song named ",
                "i'd like the track titled ",
                "play ",
                "播放",
                "听",
            ],
        ),
    ] {
        if let Some(prefix) = prefixes.iter().find(|p| cmd.starts_with(**p)) {
            let mut q = raw[prefix.len()..].trim();
            if scope == Explore {
                q = q.strip_suffix(" with artist diversity").unwrap_or(q)
            }
            let words = q.to_ascii_lowercase();
            if q.is_empty()
                || q.chars().count() > 64
                || !q
                    .chars()
                    .all(|c| c.is_alphanumeric() || matches!(c, '-' | ' '))
                || words.split_whitespace().count() > 4
                || words.split_whitespace().any(|w| {
                    matches!(
                        w,
                        "and"
                            | "or"
                            | "then"
                            | "if"
                            | "but"
                            | "not"
                            | "no"
                            | "never"
                            | "without"
                            | "instead"
                            | "online"
                            | "jamendo"
                            | "stop"
                            | "pause"
                            | "resume"
                            | "play"
                            | "after"
                            | "before"
                            | "unless"
                            | "tomorrow"
                            | "except"
                            | "later"
                            | "maybe"
                            | "random"
                            | "search"
                            | "shuffle"
                    )
                })
                || [
                    "不", "别", "吗", "么", "还是", "或", "然后", "再", "先", "联网", "在线",
                    "暂停", "停止", "播放", "随机", "搜索", "什么", "哪", "是否", "明天", "之后",
                    "稍后", "等会", "能否", "和", "之前", "以后",
                ]
                .iter()
                .any(|w| q.contains(w))
                || (scope == Online && q.split_whitespace().count() != 1)
            {
                return blocked;
            }
            return (scope, Some(q));
        }
    }
    blocked
}
pub fn literal(scope: Scope, input: &str) -> Option<&str> {
    let (actual, q) = parse(input);
    if actual == scope { q } else { None }
}
impl Scope {
    pub fn for_request(input: &str) -> Self {
        parse(input).0
    }

    pub fn required(self) -> Option<&'static str> {
        Some(match self {
            Self::Blocked => return None,
            Self::Status => "get_player_status",
            Self::Pause => "pause_music",
            Self::Resume => "resume_music",
            Self::Stop => "stop_music",
            Self::Search => "search_music",
            Self::Named => "play_track",
            Self::Guided => "shuffle_music",
            Self::Explore => "discover_music",
            Self::Online => "jamendo_music",
        })
    }

    pub fn prepare(self, schema: &mut Value, system: &mut String) -> Result<()> {
        if self == Self::Blocked {
            return Err(
                "Please choose /search text, /play title or /status. 请选择搜索、点播或查看状态。",
            );
        }
        let tools = schema.as_array_mut().ok_or("invalid tool schema")?;
        if self == Self::Online {
            if !tools
                .iter()
                .any(|t| t["function"]["name"] == "jamendo_music")
            {
                return Err("Jamendo requires --online and JAMENDO_CLIENT_ID");
            }
        } else {
            tools.retain(|t| t["function"]["name"] != "jamendo_music");
        }
        if let Some(name) = self.required() {
            tools.retain(|t| {
                t["function"]["name"] == name
                    || (self == Self::Named && t["function"]["name"] == "search_music")
            });
            system.push_str(&format!(" For this request use {name}."));
        }
        Ok(())
    }

    pub fn validate(self, input: &str, name: &str, args: &Value) -> Result<()> {
        let (actual, term) = parse(input);
        if self != actual || self == Self::Blocked {
            return Err("unexpected tool for current request");
        }
        if name == "jamendo_music" && self != Self::Online {
            return Err("Jamendo requires an explicit online request");
        }
        if self.required() != Some(name) && !(self == Self::Named && name == "search_music") {
            return Err("unexpected tool or unregistered action for current request");
        }
        let obj = args.as_object().ok_or("expected object")?;
        if let Some(term) = term {
            let q = args["query"].as_str().ok_or("query required")?;
            let punctuation = self == Self::Named
                && input.trim_end().ends_with(q)
                && q.strip_suffix(['.', '。']) == Some(term);
            if obj.len() != 1 || (!punctuation && term.to_lowercase() != q.to_lowercase()) {
                return Err("sensitive or unrelated query, repeat the complete literal term");
            }
        } else if !obj.is_empty() {
            return Err("unexpected tool parameter");
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn control_words_in_titles_and_negative_phrases_do_not_grant_control() {
        for text in [
            "播放《Online》",
            "Play \"Stop\"",
            "Play “Don't Stop”",
            "播放《暂停》",
        ] {
            assert!(Scope::for_request(text) == Scope::Named, "{text}");
        }
        for text in ["don't play 月", "不要再放月", "do not stop", "别暂停"] {
            assert!(Scope::for_request(text) == Scope::Blocked);
        }
        assert!(Scope::for_request("Please pause playback") == Scope::Pause);
        assert!(Scope::for_request("请继续播放") == Scope::Resume);
        assert!(Scope::for_request("stop") == Scope::Stop);
        assert!(
            Scope::Stop
                .validate("stop", "play_track", &json!({"query":"stop"}))
                .is_err()
        );
        assert!(
            Scope::Blocked
                .validate("hello", "stop_music", &json!({}))
                .is_err()
        );
    }

    #[test]
    fn negative_and_uncertain_requests_cannot_authorize_writes() {
        for prompt in [
            "请勿播放《海》",
            "禁止播放",
            "暂不联网",
            "Not now",
            "Never resume",
            "Is there a song called Rain?",
            "播放《海》还是《河》",
            "Play “Sun” or “Rain”",
            "播放《海》和《河》",
            "暂停吗？",
        ] {
            let scope = Scope::for_request(prompt);
            assert!(scope == Scope::Blocked, "{prompt}");
        }
    }

    #[test]
    fn filters_are_slices_of_the_request() {
        assert_eq!(
            literal(Scope::Explore, "Explore local Folk with artist diversity."),
            Some("Folk")
        );
        assert_eq!(literal(Scope::Guided, "随机播放一首钢琴曲"), Some("钢琴曲"));
        assert_eq!(literal(Scope::Guided, "来点摇滚，再来点民谣"), None);
        assert_eq!(literal(Scope::Named, "来点摇滚"), None);
    }
}
