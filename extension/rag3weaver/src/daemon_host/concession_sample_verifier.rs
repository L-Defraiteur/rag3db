//! Test-only raw receipt verification. Never normalises headers, business values, or declares product entities.
use serde_json::{json,Value};

pub(super) fn verify(meta:&Value,range:&Value,request:&Value,source_sha:Option<&str>)->Result<Value,String>{
    let text=|v:&Value,key:&str|v.get(key).and_then(Value::as_str).filter(|s|!s.is_empty()).map(str::to_string).ok_or_else(||format!("missing text {key}"));
    if meta["ok"]==false||range["ok"]==false||meta.get("error").is_some()||range.get("error").is_some(){return Err("reader returned an error".into());}
    let path=text(meta,"path")?;let sha=text(meta,"sha256")?;
    if sha.len()!=64||!sha.bytes().all(|b|b.is_ascii_hexdigit()){return Err("invalid document fingerprint".into());}
    if text(range,"sha256")?!=sha||text(range,"path")?!=path||text(request,"path")?!=path{return Err("document identity differs between request, metadata and range".into());}
    if source_sha.is_some_and(|s|s!=sha){return Err("document differs from supplied source fingerprint".into());}
    let sheets=meta["sheets"].as_array().ok_or("missing sheet metadata")?;
    let wanted=request["sheet"].as_str().map(str::to_string).or_else(||sheets.first().and_then(|s|s["name"].as_str()).map(str::to_string)).ok_or("missing requested/default sheet")?;
    if text(range,"sheet")?!=wanted{return Err("range sheet differs from requested sheet".into());}
    let selected=sheets.iter().filter(|s|s["name"]==wanted).collect::<Vec<_>>();
    if selected.len()!=1{return Err("sheet metadata absent or ambiguous".into());}let sheet=selected[0];
    let columns=sheet["columns"].as_array().ok_or("missing described columns")?;
    let names=columns.iter().map(|c|text(c,"name")).collect::<Result<Vec<_>,_>>()?;
    if names.is_empty()||names.iter().collect::<std::collections::BTreeSet<_>>().len()!=names.len(){return Err("empty or duplicate physical columns".into());}
    let header=sheet["header"].as_array().ok_or("missing declared header")?;
    if header!=&names.iter().map(|n|json!(n)).collect::<Vec<_>>(){return Err("column order differs from described header".into());}
    let start=request["start"].as_u64().unwrap_or(0);
    let limit=request["limit"].as_u64().filter(|n|*n>0).ok_or("explicit bounded range required")?;
    if range["start"].as_u64()!=Some(start){return Err("range start differs from request".into());}
    let total=sheet["rows"].as_u64().ok_or("missing sheet row count")?;
    if range["total_rows"].as_u64()!=Some(total){return Err("range row count differs from described sheet".into());}
    let rows=range["rows"].as_array().ok_or("missing raw rows")?;
    if rows.is_empty()||rows.len() as u64>limit||start+rows.len() as u64>total{return Err("range is empty or outside requested bound".into());}
    if range["remaining"].as_u64()!=Some(total-start-rows.len() as u64){return Err("range remaining count is inconsistent".into());}
    let preview=sheet["sample"].as_array().ok_or("missing described preview for value/position check")?;
    let mut verified=Vec::new();
    for (offset,row) in rows.iter().enumerate(){
        let position=start+offset as u64+1;
        if row["row"].as_u64()!=Some(position){return Err("raw row position differs from requested range".into());}
        let values=row["values"].as_object().ok_or("raw row has no named values")?;
        if values.len()!=names.len()||!names.iter().all(|n|values.contains_key(n)){return Err("raw row columns differ from described columns".into());}
        let expected=preview.get((position-1) as usize).ok_or("position is outside metadata preview; no value check claimed")?;
        if &row["values"]!=expected{return Err("raw values differ from metadata preview at source position".into());}
        verified.push(json!({"source_row":position,"ordered_values":names.iter().map(|n|values[n].clone()).collect::<Vec<_>>(),"raw_values":values}));
    }
    Ok(json!({"raw_sample":true,"path":path,"sha256":sha,"sheet":wanted,"source_fingerprint_checked":source_sha.is_some(),
        "columns":names.iter().enumerate().map(|(i,n)|json!({"zero_based_position":i,"name":n})).collect::<Vec<_>>(),
        "declared_header":header,"raw_rows":verified,"business_normalization":false,"business_header_inference":false,
        "column_order_source":"describe_document header and columns; range maps are unordered","row_values_and_positions_checked_against_described_preview":true}))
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
    assert_ne!(v["declared_header"],v["raw_rows"][0]["ordered_values"],"banner/default header and source label row must remain distinct");
}

#[test]
fn another_document_metadata_is_refused(){let(mut m,r,q)=receipts();assert!(verify(&m,&r,&q,None).is_ok());m["sha256"]=json!("0".repeat(64));assert!(verify(&m,&r,&q,None).is_err());}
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
