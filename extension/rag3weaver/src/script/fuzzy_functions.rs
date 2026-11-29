//! **Functions of nearness for the scripts** (the vehicle catalogue, 29 November 2026): the edit distance of two
//! texts, their similarity, and the groups of neighbouring values of a column, each with the value proposed as its
//! canonical one — the most frequent of the group by the column's profile (`ProfileColumnsNode`), when it is given.

use rhai::{Array, Dynamic, EvalAltResult, Map};

type Fallible<T> = Result<T, Box<EvalAltResult>>;

/// The most values `neighbours` compares, every pair (beyond, a script splits its column first).
const MOST_VALUES: usize = 5000;

/// Registers the functions of nearness on `engine`.
pub(super) fn register(engine: &mut rhai::Engine) {
    engine.register_fn("edit_distance", |a: &str, b: &str| strsim::levenshtein(a, b) as rhai::INT);
    engine.register_fn("similarity", |a: &str, b: &str| strsim::normalized_levenshtein(a, b) as rhai::FLOAT);
    engine.register_fn("neighbours", |values: Array, threshold: rhai::FLOAT| neighbours(values, threshold, None));
    engine.register_fn("neighbours", |values: Array, threshold: rhai::FLOAT, profile: Map| neighbours(values, threshold, Some(profile)));
}

/// The form two values are compared in: without accents, case, spaces at the edges, runs of spaces.
fn key(value: &str) -> String {
    super::text_functions::strip_accents(value).to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ")
}

/// **The groups of neighbouring values**: two values are neighbours when their compared forms are at least
/// `threshold` alike (normalized Levenshtein, 0 to 1); a group gathers neighbours of neighbours. Each group is
/// `#{values, canonical}`, in the order of its first value; a value alone makes none. `canonical` is the most frequent
/// of the group by the profile's `values` (`[{value, count}]`), its first value if the profile counts none of them,
/// `()` without a profile.
fn neighbours(values: Array, threshold: rhai::FLOAT, profile: Option<Map>) -> Fallible<Array> {
    let mut distinct: Vec<String> = Vec::new();
    for v in values {
        let text = if v.is_string() { v.into_string().unwrap_or_default() } else { v.to_string() };
        if !distinct.contains(&text) {
            distinct.push(text);
        }
    }
    if distinct.len() > MOST_VALUES {
        return Err(format!("neighbours: {} distinct values, beyond the {MOST_VALUES} compared pair by pair", distinct.len()).into());
    }
    let keys: Vec<String> = distinct.iter().map(|v| key(v)).collect();
    // Union-find: each value joins the group of its neighbours.
    let mut parent: Vec<usize> = (0..distinct.len()).collect();
    fn root(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    for i in 0..keys.len() {
        for j in i + 1..keys.len() {
            if keys[i] == keys[j] || strsim::normalized_levenshtein(&keys[i], &keys[j]) >= threshold {
                let (a, b) = (root(&mut parent, i), root(&mut parent, j));
                if a != b {
                    parent[a.max(b)] = a.min(b);
                }
            }
        }
    }
    let mut groups: Vec<(usize, Vec<usize>)> = Vec::new();
    for i in 0..distinct.len() {
        let r = root(&mut parent, i);
        match groups.iter_mut().find(|(g, _)| *g == r) {
            Some((_, members)) => members.push(i),
            None => groups.push((r, vec![i])),
        }
    }
    let counts = profile.as_ref().map(counts_of);
    Ok(groups
        .into_iter()
        .filter(|(_, m)| m.len() > 1)
        .map(|(_, members)| {
            let canonical = counts.as_ref().map_or(Dynamic::UNIT, |counts| {
                let best = members.iter().copied().fold(members[0], |best, i| if count(counts, &distinct[i]) > count(counts, &distinct[best]) { i } else { best });
                Dynamic::from(distinct[best].clone())
            });
            let mut g = Map::new();
            g.insert("values".into(), Dynamic::from_array(members.iter().map(|&i| Dynamic::from(distinct[i].clone())).collect()));
            g.insert("canonical".into(), canonical);
            Dynamic::from_map(g)
        })
        .collect())
}

/// The counts of a column's profile, by value.
fn counts_of(profile: &Map) -> Vec<(String, i64)> {
    let Some(values) = profile.get("values").and_then(|v| v.clone().try_cast::<Array>()) else { return Vec::new() };
    values
        .into_iter()
        .filter_map(|v| v.try_cast::<Map>())
        .filter_map(|m| {
            let value = m.get("value")?.clone();
            let text = if value.is_string() { value.into_string().ok()? } else { value.to_string() };
            Some((text, m.get("count")?.as_int().ok()?))
        })
        .collect()
}

fn count(counts: &[(String, i64)], value: &str) -> i64 {
    counts.iter().find(|(v, _)| v == value).map_or(0, |(_, n)| *n)
}
