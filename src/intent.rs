use crate::*;

// Scope the schema and enforce the same boundary on the response. A provider
// can return calls that were never advertised.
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

    fn allows(self, name: &str) -> bool {
        match self {
            Self::Blocked => false,
            Self::Status => name == "get_player_status",
            Self::Search => name == "search_music",
            Self::Named => name == "play_track",
            Self::Guided => name == "shuffle_music",
            Self::Explore => name == "discover_music",
            Self::Online => name == "jamendo_music",
            Self::Local => name != "jamendo_music",
        }
    }

    pub fn restrict(self, schema: &mut Value) -> Result<()> {
        if self == Self::Blocked {
            return Err("ambiguous negative request, specify a positive filter or use /different");
        }
        let tools = schema.as_array_mut().ok_or("invalid tool schema")?;
        tools.retain(|t| {
            t["function"]["name"]
                .as_str()
                .is_some_and(|n| self.allows(n))
        });
        if tools.is_empty() {
            return Err("Jamendo requires --online and JAMENDO_CLIENT_ID");
        }
        Ok(())
    }

    pub fn validate(self, input: &str, name: &str, args: &Value) -> Result<()> {
        if !self.allows(name) {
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
            if let Some((_, rest)) = lower.split_once('《') {
                if rest
                    .split_once('》')
                    .is_none_or(|(title, _)| title.trim() != q)
                {
                    return Err("title differs from current request");
                }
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
