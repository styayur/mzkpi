use crate::*;

// The provider sees a stable vocabulary. Its response must still match this turn.
#[derive(Clone, Copy, PartialEq)]
pub enum Scope {
    Blocked,
    Status,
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
        let text = lower.trim();
        let has = |terms: &[&str]| terms.iter().any(|term| text.contains(term));
        let word = |term: &str| {
            text.split(|c: char| !c.is_alphanumeric())
                .any(|w| w == term)
        };
        if has(&[
            "不要播放",
            "不想听",
            "别放",
            "不要放",
            "别播",
            "不要联网",
            "不要在线",
            "don't play",
            "do not play",
            "not online",
            "no jamendo",
        ]) {
            Self::Blocked
        } else if has(&[
            "播放吗",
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
            Self::Search => "search_music",
            Self::Named => "play_track",
            Self::Guided => "shuffle_music",
            Self::Explore => "discover_music",
            Self::Online => "jamendo_music",
        })
    }

    pub fn prepare(self, schema: &mut Value, system: &mut String) -> Result<()> {
        if self == Self::Blocked {
            return Err("ambiguous negative request, specify a positive filter or use /different");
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
            if let Some((_, rest)) = lower.split_once('《')
                && rest
                    .split_once('》')
                    .is_none_or(|(title, _)| title.trim() != q)
            {
                return Err("title differs from current request");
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
