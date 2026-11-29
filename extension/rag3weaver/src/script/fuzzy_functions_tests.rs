//! The witnesses of the scripts' functions of nearness, each by a real `RhaiNode` in a declared graph.

use serde_json::json;

use super::text_functions_tests::script_on;

/// **The distance between two texts, and the groups of neighbouring values**: a group gathers the values that differ
/// only by case, accents, spaces at their edges or a slip, the most frequent by the column's profile proposed as its
/// canonical value; a value without a neighbour makes no group.
#[test]
fn a_script_measures_edit_distance_and_groups_neighbouring_values_with_their_canonical_one() {
    let values = json!(["Électrique", "electrique", "Essence", "Diesel", "Electrique ", "essence", "Hybride", "Hybrid"]);
    let profile = json!({ "name": "Énergie", "values": [{ "value": "Essence", "count": 7 }, { "value": "electrique", "count": 5 }, { "value": "Électrique", "count": 2 }, { "value": "essence", "count": 1 }] });
    let out = script_on(
        json!({ "values": values, "profile": profile }),
        "#{ d: edit_distance(`Clio`, `Cléo`), same: similarity(`Zoé`, `Zoé`), far: similarity(`Clio`, `Diesel`), plain: neighbours(input.values, 0.85), canonical: neighbours(input.values, 0.85, input.profile) }",
    )
    .expect("the script runs");
    assert_eq!(out["d"], json!(1), "one letter apart");
    assert_eq!(out["same"], json!(1.0));
    assert!(out["far"].as_f64().is_some_and(|f| f < 0.5), "{}", out["far"]);
    assert_eq!(
        out["plain"],
        json!([
            { "values": ["Électrique", "electrique", "Electrique "], "canonical": null },
            { "values": ["Essence", "essence"], "canonical": null },
            { "values": ["Hybride", "Hybrid"], "canonical": null }
        ]),
        "in the order of their first value; Diesel has no neighbour"
    );
    assert_eq!(out["canonical"][0]["canonical"], json!("electrique"), "the most frequent of the group by the profile");
    assert_eq!(out["canonical"][1]["canonical"], json!("Essence"));
    assert_eq!(out["canonical"][2]["canonical"], json!("Hybride"), "a group the profile does not count: its first value");
}
