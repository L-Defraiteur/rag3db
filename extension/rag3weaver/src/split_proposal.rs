//! **The pre-tidying of a large file** (5 December 2026, Lucie: `catalog.rs` 16 k lines, `backend.rs` 14 k): its
//! top-level elements (a type with its `impl`s, a function, a constant, a module) and the calls and uses between them,
//! grouped by [`crate::community::louvain`] into elements closely linked together and little linked to the rest, the
//! tests apart; each group a proposed sub-module, named after its most used element, with the elements that another
//! group uses (their visibility to widen). A proposal only: nothing is moved. From the file's own analysis
//! ([`crate::code::analyze`]), so any language of codeparsers; who calls in from other files is a second step.

use serde::Serialize;

/// A top-level element: a scope no other scope contains, the same name merged (a type and its `impl` blocks).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct SplitElement {
    pub name: String,
    pub kind: String,
    /// The ranges of its scopes, `start-end`, in file order.
    pub ranges: Vec<(usize, usize)>,
    pub lines: usize,
}

/// A proposed sub-module.
#[derive(Debug, Clone, Serialize)]
pub struct SplitGroup {
    /// The proposed file name, from its most used element.
    pub name: String,
    pub elements: Vec<SplitElement>,
    pub lines: usize,
    /// The weight of the links inside the group, and towards the other groups.
    pub inside: f64,
    pub outside: f64,
    /// Its uses outside the file, by module of the project (`dataflow`, `daemon_host`…): what it depends on.
    #[serde(default)]
    pub outside_modules: std::collections::BTreeMap<String, usize>,
}

/// An element used by another group: it must be visible to it (`pub(super)` in Rust).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Crossing {
    pub element: String,
    pub group: String,
    pub used_by: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SplitProposal {
    pub path: String,
    pub total_lines: usize,
    pub groups: Vec<SplitGroup>,
    /// The tests, kept apart (a `tests` module of their own).
    pub tests: Vec<SplitElement>,
    /// The elements linked to nothing else in the file (called from other files): they stay with the type, in the
    /// parent module.
    pub isolated: Vec<SplitElement>,
    pub crossings: Vec<Crossing>,
    pub modularity: f64,
    /// The lines between the elements (`use`s, attributes, blank lines): they stay in the parent module.
    pub glue_lines: usize,
}

/// How large an element may be before its members are grouped one by one (a type whose `impl` blocks hold most of the
/// file: `Catalog` in `catalog.rs`, 12 595 lines). Rust allows several `impl` blocks, one per sub-module.
pub const LARGE_ELEMENT_LINES: usize = 800;

/// The proposal for `content`, the text of `path`.
pub fn propose_split(path: &str, content: &str) -> SplitProposal {
    propose_split_with(path, content, LARGE_ELEMENT_LINES)
}

/// **The proposal within its project** (5 December 2026, archi: `catalog` is the knot of the `core`↔`dataflow` cycle):
/// `path` among `project` (relative paths and texts); the uses of each element towards the other files, by module, weigh
/// in the grouping (the elements that use the same module go together, one sub-module carries the dependency) and are
/// said per group.
pub fn propose_split_in(path: &str, project: Vec<(String, String)>, large: usize) -> SplitProposal {
    propose(path, path, project, large)
}

/// [`propose_split`], an element above `large` lines decomposed into its members (`Type::method`), the type's own
/// definition kept as an element.
pub fn propose_split_with(path: &str, content: &str, large: usize) -> SplitProposal {
    let name = std::path::Path::new(path).file_name().and_then(|n| n.to_str()).unwrap_or(path).to_string();
    propose(path, &name.clone(), vec![(name, content.to_string())], large)
}

/// The module of a project's file, its first folder under `src/` (`src/dataflow/x.rs` → `dataflow`, `src/host.rs` →
/// `host`): the unit an element depends on outside its file.
fn module_of(file: &str) -> String {
    let rest = match file.rfind("/src/") {
        Some(i) => &file[i + 5..],
        None => file.strip_prefix("src/").unwrap_or(file),
    };
    let head = rest.split('/').next().unwrap_or(rest);
    head.strip_suffix(".rs").unwrap_or(head).to_string()
}

fn propose(display: &str, target: &str, project: Vec<(String, String)>, large: usize) -> SplitProposal {
    use std::collections::{BTreeMap, BTreeSet, HashMap};
    let total_lines = project.iter().find(|(p, _)| p == target).map_or(0, |(_, c)| c.lines().count());
    let analysis = crate::code::analyze("/split", project);
    let scopes = &analysis.scopes;
    let mine = |i: usize| scopes[i].file_path == target;
    let contains = |a: &crate::code::ScopeRecord, b: &crate::code::ScopeRecord| {
        a.file_path == b.file_path
            && (a.start_line, std::cmp::Reverse(a.end_line)) < (b.start_line, std::cmp::Reverse(b.end_line))
            && a.start_line <= b.start_line
            && b.end_line <= a.end_line
    };
    // Glue, outside the groups: the analyser's file scopes (`file_scope_NN`: the lines between the items, `use`s and
    // attributes) and a module declared on one line (`mod x;`); they stay in the parent module.
    let glue = |s: &crate::code::ScopeRecord| {
        s.name.starts_with("file_scope_") || (matches!(s.scope_type.as_str(), "namespace" | "module") && s.start_line == s.end_line)
    };
    let ours: Vec<usize> = (0..scopes.len()).filter(|&i| mine(i)).collect();
    let glue_lines: usize = ours.iter().filter(|&&i| glue(&scopes[i])).map(|&i| scopes[i].end_line + 1 - scopes[i].start_line).sum();
    // The direct children of a scope: the non-glue scopes it contains that no other non-glue scope inside it contains.
    let children = |p: usize| -> Vec<usize> {
        let inside: Vec<usize> = ours.iter().copied().filter(|&i| !glue(&scopes[i]) && contains(&scopes[p], &scopes[i])).collect();
        inside.iter().copied().filter(|&i| !inside.iter().any(|&o| contains(&scopes[o], &scopes[i]))).collect()
    };
    let mut top: Vec<usize> = ours
        .iter()
        .copied()
        .filter(|&i| !glue(&scopes[i]) && !ours.iter().any(|&o| !glue(&scopes[o]) && contains(&scopes[o], &scopes[i])))
        .collect();
    top.sort_by_key(|&i| (scopes[i].start_line, scopes[i].end_line));
    // The top-level scopes of the same name merged (a type and its impl blocks), in order of first appearance.
    let mut merged: Vec<(String, Vec<usize>)> = Vec::new();
    for &i in &top {
        match merged.iter_mut().find(|(n, _)| *n == scopes[i].name) {
            Some((_, roots)) => roots.push(i),
            None => merged.push((scopes[i].name.clone(), vec![i])),
        }
    }
    let span = |roots: &[usize]| roots.iter().map(|&r| scopes[r].end_line + 1 - scopes[r].start_line).sum::<usize>();
    // The units grouped: an element, or, for one above `large` lines, its definition and each of its members.
    let mut units: Vec<(String, String, Vec<usize>)> = Vec::new();
    for (n, roots) in merged {
        let with_children: Vec<usize> = roots.iter().copied().filter(|&r| !children(r).is_empty()).collect();
        if span(&roots) <= large || with_children.is_empty() {
            units.push((n, scopes[roots[0]].scope_type.clone(), roots));
            continue;
        }
        let definition: Vec<usize> = roots.iter().copied().filter(|r| !with_children.contains(r)).collect();
        if !definition.is_empty() {
            units.push((n.clone(), scopes[definition[0]].scope_type.clone(), definition));
        }
        for r in with_children {
            for c in children(r) {
                units.push((format!("{n}::{}", scopes[c].name), scopes[c].scope_type.clone(), vec![c]));
            }
        }
    }
    let elements: Vec<SplitElement> = units
        .iter()
        .map(|(n, kind, roots)| {
            let mut ranges: Vec<(usize, usize)> = roots.iter().map(|&r| (scopes[r].start_line, scopes[r].end_line)).collect();
            ranges.sort();
            SplitElement { name: n.clone(), kind: kind.clone(), lines: span(roots), ranges }
        })
        .collect();
    // Each scope of the file's element: the unit one of whose roots is it or contains it.
    let element_of: Vec<Option<usize>> = (0..scopes.len())
        .map(|i| {
            if !mine(i) {
                return None;
            }
            units.iter().position(|(_, _, roots)| roots.iter().any(|&r| r == i || contains(&scopes[r], &scopes[i])))
        })
        .collect();
    let mut is_test: Vec<bool> = vec![false; elements.len()];
    for (i, s) in scopes.iter().enumerate() {
        if let Some(e) = element_of[i] {
            if !s.test_role.is_empty() {
                is_test[e] = true;
            }
        }
    }
    let by_key: HashMap<&str, usize> = scopes.iter().enumerate().map(|(i, s)| (s.key.as_str(), i)).collect();
    // The links between elements outside the tests (each CONSUMES between two scopes of different elements), and the
    // uses of each element towards the other files' modules.
    let mut weights: BTreeMap<(usize, usize), f64> = BTreeMap::new();
    let mut uses: BTreeMap<(usize, usize), f64> = BTreeMap::new();
    let mut outward: BTreeMap<(usize, String), usize> = BTreeMap::new();
    for r in &analysis.relations {
        if r.rel != "CONSUMES" || r.from_entity != crate::code::SCOPE || r.to_entity != crate::code::SCOPE {
            continue;
        }
        let (Some(&a), Some(&b)) = (by_key.get(r.from_key.as_str()), by_key.get(r.to_key.as_str())) else { continue };
        let Some(ea) = element_of[a] else { continue };
        if is_test[ea] {
            continue;
        }
        match element_of[b] {
            Some(eb) if eb != ea && !is_test[eb] => {
                *weights.entry((ea.min(eb), ea.max(eb))).or_default() += 1.0;
                *uses.entry((ea, eb)).or_default() += 1.0;
            }
            None if !mine(b) => *outward.entry((ea, module_of(&scopes[b].file_path))).or_default() += 1,
            _ => {}
        }
    }
    // The uses towards other files that the analysis leaves as rendezvous (resolved at ingest, by name): a name defined
    // in other files of a single module is a use of that module; a name found in several modules is not guessed.
    let mut defined_in: HashMap<&str, BTreeSet<String>> = HashMap::new();
    for (i, sc) in scopes.iter().enumerate() {
        if !mine(i) && !glue(sc) {
            defined_in.entry(sc.name.as_str()).or_default().insert(module_of(&sc.file_path));
        }
    }
    for (key, name, kind) in &analysis.pending {
        if kind != "CONSUMES" {
            continue;
        }
        let Some(&a) = by_key.get(key.as_str()) else { continue };
        let Some(ea) = element_of[a] else { continue };
        if is_test[ea] {
            continue;
        }
        let short = name.rsplit("::").next().unwrap_or(name);
        if let Some(ms) = defined_in.get(short).filter(|ms| ms.len() == 1) {
            *outward.entry((ea, ms.iter().next().unwrap().clone())).or_default() += 1;
        }
    }
    // An element linked to nothing, inside or outside the file, stays in the parent module, with the type.
    let linked = |e: usize| weights.keys().any(|&(a, b)| a == e || b == e) || outward.keys().any(|(a, _)| *a == e);
    let isolated: Vec<usize> = (0..elements.len()).filter(|&e| !is_test[e] && !linked(e)).collect();
    let kept: Vec<usize> = (0..elements.len()).filter(|&e| !is_test[e] && linked(e)).collect();
    let index: HashMap<usize, usize> = kept.iter().enumerate().map(|(i, &e)| (e, i)).collect();
    // Communities over the elements and one node per outer module, an element's use of a module weighing 1 whatever its
    // number of calls (a module used everywhere must not glue the file together).
    let modules: Vec<String> = outward.keys().map(|(_, m)| m.clone()).collect::<BTreeSet<_>>().into_iter().collect();
    let module_node: HashMap<&str, usize> = modules.iter().enumerate().map(|(j, m)| (m.as_str(), kept.len() + j)).collect();
    let mut edges: Vec<crate::community::Edge> = weights.iter().map(|(&(a, b), &w)| (index[&a], index[&b], w)).collect();
    for (e, m) in outward.keys() {
        edges.push((index[e], module_node[m.as_str()], 1.0));
    }
    let nodes = kept.len() + modules.len();
    let community = crate::community::louvain(nodes, &edges);
    let modularity = crate::community::modularity(nodes, &edges, &community);
    let k = community.iter().copied().max().map_or(0, |c| c + 1);
    let comm_of = |e: usize| community[index[&e]];
    // Each community with elements is a group; the modules' nodes are not files.
    let mut groups: Vec<SplitGroup> = Vec::new();
    let mut group_at: HashMap<usize, usize> = HashMap::new();
    for c in 0..k {
        let members: Vec<usize> = kept.iter().copied().filter(|&e| comm_of(e) == c).collect();
        if members.is_empty() {
            continue;
        }
        let used = |e: usize| members.iter().map(|&f| uses.get(&(f, e)).copied().unwrap_or(0.0)).sum::<f64>();
        // Named after its largest element (the type, usually), then its most used, then the first.
        let head = members
            .iter()
            .copied()
            .max_by(|&a, &b| elements[a].lines.cmp(&elements[b].lines).then(used(a).total_cmp(&used(b))).then(b.cmp(&a)))
            .unwrap();
        let (mut inside, mut outside) = (0.0, 0.0);
        for (&(a, b), &w) in &weights {
            match (comm_of(a) == c, comm_of(b) == c) {
                (true, true) => inside += w,
                (true, false) | (false, true) => outside += w,
                _ => {}
            }
        }
        let mut outside_modules: BTreeMap<String, usize> = BTreeMap::new();
        for ((e, m), n) in &outward {
            if members.contains(e) {
                *outside_modules.entry(m.clone()).or_default() += n;
            }
        }
        group_at.insert(c, groups.len());
        groups.push(SplitGroup {
            name: module_name(elements[head].name.rsplit("::").next().unwrap_or(&elements[head].name)),
            lines: members.iter().map(|&e| elements[e].lines).sum(),
            elements: members.iter().map(|&e| elements[e].clone()).collect(),
            inside,
            outside,
            outside_modules,
        });
    }
    // Two groups of the same proposed name: the second takes its rank.
    for i in 0..groups.len() {
        if groups[..i].iter().any(|g| g.name == groups[i].name) {
            groups[i].name = format!("{}_{}", groups[i].name, i + 1);
        }
    }
    let group_name = |e: usize| groups[group_at[&comm_of(e)]].name.clone();
    // The elements another group uses.
    let mut crossings: Vec<Crossing> = Vec::new();
    for &e in &kept {
        let mut users: Vec<String> =
            kept.iter().copied().filter(|&f| comm_of(f) != comm_of(e) && uses.contains_key(&(f, e))).map(group_name).collect();
        users.sort();
        users.dedup();
        if !users.is_empty() {
            crossings.push(Crossing { element: elements[e].name.clone(), group: group_name(e), used_by: users });
        }
    }
    SplitProposal {
        path: display.to_string(),
        total_lines,
        groups,
        tests: (0..elements.len()).filter(|&e| is_test[e]).map(|e| elements[e].clone()).collect(),
        isolated: isolated.iter().map(|&e| elements[e].clone()).collect(),
        crossings,
        modularity,
        glue_lines,
    }
}

/// A file name for a module from an element's name: `ReadView` → `read_view`, `ingest_code` → `ingest_code`.
fn module_name(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 && !out.ends_with('_') {
                out.push('_');
            }
            out.extend(c.to_lowercase());
        } else if c.is_alphanumeric() || c == '_' {
            out.push(c);
        } else if !out.ends_with('_') {
            out.push('_');
        }
    }
    let out = out.trim_matches('_').to_string();
    if out.is_empty() { "part".into() } else { out }
}

impl SplitProposal {
    /// For the reader: the summary, a section per proposed file with its elements and lines, the tests, then the
    /// elements to make visible.
    pub fn to_markdown(&self) -> String {
        let ranges = |e: &SplitElement| e.ranges.iter().map(|(a, b)| format!("{a}-{b}")).collect::<Vec<_>>().join(", ");
        let mut out = format!(
            "# Pré-rangement de `{}` ({} lignes)\n\n{} fichiers proposés, et les tests à part ; modularité {:.2}. Une proposition : rien n'est déplacé.\n",
            self.path,
            self.total_lines,
            self.groups.len(),
            self.modularity
        );
        out.push_str(&format!("{} lignes entre les éléments (`use`, attributs) restent dans le module parent.\n", self.glue_lines));
        for g in &self.groups {
            out.push_str(&format!(
                "\n## `{}.rs` — {} lignes, {} élément(s) ; liens dedans {}, vers les autres {}\n\n",
                g.name,
                g.lines,
                g.elements.len(),
                g.inside,
                g.outside
            ));
            if !g.outside_modules.is_empty() {
                out.push_str(&format!(
                    "hors du fichier : {}\n\n",
                    g.outside_modules.iter().map(|(m, n)| format!("{m} {n}")).collect::<Vec<_>>().join(", ")
                ));
            }
            for e in &g.elements {
                out.push_str(&format!("- `{}` ({}) — {} lignes : {}\n", e.name, e.kind, e.lines, ranges(e)));
            }
        }
        if !self.isolated.is_empty() {
            out.push_str(&format!(
                "\n## Sans lien dans le fichier : restent dans le module parent ({} éléments, {} lignes)\n\n",
                self.isolated.len(),
                self.isolated.iter().map(|e| e.lines).sum::<usize>()
            ));
            for e in &self.isolated {
                out.push_str(&format!("- `{}` ({}) — {} lignes : {}\n", e.name, e.kind, e.lines, ranges(e)));
            }
        }
        if !self.tests.is_empty() {
            out.push_str("\n## Les tests, à part\n\n");
            for e in &self.tests {
                out.push_str(&format!("- `{}` — {} lignes : {}\n", e.name, e.lines, ranges(e)));
            }
        }
        if !self.crossings.is_empty() {
            out.push_str("\n## À rendre visibles (`pub(super)` en Rust)\n\n");
            for c in &self.crossings {
                out.push_str(&format!("- `{}` (dans `{}.rs`), employé par {}\n", c.element, c.group, c.used_by.iter().map(|u| format!("`{u}.rs`")).collect::<Vec<_>>().join(", ")));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TWO_FAMILIES: &str = r#"pub struct Store {
    items: Vec<u32>,
}

impl Store {
    pub fn add(&mut self, x: u32) {
        check(x);
        self.items.push(x);
    }
    pub fn total(&self) -> u32 {
        sum(&self.items)
    }
}

fn check(x: u32) {
    assert!(x < 100);
}

fn sum(v: &[u32]) -> u32 {
    v.iter().sum()
}

pub struct Render {
    width: usize,
}

impl Render {
    pub fn line(&self, s: &str) -> String {
        pad(s, self.width)
    }
    pub fn title(&self, s: &str) -> String {
        upper(&pad(s, self.width))
    }
}

fn pad(s: &str, w: usize) -> String {
    format!("{s:w$}")
}

fn upper(s: &str) -> String {
    s.to_uppercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds() {
        let mut s = Store { items: vec![] };
        s.add(1);
        assert_eq!(s.total(), 1);
    }
}
"#;

    fn names(g: &SplitGroup) -> Vec<&str> {
        let mut n: Vec<&str> = g.elements.iter().map(|e| e.name.as_str()).collect();
        n.sort();
        n
    }

    #[test]
    fn two_families_are_two_groups_named_after_their_type_and_the_tests_apart() {
        let p = propose_split("lib.rs", TWO_FAMILIES);
        let mut groups: Vec<(String, Vec<&str>)> = p.groups.iter().map(|g| (g.name.clone(), names(g))).collect();
        groups.sort();
        assert_eq!(
            groups,
            vec![("render".to_string(), vec!["Render", "pad", "upper"]), ("store".to_string(), vec!["Store", "check", "sum"])],
            "{}",
            p.to_markdown()
        );
        assert_eq!(p.tests.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), vec!["tests"], "{}", p.to_markdown());
        let store = p.groups.iter().find(|g| g.name == "store").unwrap();
        let s = store.elements.iter().find(|e| e.name == "Store").unwrap();
        assert_eq!(s.ranges.len(), 2, "the struct and its impl block, one element: {s:?}");
        assert!(p.crossings.is_empty(), "no element of one family is used by the other: {:?}", p.crossings);
        assert_eq!(p.total_lines, TWO_FAMILIES.lines().count());
    }

    /// The dry run on a real file, until the agent's tool: `SPLIT_FILE=<path> SPLIT_OUT=<markdown> cargo test --lib
    /// split_proposal::tests::the_proposal_of_a_named_file -- --ignored`.
    #[test]
    #[ignore = "a dry run on the file named by SPLIT_FILE, written to SPLIT_OUT"]
    fn the_proposal_of_a_named_file() {
        let path = std::env::var("SPLIT_FILE").expect("SPLIT_FILE");
        // With SPLIT_ROOT (a crate's folder), every `.rs` under its `src/` is read, and SPLIT_FILE is relative to it.
        let p = match std::env::var("SPLIT_ROOT") {
            Ok(root) => {
                let root = std::path::PathBuf::from(root);
                let mut project = Vec::new();
                let mut stack = vec![root.join("src")];
                while let Some(dir) = stack.pop() {
                    for entry in std::fs::read_dir(&dir).unwrap().flatten() {
                        let p = entry.path();
                        if p.is_dir() {
                            stack.push(p);
                        } else if p.extension().is_some_and(|e| e == "rs") {
                            let rel = p.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/");
                            project.push((rel, std::fs::read_to_string(&p).unwrap_or_default()));
                        }
                    }
                }
                propose_split_in(&path, project, LARGE_ELEMENT_LINES)
            }
            Err(_) => propose_split(&path, &std::fs::read_to_string(&path).unwrap()),
        };
        std::fs::write(std::env::var("SPLIT_OUT").expect("SPLIT_OUT"), p.to_markdown()).unwrap();
    }

    /// A type too large is decomposed into its members: each method an element `Type::method`, the struct itself one.
    #[test]
    fn a_type_above_the_threshold_is_grouped_member_by_member() {
        let p = propose_split_with("lib.rs", TWO_FAMILIES, 5);
        let all: Vec<&str> = p.groups.iter().flat_map(|g| g.elements.iter()).chain(p.isolated.iter()).map(|e| e.name.as_str()).collect();
        for name in ["Store", "Store::add", "Store::total", "Render::line", "Render::title", "check", "sum", "pad", "upper"] {
            assert!(all.contains(&name), "{name} missing: {}", p.to_markdown());
        }
        let group_of = |n: &str| p.groups.iter().find(|g| g.elements.iter().any(|e| e.name == n)).map(|g| g.name.clone());
        assert_eq!(group_of("Store::add"), group_of("check"), "add calls check: {}", p.to_markdown());
        assert_eq!(group_of("Render::title"), group_of("upper"), "title calls upper: {}", p.to_markdown());
        assert_ne!(group_of("check"), group_of("upper"), "{}", p.to_markdown());
    }

    /// An element linked to nothing in the file is not a group of its own: it stays in the parent module. A member's
    /// group is named after the member, without its type.
    #[test]
    fn an_isolated_element_stays_in_the_parent_module_and_members_name_their_group_without_the_type() {
        let content = format!("{TWO_FAMILIES}\npub fn lonely() -> u32 {{\n    7\n}}\n");
        let p = propose_split_with("lib.rs", &content, 5);
        assert!(p.isolated.iter().any(|e| e.name == "lonely"), "{}", p.to_markdown());
        assert!(p.groups.iter().all(|g| g.elements.iter().all(|e| e.name != "lonely")), "{}", p.to_markdown());
        assert!(p.groups.iter().all(|g| !g.name.starts_with("store_") && !g.name.starts_with("render_")), "{}", p.to_markdown());
        assert!(p.to_markdown().contains("## Sans lien dans le fichier"), "{}", p.to_markdown());
    }

    /// Two elements with no link inside the file, both using the same module elsewhere, go together, and their group says
    /// the module it depends on; another module's user stays apart.
    #[test]
    fn the_users_of_a_module_outside_the_file_go_together_and_the_group_says_it() {
        let project = vec![
            ("src/lib.rs".to_string(), "use crate::dataflow::run;\nuse crate::host::serve;\n\npub fn p() -> u32 {\n    run(1)\n}\n\npub fn q() -> u32 {\n    run(2)\n}\n\npub fn r() -> u32 {\n    serve(3)\n}\n".to_string()),
            ("src/dataflow/mod.rs".to_string(), "pub fn run(x: u32) -> u32 {\n    x + 1\n}\n".to_string()),
            ("src/host.rs".to_string(), "pub fn serve(x: u32) -> u32 {\n    x * 2\n}\n".to_string()),
        ];
        let p = propose_split_in("src/lib.rs", project, LARGE_ELEMENT_LINES);
        let group_of = |n: &str| p.groups.iter().position(|g| g.elements.iter().any(|e| e.name == n));
        assert!(group_of("p").is_some() && group_of("p") == group_of("q"), "{}", p.to_markdown());
        assert_ne!(group_of("p"), group_of("r"), "{}", p.to_markdown());
        let g = &p.groups[group_of("p").unwrap()];
        assert_eq!(g.outside_modules.get("dataflow"), Some(&2), "{}", p.to_markdown());
        assert!(p.to_markdown().contains("hors du fichier : dataflow 2"), "{}", p.to_markdown());
    }

    #[test]
    fn an_element_used_across_groups_is_a_crossing_and_the_markdown_says_it() {
        // Render's title also uses Store's check: check stays with Store, and Render needs it visible.
        let content = TWO_FAMILIES.replace("upper(&pad(s, self.width))", "{ check(1); upper(&pad(s, self.width)) }");
        let p = propose_split("lib.rs", &content);
        let c = p.crossings.iter().find(|c| c.element == "check").unwrap_or_else(|| panic!("{}", p.to_markdown()));
        assert_eq!((c.group.as_str(), c.used_by.clone()), ("store", vec!["render".to_string()]));
        let md = p.to_markdown();
        assert!(md.contains("## `store.rs`") && md.contains("## `render.rs`") && md.contains("`check`"), "{md}");
    }
}

