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
}

/// The proposal for `content`, the text of `path`.
pub fn propose_split(path: &str, content: &str) -> SplitProposal {
    let _ = content;
    SplitProposal { path: path.to_string(), total_lines: 0, groups: Vec::new(), tests: Vec::new(), crossings: Vec::new(), modularity: 0.0 }
}

impl SplitProposal {
    /// For the reader: the summary, a section per proposed file with its elements and lines, the tests, then the
    /// elements to make visible.
    pub fn to_markdown(&self) -> String {
        String::new()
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
