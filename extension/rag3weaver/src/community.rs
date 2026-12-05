//! **Communities of a weighted graph** (5 December 2026, for the pre-tidying of large files: elements closely linked
//! together and little linked to the rest). The Louvain method (Blondel, Guillaume, Lambiotte, Lefebvre, « Fast
//! unfolding of communities in large networks », J. Stat. Mech. 2008): local moves of each node to the neighbouring
//! community of best modularity gain, then the aggregation of each community into a node, repeated while the partition
//! changes. Deterministic: nodes in index order, ties kept on the current community, then the smallest one.

/// One undirected weighted edge `(a, b, weight)`; `a == b` is a self-loop.
pub type Edge = (usize, usize, f64);

/// The community of each of the `n` nodes, numbered from 0 in order of first appearance.
pub fn louvain(n: usize, edges: &[Edge]) -> Vec<usize> {
    // The current graph: an adjacency list, a self-loop stored once (it counts twice in its node's degree).
    let mut adjacency: Vec<Vec<(usize, f64)>> = vec![Vec::new(); n];
    for &(a, b, w) in edges {
        adjacency[a].push((b, w));
        if a != b {
            adjacency[b].push((a, w));
        }
    }
    // The community of each original node, through the levels.
    let mut of_node: Vec<usize> = (0..n).collect();
    loop {
        let level = one_level(&adjacency);
        let k = level.iter().copied().max().map_or(0, |c| c + 1);
        if k == adjacency.len() {
            break;
        }
        for c in of_node.iter_mut() {
            *c = level[*c];
        }
        adjacency = aggregate(&adjacency, &level, k);
    }
    renumber(&of_node)
}

fn degree(adjacency: &[Vec<(usize, f64)>], i: usize) -> f64 {
    adjacency[i].iter().map(|&(j, w)| if j == i { 2.0 * w } else { w }).sum()
}

/// The local moves of one level: each node to the neighbouring community of best gain, until a pass moves nothing.
/// Returns the communities renumbered from 0.
fn one_level(adjacency: &[Vec<(usize, f64)>]) -> Vec<usize> {
    let n = adjacency.len();
    let k: Vec<f64> = (0..n).map(|i| degree(adjacency, i)).collect();
    let m2: f64 = k.iter().sum();
    let mut community: Vec<usize> = (0..n).collect();
    if m2 <= 0.0 {
        return community;
    }
    let mut total = k.clone();
    loop {
        let mut moved = false;
        for i in 0..n {
            let current = community[i];
            // The weight from i to each neighbouring community, in community order (determinism).
            let mut towards: std::collections::BTreeMap<usize, f64> = std::collections::BTreeMap::new();
            for &(j, w) in &adjacency[i] {
                if j != i {
                    *towards.entry(community[j]).or_default() += w;
                }
            }
            total[current] -= k[i];
            let gain = |c: usize, inside: f64| inside - total[c] * k[i] / m2;
            let mut best = current;
            let mut best_gain = gain(current, towards.get(&current).copied().unwrap_or(0.0));
            for (&c, &inside) in &towards {
                let g = gain(c, inside);
                if g > best_gain + 1e-12 {
                    best = c;
                    best_gain = g;
                }
            }
            total[best] += k[i];
            if best != current {
                community[i] = best;
                moved = true;
            }
        }
        if !moved {
            break;
        }
    }
    renumber(&community)
}

/// Each community of `level` becomes a node; the weight between two communities is the sum of their edges, the weight
/// inside one its self-loop.
fn aggregate(adjacency: &[Vec<(usize, f64)>], level: &[usize], k: usize) -> Vec<Vec<(usize, f64)>> {
    let mut weights: std::collections::BTreeMap<(usize, usize), f64> = std::collections::BTreeMap::new();
    for (i, neighbours) in adjacency.iter().enumerate() {
        for &(j, w) in neighbours {
            if j >= i {
                let (a, b) = (level[i].min(level[j]), level[i].max(level[j]));
                *weights.entry((a, b)).or_default() += w;
            }
        }
    }
    let mut next = vec![Vec::new(); k];
    for ((a, b), w) in weights {
        next[a].push((b, w));
        if a != b {
            next[b].push((a, w));
        }
    }
    next
}

/// Community numbers from 0, in order of first appearance.
fn renumber(community: &[usize]) -> Vec<usize> {
    let mut seen: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
    community
        .iter()
        .map(|c| {
            let next = seen.len();
            *seen.entry(*c).or_insert(next)
        })
        .collect()
}

/// The modularity of a partition: Σ_c (L_c / m − (d_c / 2m)²), L_c the weight inside c, d_c its total degree.
pub fn modularity(n: usize, edges: &[Edge], community: &[usize]) -> f64 {
    let m: f64 = edges.iter().map(|e| e.2).sum();
    if m <= 0.0 {
        return 0.0;
    }
    let k = community.iter().copied().max().map_or(0, |c| c + 1);
    let (mut inside, mut degree) = (vec![0.0; k], vec![0.0; k]);
    for &(a, b, w) in edges {
        degree[community[a]] += w;
        degree[community[b]] += w;
        if community[a] == community[b] {
            inside[community[a]] += w;
        }
    }
    let _ = n;
    (0..k).map(|c| inside[c] / m - (degree[c] / (2.0 * m)).powi(2)).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn groups(community: &[usize]) -> Vec<Vec<usize>> {
        let k = community.iter().copied().max().map_or(0, |c| c + 1);
        let mut g = vec![Vec::new(); k];
        for (i, &c) in community.iter().enumerate() {
            g[c].push(i);
        }
        g
    }

    /// Two cliques of five nodes joined by one edge: two communities, exactly the cliques.
    #[test]
    fn two_cliques_joined_by_one_edge_are_two_communities() {
        let mut edges = Vec::new();
        for base in [0, 5] {
            for a in base..base + 5 {
                for b in a + 1..base + 5 {
                    edges.push((a, b, 1.0));
                }
            }
        }
        edges.push((4, 5, 1.0));
        let c = louvain(10, &edges);
        assert_eq!(groups(&c), vec![vec![0, 1, 2, 3, 4], vec![5, 6, 7, 8, 9]], "{c:?}");
    }

    /// Zachary's karate club (W. W. Zachary, 1977; the edge list of NetworkX's karate_club_graph, 34 nodes, 78 edges):
    /// Louvain finds a partition of modularity ≈ 0.42 in 3 to 5 communities (NetworkX: 4, Q ≈ 0.4188), where the
    /// instructor (0) and the administrator (33), the two leaders of the split, are apart.
    #[test]
    fn zachary_karate_club_splits_its_two_leaders_with_a_high_modularity() {
        let adjacency: [(usize, &[usize]); 26] = [
            (0, &[1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 13, 17, 19, 21, 31]),
            (1, &[2, 3, 7, 13, 17, 19, 21, 30]),
            (2, &[3, 7, 8, 9, 13, 27, 28, 32]),
            (3, &[7, 12, 13]),
            (4, &[6, 10]),
            (5, &[6, 10, 16]),
            (6, &[16]),
            (8, &[30, 32, 33]),
            (9, &[33]),
            (13, &[33]),
            (14, &[32, 33]),
            (15, &[32, 33]),
            (18, &[32, 33]),
            (19, &[33]),
            (20, &[32, 33]),
            (22, &[32, 33]),
            (23, &[25, 27, 29, 32, 33]),
            (24, &[25, 27, 31]),
            (25, &[31]),
            (26, &[29, 33]),
            (27, &[33]),
            (28, &[31, 33]),
            (29, &[32, 33]),
            (30, &[32, 33]),
            (31, &[32, 33]),
            (32, &[33]),
        ];
        let edges: Vec<Edge> = adjacency.iter().flat_map(|&(a, bs)| bs.iter().map(move |&b| (a, b, 1.0))).collect();
        assert_eq!(edges.len(), 78);
        let c = louvain(34, &edges);
        let q = modularity(34, &edges, &c);
        let k = groups(&c).len();
        assert!(q >= 0.41, "modularity {q:.4}, {k} communities: {c:?}");
        assert!((3..=5).contains(&k), "{k} communities: {c:?}");
        assert_ne!(c[0], c[33], "the two leaders are apart: {c:?}");
        assert_eq!(louvain(34, &edges), c, "deterministic");
    }

    /// Without edges, every node is alone; the modularity of nothing is 0.
    #[test]
    fn isolated_nodes_stay_alone() {
        assert_eq!(louvain(3, &[]), vec![0, 1, 2]);
        assert_eq!(modularity(3, &[], &[0, 1, 2]), 0.0);
    }
}
