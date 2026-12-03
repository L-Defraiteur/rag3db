//! Offline arithmetic on immutable captured inputs; no model, Ledger write or source-task mutation.
use super::input_bound;
use crate::llm::{GenOptions,Turn};
use crate::tools::ToolDef;
use serde_json::{json,Value};

#[test]
#[ignore="explicit offline review of immutable second concession capture"]
fn captured_orchestrator_bounds_match_reservations_before_reviewing_refusal() {
    let source=std::path::PathBuf::from(std::env::var_os("BANC_INPUT_CAPTURE").expect("immutable capture"));
    let output=std::path::PathBuf::from(std::env::var_os("BANC_INPUT_REVIEW").expect("separate output"));
    assert!(!output.starts_with(&source));std::fs::create_dir_all(&output).unwrap();
    let ledger:Value=serde_json::from_slice(&std::fs::read(source.join("budget-after.json")).unwrap()).unwrap();
    let reserves:Vec<_>=ledger["lines"].as_array().unwrap().iter().filter(|l|l["kind"]=="reserve"&&l["caller"]["run"]=="team-1a23e3060f9-13"&&l["tokens"]["output"]==8192).collect();
    assert_eq!(reserves.len(),5);
    let mut reviews=Vec::new();
    for index in 2..=7 {
        let path=source.join(format!("model-inputs/{index:04}-orchestrator.json"));
        let capture:Value=serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        let turns:Vec<Turn>=serde_json::from_value(capture["messages"].clone()).unwrap();
        let tools:Vec<ToolDef>=capture["offered_tools"].as_array().unwrap().iter().map(|t|{
            let f=&t["function"];ToolDef{name:f["name"].as_str().unwrap().into(),description:f["description"].as_str().unwrap().into(),parameters:f["parameters"].clone()}
        }).collect();
        let opts=GenOptions{max_tokens:capture["max_tokens"].as_u64().unwrap() as usize,tools,..Default::default()};
        let bound=input_bound(&turns,&opts);
        let matches:Vec<_>=reserves.iter().filter(|l|l["tokens"]["input"]==bound).map(|l|l["id"].clone()).collect();
        if index<7 {assert_eq!(matches.len(),1,"exact reservation must match before interpreting refused bound: {path:?} {bound}");}
        let tool_rows=opts.tools.iter().map(|t|json!({"name":t.name,"debug_bytes":format!("{t:?}").len(),"description_bytes":t.description.len(),"parameters_json_bytes":t.parameters.to_string().len()})).collect::<Vec<_>>();
        let turn_rows=turns.iter().map(|t|json!({"role":t.role,"tool_name":t.tool_name,"call_id":t.tool_call_id,"content_bytes":t.content.len(),"debug_bytes":format!("{t:?}").len()})).collect::<Vec<_>>();
        let tool_debug=format!("{:?}",opts.tools).len();let response_debug=format!("{:?}",opts.response_format).len();
        let systems=turns.iter().filter(|t|t.role=="system").map(|t|format!("{t:?}").len()).sum::<usize>();
        let mut variants=Vec::new();
        for (name,names) in [("remove_earlier_listings_keep_depth_all",vec!["list_files"]),("remove_small_source_context_reads",vec!["read_file"]),("remove_manifest_inspection",vec!["read_declaration"]),("combine_earlier_listings_and_small_reads",vec!["list_files","read_file"])] {
            let remove:Vec<String>=turns.iter().flat_map(|t|&t.tool_calls).filter(|c|{
                let a:Value=serde_json::from_str(&c.arguments).unwrap();
                names.contains(&c.name.as_str())&&if c.name=="list_files" {a["depth"]!="all"}else if c.name=="read_declaration" {a["path"]=="backend.json"}else{a["path"]=="README.md"||a["path"]=="src/lib.rs"}
            }).map(|c|c.id.clone()).collect();
            let filtered=turns.iter().filter(|t|!t.tool_call_id.as_ref().is_some_and(|id|remove.contains(id))).cloned().map(|mut t|{t.tool_calls.retain(|c|!remove.contains(&c.id));t}).filter(|t|!(t.role=="assistant"&&t.tool_calls.is_empty()&&t.content.is_empty())).collect::<Vec<_>>();
            let other=input_bound(&filtered,&opts);
            variants.push(json!({"case":name,"removed_call_ids":remove,"input_bound":other,"saved_bound_units":bound-other,"all_tool_definitions_unchanged":true,"not_a_model_path_proof":true}));
        }
        reviews.push(json!({"capture":path,"input_bound":bound,"output_bound":opts.max_tokens,"matched_reserve_ids":matches,"turns_debug_bytes":format!("{turns:?}").len(),"tool_catalogue_debug_bytes":tool_debug,"response_format_debug_bytes":response_debug,"system_turns_debug_bytes":systems,"tools":tool_rows,"turns":turn_rows,"variants":variants}));
    }
    let report=json!({"source_of_formula":"usage_ledger::input_bound actual function","unit":"Rust Debug UTF-8 bytes used as conservative token upper bound, not actual tokenizer tokens","root_response_format":"None; five actual reserve calibrations exact","provider_constructions":0,"ledger_writes":0,"reviews":reviews});
    std::fs::write(output.join("native-input-bound-review.json"),serde_json::to_vec_pretty(&report).unwrap()).unwrap();
}
