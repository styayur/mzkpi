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
    Local,
}

impl Scope {
    pub fn for_request(input: &str) -> Self {
        let lower = input.to_lowercase();
        // A keyword inside a quoted song title is not an action or online consent.
        let masked;
        let text = if let Some((before, after)) = [('《', '》'), ('“', '”'), ('"', '"')]
            .iter()
            .find_map(|&(open, close)| {
                let (before, rest) = lower.split_once(open)?;
                let (_, after) = rest.split_once(close)?;
                Some((before, after))
            }) {
            masked = format!("{before}《》{after}");
            masked.trim()
        } else {
            lower.trim()
        };
        let command = text
            .trim_end_matches(['.', '。', '!', '！'])
            .trim_start_matches("please ")
            .trim_start_matches('请');
        let controls = |verb: &str| {
            command.strip_prefix(verb).is_some_and(|rest| {
                matches!(
                    rest,
                    "" | "一下"
                        | "音乐"
                        | "播放"
                        | " music"
                        | " playback"
                        | " the music"
                        | " the player"
                )
            })
        };
        let has = |terms: &[&str]| terms.iter().any(|term| text.contains(term));
        let word = |term: &str| {
            text.split(|c: char| !c.is_alphanumeric())
                .any(|w| w == term)
        };
        if text.matches('《').count() > 1
            || (text.contains('《') && text.contains(['“', '"']))
            || word("no")
            || word("not")
            || word("never")
            || has(&[
                "请勿",
                "禁止",
                "别给",
                "别帮",
                "先别",
                "暂不",
                "不播放",
                "不放",
                "不播",
                "不要",
                "别再",
                "不准",
                "别暂停",
                "别停止",
                "别继续",
                "别联网",
                "不想听",
                "别放",
                "别播",
                "not online",
                "no jamendo",
                "don't ",
                "don’t ",
                "do not ",
                "without vocals",
                "no vocals",
                "no playback",
                "never play",
            ])
        {
            Self::Blocked
        } else if has(&[
            "播放吗",
            "正在听啥",
            "播放了吗",
            "正在播放的",
            "现在放的",
            "还在播",
            "在放吗",
            "暂停了吗",
            "is it paused",
            "is playback",
            "are you playing",
            "在播吗",
            "是什么歌",
            "什么歌曲",
            "播的什么",
            "还在放吗",
            "播放了什么",
            "what is on",
            "what’s playing",
            "is it playing",
            "what are you playing",
            "在播放哪",
            "正在放哪",
            "播的是",
            "播放的是",
            "playing?",
            "playing now",
            "状态",
            "在播什么",
            "正在播放什么",
            "在放什么",
            "在听什么",
            "what's playing",
            "what is playing",
            "what song is",
            "what track is",
            "now playing",
            "is music playing",
        ]) || word("status")
        {
            Self::Status
        } else if has(&["搜索", "查找", "几首", "多少首", "how many"]) || word("search") {
            Self::Search
        } else if text.ends_with(['?', '？', '吗', '么']) || word("or") || has(&["还是", "或者"])
        {
            Self::Blocked
        } else if controls("暂停") || controls("pause") {
            Self::Pause
        } else if controls("恢复") || controls("继续") || controls("resume") {
            Self::Resume
        } else if controls("停止") || controls("stop") {
            Self::Stop
        } else if word("online") || has(&["jamendo", "在线", "联网"]) {
            Self::Online
        } else if has(&["《", "歌名", "曲名"]) || word("titled") || word("named") {
            Self::Named
        } else if has(&["探索", "发掘"]) || word("explore") || word("discover") {
            Self::Explore
        } else if has(&["随机", "播放一些", "来点", "放点"]) || word("shuffle") || word("random")
        {
            Self::Guided
        } else {
            Self::Local
        }
    }

    pub fn required(self) -> Option<&'static str> {
        Some(match self {
            Self::Blocked | Self::Local => return None,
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
                "ambiguous or negative request, specify a positive filter or use /different",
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
            system.push_str(&format!(" For this request use {name}."));
        }
        Ok(())
    }

    pub fn validate(self, input: &str, name: &str, args: &Value) -> Result<()> {
        if self == Self::Blocked
            || self.required().is_some_and(|n| n != name)
            || (name == "jamendo_music" && self != Self::Online)
        {
            return Err(if name == "jamendo_music" {
                "Jamendo requires an explicit online request"
            } else {
                "tool does not match current request"
            });
        }
        if matches!(name, "pause_music" | "stop_music" | "resume_music") && self == Self::Local {
            return Err("unexpected tool for current request");
        }
        if name == "play_track" {
            let q = args["query"].as_str().unwrap_or("").trim().to_lowercase();
            if q.is_empty() {
                return Err("query required");
            }
            let lower = input.trim().to_lowercase();
            // A short old title must not match the start of a longer new one.
            if !lower.match_indices(&q).any(|(at, _)| {
                let before = lower[..at].chars().next_back();
                let after = lower[at + q.len()..].chars().next();
                let embedded = before.is_some_and(|c| c.is_ascii_alphanumeric())
                    && q.starts_with(|c: char| c.is_ascii_alphanumeric());
                !embedded && after.is_none_or(|c| !c.is_alphanumeric())
            }) {
                return Err("title is not a complete term in this request");
            }
        }
        if name == "play_track" || (name == "search_music" && self == Self::Search) {
            let lower = input.trim().to_lowercase();
            let query = args["query"].as_str().unwrap_or("").trim().to_lowercase();
            for (open, close) in [('《', '》'), ('“', '”'), ('"', '"')] {
                if let Some((_, rest)) = lower.split_once(open)
                    && rest
                        .split_once(close)
                        .is_none_or(|(title, _)| title.trim() != query)
                {
                    return Err("title differs from current request");
                }
            }
            if self == Self::Search
                && (query.is_empty()
                    || !lower.contains(&query)
                    || literal(self, input).is_some_and(|term| term.to_lowercase() != query))
            {
                return Err("search differs from current request");
            }
        }
        if let Some(q) = args["query"].as_str().filter(|_| {
            matches!(
                name,
                "play_track" | "jamendo_music" | "shuffle_music" | "discover_music"
            )
        }) {
            let text = input.to_lowercase();
            let query = q.to_lowercase();
            if !text.contains(&query) {
                return Err("sensitive or unrelated query, use a literal term in this request");
            }
        }
        Ok(())
    }
}

// Normalize only explicit, simple literal filters. Preserve the user's
// original input for validation. Do not translate the actual library term.
pub fn literal(scope: Scope, input: &str) -> Option<&str> {
    let text = input.trim().trim_end_matches(['.', '。', '!', '！']);
    let lower = text.to_ascii_lowercase();
    let prefixes: &[&str] = match scope {
        Scope::Search => &["搜索", "查找", "search for ", "search "],
        Scope::Guided => &[
            "随机播放一首",
            "随机播放一些",
            "播放一些",
            "来点",
            "放点",
            "shuffle local music matching ",
            "shuffle some ",
            "shuffle music matching ",
        ],
        Scope::Explore => &[
            "探索一些",
            "探索本地",
            "explore local music matching ",
            "explore local ",
            "explore some ",
            "explore music matching ",
        ],
        _ => return None,
    };
    let start = prefixes.iter().find(|p| lower.starts_with(**p))?.len();
    let tail = &text[start..];
    let q = if scope == Scope::Explore && lower[start..].ends_with(" with artist diversity") {
        &tail[..tail.len() - " with artist diversity".len()]
    } else {
        tail
    };
    let q = q.trim();
    if q.is_empty()
        || q.chars().count() > 64
        || !q
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '-' | '&' | ' '))
        || q.split_whitespace().count() > 4
    {
        return None;
    }
    Some(q)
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
            Scope::Local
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
