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
    pub crossings: Vec<Crossing>,
    pub modularity: f64,
    /// The lines between the elements (`use`s, attributes, blank lines): they stay in the parent module.
    pub glue_lines: usize,
}

/// The proposal for `content`, the text of `path`.
pub fn propose_split(path: &str, content: &str) -> SplitProposal {
    use std::collections::{BTreeMap, HashMap};
    let name = std::path::Path::new(path).file_name().and_then(|n| n.to_str()).unwrap_or(path).to_string();
    let analysis = crate::code::analyze("/split", vec![(name, content.to_string())]);
    let scopes = &analysis.scopes;
    // The top-level scopes: those no other scope contains (by lines), in file order.
    let contains = |a: &crate::code::ScopeRecord, b: &crate::code::ScopeRecord| {
        (a.start_line, std::cmp::Reverse(a.end_line)) < (b.start_line, std::cmp::Reverse(b.end_line)) && a.start_line <= b.start_line && b.end_line <= a.end_line
    };
    // The analyser's file scopes (`file_scope_NN`: the lines between the items, `use`s and attributes) are glue: they stay
    // in the parent module, outside the groups.
    let glue = |s: &crate::code::ScopeRecord| s.name.starts_with("file_scope_");
    let mut top: Vec<usize> =
        (0..scopes.len()).filter(|&i| !glue(&scopes[i]) && !scopes.iter().any(|o| !glue(o) && contains(o, &scopes[i]))).collect();
    let glue_lines: usize = scopes.iter().filter(|s| glue(s)).map(|s| s.end_line + 1 - s.start_line).sum();
    top.sort_by_key(|&i| (scopes[i].start_line, scopes[i].end_line));
    // Elements: the top-level scopes of the same name merged (a type and its impl blocks), in order of first appearance.
    let mut elements: Vec<SplitElement> = Vec::new();
    let mut is_test: Vec<bool> = Vec::new();
    let mut element_of_top: HashMap<usize, usize> = HashMap::new();
    for &i in &top {
        let s = &scopes[i];
        let e = match elements.iter().position(|e| e.name == s.name) {
            Some(e) => e,
            None => {
                elements.push(SplitElement { name: s.name.clone(), kind: s.scope_type.clone(), ranges: Vec::new(), lines: 0 });
                is_test.push(false);
                elements.len() - 1
            }
        };
        elements[e].ranges.push((s.start_line, s.end_line));
        elements[e].lines += s.end_line + 1 - s.start_line;
        element_of_top.insert(i, e);
    }
    // Each scope's element: the top-level scope that contains it, or itself. A test anywhere makes its element a test.
    let element_of: Vec<Option<usize>> = (0..scopes.len())
        .map(|i| {
            element_of_top.get(&i).copied().or_else(|| {
                top.iter().find(|&&t| contains(&scopes[t], &scopes[i])).and_then(|t| element_of_top.get(t).copied())
            })
        })
        .collect();
    for (i, s) in scopes.iter().enumerate() {
        if let Some(e) = element_of[i] {
            if !s.test_role.is_empty() {
                is_test[e] = true;
            }
        }
    }
    let by_key: HashMap<&str, usize> = scopes.iter().enumerate().map(|(i, s)| (s.key.as_str(), i)).collect();
    // The links between elements outside the tests: each CONSUMES between two scopes of different elements.
    let mut weights: BTreeMap<(usize, usize), f64> = BTreeMap::new();
    let mut uses: BTreeMap<(usize, usize), f64> = BTreeMap::new();
    for r in &analysis.relations {
        if r.rel != "CONSUMES" || r.from_entity != crate::code::SCOPE || r.to_entity != crate::code::SCOPE {
            continue;
        }
        let (Some(&a), Some(&b)) = (by_key.get(r.from_key.as_str()), by_key.get(r.to_key.as_str())) else { continue };
        let (Some(ea), Some(eb)) = (element_of[a], element_of[b]) else { continue };
        if ea == eb || is_test[ea] || is_test[eb] {
            continue;
        }
        *weights.entry((ea.min(eb), ea.max(eb))).or_default() += 1.0;
        *uses.entry((ea, eb)).or_default() += 1.0;
    }
    // Communities over the elements outside the tests.
    let kept: Vec<usize> = (0..elements.len()).filter(|&e| !is_test[e]).collect();
    let index: HashMap<usize, usize> = kept.iter().enumerate().map(|(i, &e)| (e, i)).collect();
    let edges: Vec<crate::community::Edge> = weights.iter().map(|(&(a, b), &w)| (index[&a], index[&b], w)).collect();
    let community = crate::community::louvain(kept.len(), &edges);
    let modularity = crate::community::modularity(kept.len(), &edges, &community);
    let k = community.iter().copied().max().map_or(0, |c| c + 1);
    let group_of = |e: usize| community[index[&e]];
    // Each group and its name.
    let mut groups: Vec<SplitGroup> = Vec::new();
    for c in 0..k {
        let members: Vec<usize> = kept.iter().copied().filter(|&e| group_of(e) == c).collect();
        let used = |e: usize| members.iter().map(|&f| uses.get(&(f, e)).copied().unwrap_or(0.0)).sum::<f64>();
        // Named after its largest element (the type, usually), then its most used, then the first.
        let head = members
            .iter()
            .copied()
            .max_by(|&a, &b| elements[a].lines.cmp(&elements[b].lines).then(used(a).total_cmp(&used(b))).then(b.cmp(&a)))
            .unwrap();
        let (mut inside, mut outside) = (0.0, 0.0);
        for (&(a, b), &w) in &weights {
            match (group_of(a) == c, group_of(b) == c) {
                (true, true) => inside += w,
                (true, false) | (false, true) => outside += w,
                _ => {}
            }
        }
        groups.push(SplitGroup {
            name: module_name(&elements[head].name),
            lines: members.iter().map(|&e| elements[e].lines).sum(),
            elements: members.iter().map(|&e| elements[e].clone()).collect(),
            inside,
            outside,
        });
    }
    // Two groups of the same proposed name: the second takes its rank.
    for i in 0..groups.len() {
        if groups[..i].iter().any(|g| g.name == groups[i].name) {
            groups[i].name = format!("{}_{}", groups[i].name, i + 1);
        }
    }
    // The elements another group uses.
    let mut crossings: Vec<Crossing> = Vec::new();
    for &e in &kept {
        let mut users: Vec<String> = kept
            .iter()
            .copied()
            .filter(|&f| group_of(f) != group_of(e) && uses.contains_key(&(f, e)))
            .map(|f| groups[group_of(f)].name.clone())
            .collect();
        users.sort();
        users.dedup();
        if !users.is_empty() {
            crossings.push(Crossing { element: elements[e].name.clone(), group: groups[group_of(e)].name.clone(), used_by: users });
        }
    }
    SplitProposal {
        path: path.to_string(),
        total_lines: content.lines().count(),
        groups,
        tests: (0..elements.len()).filter(|&e| is_test[e]).map(|e| elements[e].clone()).collect(),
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
            for e in &g.elements {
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
        let p = propose_split(&path, &std::fs::read_to_string(&path).unwrap());
        std::fs::write(std::env::var("SPLIT_OUT").expect("SPLIT_OUT"), p.to_markdown()).unwrap();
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
