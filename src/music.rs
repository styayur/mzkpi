use crate::*;
use rand::{
    Rng,
    distr::{Distribution, weighted::WeightedIndex},
};
#[derive(Clone, PartialEq, Debug)]
pub struct Row {
    pub label: String,
    pub id: String,
    pub artist_id: String,
    pub album: String,
}
impl Row {
    fn artist(&self) -> Option<&str> {
        self.label.split_once(" — ").map(|p| p.0)
    }
}
pub fn parse(s: &str) -> Result<Vec<Row>> {
    if s.trim_end() == "No local matches on this page. Add music with 'mzk library add <folder>'." {
        return Ok(vec![]);
    }
    let mut rows = vec![];
    for (i, line) in s.lines().enumerate() {
        let parts: Vec<_> = line.split('\t').collect();
        if i >= 40 || parts.len() != 3 || parts[0] != (i + 1).to_string() || parts[1].is_empty() {
            return Err("unexpected mzk catalog format");
        }
        rows.push(Row {
            id: String::new(),
            artist_id: String::new(),
            label: parts[1].into(),
            album: parts[2].into(),
        })
    }
    if rows.is_empty() {
        return Err("missing catalog output");
    }
    Ok(rows)
}
pub fn choose(
    rows: &[Row],
    recent: &[Row],
    direct: Option<&str>,
    rng: &mut impl Rng,
) -> Result<usize> {
    if rows.is_empty() {
        return Err("no local matches");
    }
    if let Some(q) = direct {
        let mut hits = rows.iter().enumerate().filter(|(_, r)| {
            r.label == q
                || r.label
                    .split_once(" — ")
                    .is_some_and(|(_, title)| title == q)
        });
        let i = hits.next().ok_or("no exact track label")?.0;
        if hits.next().is_some() || rows.len() == 40 {
            return Err("ambiguous or incomplete results");
        }
        return Ok(i);
    }
    let fresh = rows.iter().any(|r| !recent.contains(r));
    let weights = rows.iter().map(|r| {
        if fresh && recent.contains(r) {
            0
        } else if r.artist().is_some() && recent.iter().any(|old| old.artist() == r.artist()) {
            1
        } else {
            4
        }
    });
    Ok(WeightedIndex::new(weights)
        .map_err(|_| "invalid sample")?
        .sample(rng))
}
#[cfg(test)]
mod tests {
    use super::*;
    use rand::{SeedableRng, rngs::StdRng};
    #[test]
    fn selection() {
        let rows = parse("1\t春 — 月\t\n2\t春 — 日\t\n3\t夏 — 云\t").unwrap();
        let mut rng = StdRng::seed_from_u64(23);
        assert_eq!(choose(&rows, &[], Some("月"), &mut rng), Ok(0));
        assert!(choose(&[], &[], None, &mut rng).is_err());
        assert!(parse("2\ta\tb").is_err());
        let mut counts = [0; 3];
        for _ in 0..1000 {
            counts[choose(&rows, &rows[..1], None, &mut rng).unwrap()] += 1
        }
        assert!(counts[0] == 0 && counts[1] > 0 && counts[2] > counts[1] * 2);
    }
}
