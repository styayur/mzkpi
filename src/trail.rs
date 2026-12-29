use crate::*;
use rand::{
    Rng, RngExt,
    distr::{Distribution, weighted::WeightedIndex},
};
use std::collections::HashMap;

pub const LIMIT: usize = 1024;
#[derive(Default)]
pub struct Trail {
    nodes: Vec<Vec<String>>,
    cursor: Option<usize>,
    distance: Option<f64>,
}

impl Trail {
    pub fn distance(&self) -> f64 {
        self.distance.unwrap_or(0.25)
    }
    pub fn detour(&self, rng: &mut impl Rng) -> bool {
        rng.random_bool(self.distance())
    }
    pub fn remember(&mut self, cues: &[String]) {
        if cues.is_empty() {
            self.cursor = None;
            return;
        }
        if self.cursor.is_some_and(|i| self.nodes[i] == cues) {
            return;
        }
        if self.nodes.len() == 8 {
            self.nodes.remove(0);
        }
        self.nodes.push(cues.to_vec());
        self.cursor = Some(self.nodes.len() - 1);
    }
    pub fn edit(
        &mut self,
        cmd: &str,
        arg: &str,
        cues: &mut Vec<String>,
        filter: &mut Option<String>,
    ) -> Result<Value> {
        match cmd {
            "/distance" => {
                if !arg.is_empty() {
                    self.distance = Some(
                        arg.parse::<f64>()
                            .ok()
                            .filter(|d| (0.0..=1.0).contains(d))
                            .ok_or("use /distance 0 to 1")?,
                    );
                }
            }
            "/trail" if arg.is_empty() => {}
            "/leave" if arg.is_empty() => {
                self.cursor = None;
                cues.clear();
                *filter = None;
            }
            "/trail" if arg == "clear" => {
                self.nodes.clear();
                self.cursor = None;
                cues.clear();
                *filter = None;
            }
            "/back" | "/trail" => {
                let index = if cmd == "/back" && arg.is_empty() {
                    self.cursor.unwrap_or(self.nodes.len()).checked_sub(1)
                } else if cmd == "/trail" {
                    arg.parse::<usize>().ok().and_then(|n| n.checked_sub(1))
                } else {
                    None
                };
                let i = index
                    .filter(|i| *i < self.nodes.len())
                    .ok_or("no such direction, use /trail")?;
                self.cursor = Some(i);
                cues.clone_from(&self.nodes[i]);
                *filter = None;
            }
            _ => return Err("use /trail [number|clear], /back or /leave"),
        }
        Ok(
            json!({"trail":self.nodes,"current":self.cursor.map(|i|i+1),"direction":cues,"distance":self.distance(),"persistent":false}),
        )
    }
}

// Prefer a fresh row outside the current textual direction, then a
// different album. Artist exclusion is hard even when the library is tiny.
pub fn away(
    page: &mut Value,
    cues: &[String],
    recent: &[music::Row],
    window: usize,
) -> Result<&'static str> {
    let count = page["total"].as_u64().ok_or("missing count")?;
    let rows = page["rows"].as_array_mut().ok_or("invalid catalog page")?;
    if count != rows.len() as u64 || count > LIMIT as u64 {
        return Err("incomplete catalog page");
    }
    let previous = recent.last();
    let history = &recent[recent.len().saturating_sub(window)..];
    let terms: Vec<_> = cues.iter().map(|s| s.to_lowercase()).collect();
    let mut best = None;
    let mut ranks = Vec::new();
    for row in rows.iter() {
        let id = row["id"].as_str().ok_or("invalid track")?;
        let artist = row["artist_id"].as_str().ok_or("invalid artist")?;
        let album = row["album"].as_str().ok_or("invalid album")?;
        let label = row["label"].as_str().ok_or("invalid label")?;
        let metadata = format!("{label} {album}").to_lowercase();
        let rank = (
            history.iter().any(|r| r.id == id),
            terms.iter().any(|q| metadata.contains(q)),
            !album.is_empty() && previous.is_some_and(|r| r.album == album),
        );
        if !artist.is_empty() && previous.is_some_and(|r| r.artist_id == artist) {
            ranks.push(None);
        } else {
            best = Some(best.map_or(rank, |b| rank.min(b)));
            ranks.push(Some(rank));
        }
    }
    let rank = best.ok_or("no other eligible track, try /near")?;
    let mut ranks = ranks.into_iter();
    rows.retain(|_| ranks.next() == Some(Some(rank)));
    page["total"] = json!(rows.len());
    Ok(if rank.1 {
        "theme overlap"
    } else {
        "outside visible cues"
    })
}

// A row has one ticket, using the rarest cue it matches. An overlapping
// synonym cannot add a second ticket. Weight is per artist history, not fame.
struct Ticket<'a> {
    row: &'a Value,
    cue: usize,
    count: usize,
    recent: bool,
    artist: bool,
}

pub fn draw(
    pages: &[Value],
    recent: &[music::Row],
    policy: Exploration,
    priority: usize,
    rng: &mut impl Rng,
) -> Result<(Value, usize)> {
    let history = &recent[recent.len().saturating_sub(policy.recent_window)..];
    let mut union: Vec<Ticket> = vec![];
    let mut ids = HashMap::new();
    for (cue, page) in pages.iter().enumerate() {
        let rows = page["rows"].as_array().ok_or("invalid catalog page")?;
        if page["total"].as_u64() != Some(rows.len() as u64) || rows.len() > LIMIT {
            return Err("incomplete catalog page");
        }
        for row in rows {
            let id = row["id"].as_str().ok_or("invalid track")?;
            let artist = row["artist_id"].as_str().ok_or("invalid artist")?;
            let entry = ids.entry(id).or_insert(union.len());
            if let Some(existing) = union.get_mut(*entry) {
                if existing.row != row {
                    return Err("catalog changed");
                }
                if (cue >= priority, rows.len()) < (existing.cue >= priority, existing.count) {
                    existing.cue = cue;
                    existing.count = rows.len();
                }
                continue;
            }
            union.push(Ticket {
                row,
                cue,
                count: rows.len(),
                recent: history.iter().any(|r| r.id == id),
                artist: policy.artist_diversity
                    && !artist.is_empty()
                    && history.iter().any(|r| r.artist_id == artist),
            });
        }
    }
    let total = union.len();
    // Fresh first, then model or explicit primary cues, then local recovery.
    let tier = |t: &Ticket| {
        (
            t.recent,
            t.cue >= priority,
            history.last().is_some_and(|r| t.row["id"] == r.id),
        )
    };
    let best = union
        .iter()
        .map(tier)
        .min()
        .ok_or("no matching direction, try /leave or a new cue")?;
    union.retain(|t| tier(t) == best);
    let weights = union
        .iter()
        .map(|t| (if t.artist { 1.0 } else { 4.0 }) / t.count as f64);
    let i = WeightedIndex::new(weights)
        .map_err(|_| "invalid sampling weights")?
        .sample(rng);
    let t = &union[i];
    Ok((
        json!({"track":t.row,"total":t.count,"relaxed":t.recent,"union":total}),
        t.cue,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{SeedableRng, rngs::StdRng};
    fn group(ids: &[u32]) -> Value {
        let rows: Vec<Value> = ids
            .iter()
            .map(|id| json!({"id":id.to_string(),"artist_id":(id%4).to_string()}))
            .collect();
        json!({"total":rows.len(),"rows":rows})
    }
    fn recent(id: u32) -> music::Row {
        music::Row {
            id: id.to_string(),
            artist_id: (id % 4).to_string(),
            label: String::new(),
            album: String::new(),
        }
    }

    #[test]
    fn detour_prefers_new_metadata_but_never_breaks_artist_exclusion() {
        let mut page = json!({"total":4,"rows":[
            {"id":"a","artist_id":"1","label":"Sky","album":"A"},
            {"id":"b","artist_id":"2","label":"Moon","album":"B"},
            {"id":"c","artist_id":"3","label":"Sun","album":"A"},
            {"id":"d","artist_id":"4","label":"Sun","album":"B"}
        ]});
        let mut r = recent(1);
        r.album = "A".into();
        assert_eq!(
            away(&mut page, &["moon".into()], &[r], 8).unwrap(),
            "outside visible cues"
        );
        assert_eq!(page["total"], 1);
        assert_eq!(page["rows"][0]["id"], "d");
        let mut r = recent(4);
        r.artist_id = "4".into();
        assert!(away(&mut page, &[], &[r], 8).is_err());
    }

    #[test]
    fn direction_changes_are_bounded_and_do_not_play() {
        let mut t = Trail::default();
        for n in 0..10 {
            t.remember(&[n.to_string()]);
        }
        let mut cues = vec![];
        let mut filter = Some("old".into());
        let mut edit = |cmd: &str, arg: &str| t.edit(cmd, arg, &mut cues, &mut filter);
        assert_eq!(edit("/back", "").unwrap()["direction"], json!(["8"]));
        assert_eq!(edit("/trail", "1").unwrap()["direction"], json!(["2"]));
        assert!(edit("/back", "").is_err());
        assert!(edit("/trail", "9").is_err());
        for arg in ["NaN", "-0.1", "1.1", "inf", "0.5 x"] {
            assert!(edit("/distance", arg).is_err())
        }
        assert_eq!(edit("/leave", "").unwrap()["direction"], json!([]));
        assert_eq!(edit("/back", "").unwrap()["direction"], json!(["9"]));
        edit("/trail", "clear").unwrap();
        assert!(edit("/back", "").is_err());
        assert!(filter.is_none() && cues.is_empty());
    }

    #[test]
    fn distance_changes_the_distribution() {
        let mut rng = StdRng::seed_from_u64(314);
        for d in [0.0, 0.25, 0.7, 1.0] {
            let t = Trail {
                distance: Some(d),
                ..Trail::default()
            };
            let away = (0..100000).filter(|_| t.detour(&mut rng)).count();
            println!("distance {d} open {away}/100000");
            assert!((away as f64 - 100000.0 * d).abs() < 600.0);
            if d == 0.0 || d == 1.0 {
                assert_eq!(away as f64, 100000.0 * d)
            }
        }
    }

    #[test]
    fn long_walk_with_missing_artists_and_exhausted_theme() {
        let mut rng = StdRng::seed_from_u64(41);
        let page = json!({"total":2,"rows":[
            {"id":"1","artist_id":"","label":"moon","album":""},
            {"id":"2","artist_id":"","label":"moon","album":""}
        ]});
        let mut history = vec![];
        let mut path = Trail::default();
        for n in 0..10000 {
            path.remember(&[n.to_string()]);
            let mut pool = page.clone();
            assert_eq!(
                away(&mut pool, &["moon".into()], &history, 8).unwrap(),
                "theme overlap"
            );
            let (v, _) = draw(&[pool], &history, Exploration::default(), 1, &mut rng).unwrap();
            let id = v["track"]["id"].as_str().unwrap();
            assert!(history.last().is_none_or(|r| r.id != id));
            let mut row = recent(id.parse().unwrap());
            row.artist_id.clear();
            history.push(row);
            if history.len() > 8 {
                history.remove(0);
            }
            assert!(path.nodes.len() <= 8);
        }
    }

    #[test]
    fn rare_groups_overlap_history_and_exhaustion() {
        let mut rng = StdRng::seed_from_u64(31);
        let pages = [group(&[1, 2, 3, 4]), group(&[5]), group(&[1, 2, 3, 4])];
        let mut hits = [0; 6];
        for _ in 0..20000 {
            let (v, _) = draw(&pages, &[], Exploration::default(), 3, &mut rng).unwrap();
            assert_eq!(v["union"], 5);
            hits[v["track"]["id"].as_str().unwrap().parse::<usize>().unwrap()] += 1;
        }
        println!("duplicate large group and singleton {hits:?}");
        assert!((9600..10400).contains(&hits[5]));
        assert!(hits[1..5].iter().all(|n| (2250..2750).contains(n)));
        let overlap = [group(&[1, 2]), group(&[2])];
        for _ in 0..100 {
            let (v, i) = draw(&overlap, &[], Exploration::default(), 1, &mut rng).unwrap();
            assert_eq!(i, 0);
            assert_eq!(v["total"], 2);
        }
        let pages = [group(&[1]), group(&[2])];
        for _ in 0..100 {
            assert_eq!(
                draw(&pages, &[], Exploration::default(), 1, &mut rng)
                    .unwrap()
                    .1,
                0
            );
            assert_eq!(
                draw(&pages, &[recent(1)], Exploration::default(), 1, &mut rng)
                    .unwrap()
                    .1,
                1
            );
        }
        let (v, _) = draw(
            &pages,
            &[recent(1), recent(2)],
            Exploration::default(),
            1,
            &mut rng,
        )
        .unwrap();
        assert_eq!(v["relaxed"], true);
        assert!(draw(&[group(&[])], &[], Exploration::default(), 1, &mut rng).is_err());
        assert!(
            draw(
                &[json!({"rows":[],"total":257})],
                &[],
                Exploration::default(),
                1,
                &mut rng
            )
            .is_err()
        );
        let discounted = (0..10000)
            .filter(|_| {
                draw(&pages, &[recent(5)], Exploration::default(), 2, &mut rng)
                    .unwrap()
                    .1
                    == 0
            })
            .count();
        println!("recent artist {discounted}/10000");
        assert!((1800..2200).contains(&discounted));
    }
}
