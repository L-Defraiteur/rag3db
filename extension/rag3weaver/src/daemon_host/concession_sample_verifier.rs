//! Test-only raw receipt verification. Never normalises headers, business values, or declares product entities.
use serde_json::{json,Value};

pub(super) fn verify(_meta:&Value,range:&Value,_request:&Value,_source_sha:Option<&str>)->Result<Value,String>{
    // Historical predicate reproduced first: the range does not repeat the description's columns.
    if range["rows"].as_array().is_some_and(|a|!a.is_empty())&&range["columns"].as_array().is_some_and(|a|!a.is_empty()) {
        Ok(json!({"raw_sample":true}))
    } else {Err("historical criterion expects columns in range".into())}
}

fn receipts()->(Value,Value,Value){
    let root=std::path::Path::new("/home/lucied/.cache/rag3weaver-build/banc-template-capacity-targeted-20261204");
    let observed:Value=serde_json::from_slice(&std::fs::read(root.join("capacity-discovery.json")).unwrap()).unwrap();
    let meta=serde_json::from_str(observed["metadata_response"].as_str().unwrap()).unwrap();
    let range=serde_json::from_str(observed["sample_response"].as_str().unwrap()).unwrap();
    let final_state:Value=serde_json::from_slice(&std::fs::read(root.join("capacity-final-observation.json")).unwrap()).unwrap();
    let request=final_state["transcript"]["turns"].as_array().unwrap().iter().flat_map(|t|t["tool_calls"].as_array().into_iter().flatten())
        .find(|c|c["name"]==observed["sample_reader_from_contract"]).map(|c|serde_json::from_str(c["arguments"].as_str().unwrap()).unwrap()).unwrap();
    (meta,range,request)
}

#[test]
fn actual_raw_sample_has_matching_document_sheet_columns_and_positions(){
    let(m,r,q)=receipts();let v=verify(&m,&r,&q,m["sha256"].as_str()).expect("actual public reader receipts must qualify as raw");
    assert_eq!(v["columns"].as_array().unwrap().len(),12);
    assert_eq!(v["raw_rows"].as_array().unwrap().len(),2);
    assert_eq!(v["business_normalization"],false);
}

#[test]
fn another_document_metadata_is_refused(){let(mut m,r,q)=receipts();assert!(verify(&m,&r,&q,None).is_ok());m["sha256"]=json!("other-document");assert!(verify(&m,&r,&q,None).is_err());}
#[test]
fn another_document_path_is_refused(){let(mut m,r,q)=receipts();assert!(verify(&m,&r,&q,None).is_ok());m["path"]=json!("other.xlsx");assert!(verify(&m,&r,&q,None).is_err());}
#[test]
fn another_sheet_metadata_is_refused(){let(mut m,r,q)=receipts();assert!(verify(&m,&r,&q,None).is_ok());m["sheets"][0]["name"]=json!("another sheet");assert!(verify(&m,&r,&q,None).is_err());}
#[test]
fn reordered_column_metadata_is_refused(){let(mut m,r,q)=receipts();assert!(verify(&m,&r,&q,None).is_ok());m["sheets"][0]["columns"].as_array_mut().unwrap().rotate_left(1);assert!(verify(&m,&r,&q,None).is_err());}
#[test]
fn shifted_values_with_same_column_names_are_refused(){let(m,mut r,q)=receipts();assert!(verify(&m,&r,&q,None).is_ok());let keys=r["rows"][1]["values"].as_object().unwrap().keys().cloned().collect::<Vec<_>>();let a=r["rows"][1]["values"][&keys[0]].clone();let b=r["rows"][1]["values"][&keys[1]].clone();assert_ne!(a,b);r["rows"][1]["values"][&keys[0]]=b;r["rows"][1]["values"][&keys[1]]=a;assert!(verify(&m,&r,&q,None).is_err());}
#[test]
fn shifted_row_position_is_refused(){let(m,mut r,q)=receipts();assert!(verify(&m,&r,&q,None).is_ok());r["rows"][0]["row"]=json!(2);assert!(verify(&m,&r,&q,None).is_err());}
#[test]
fn mismatch_with_requested_sheet_or_source_is_refused(){let(m,r,mut q)=receipts();assert!(verify(&m,&r,&q,None).is_ok());q["sheet"]=json!("another requested sheet");assert!(verify(&m,&r,&q,None).is_err());let(_,_,q)=receipts();assert!(verify(&m,&r,&q,Some("wrong-input-sha")).is_err());}
