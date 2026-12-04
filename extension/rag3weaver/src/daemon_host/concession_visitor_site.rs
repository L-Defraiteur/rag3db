//! Scripted agent-authored view, transported only by targeted declare, never written by the judge.
pub(super) const PAGE:&str=r#"<!doctype html><html lang="fr"><meta charset="utf-8"><title>Catalogue local</title>
<style>body{font:20px sans-serif;max-width:1100px;margin:40px auto}input,button{font:inherit;margin:8px;padding:8px}article{padding:10px;border:1px solid #ccc}pre{white-space:pre-wrap}</style>
<h1>Catalogue du stock</h1><label>Votre recherche <input id="query" size="45"></label><button id="search">Chercher</button>
<label>Prix maximum <input id="price" type="number"></label><button id="filter">Filtrer</button>
<div id="results"></div><h2>Fiche</h2><pre id="card"></pre><button id="reload">Recharger la fiche</button><pre id="error"></pre>
<script>
window.audit=[];window.ui={refs:[],rows:[],card:null,phase:'ready'};
async function call(path,args){let u=path+'?'+new URLSearchParams(Object.entries(args).map(([k,v])=>[k,typeof v==='string'?v:JSON.stringify(v)]));let r=await fetch(u);let text=await r.text();audit.push({url:u,status:r.status,text});if(!r.ok)throw Error(text);return JSON.parse(text)}
function field(k,op,v){return {field:{key:k,value:[{op:op,value:v}]}}}
function show(rows){let target=document.querySelector('#results');target.replaceChildren();for(let x of rows){let d=x.data||x;let e=document.createElement('article');e.textContent=d.ref+' — '+d.version+' — '+(d.prix_ttc??'sur demande')+' € ';let b=document.createElement('button');b.textContent='Ouvrir la fiche';b.onclick=()=>openCard(d.ref);e.append(b);target.append(e)}}
async function openCard(ref){let rows=await call('/card.json',{filter:field('ref','eq',ref)});if(rows.length!==1)throw Error('Fiche absente ou ambiguë');ui.card=rows[0].data||rows[0];document.querySelector('#card').textContent=JSON.stringify(ui.card,null,2);ui.phase='card'}
function searchRows(value){if(!Array.isArray(value))throw Error('Rendu recherche JSON inattendu');let seen=new Set();for(let x of value){let d=x&&x.data||x;if(!d||typeof d.ref!=='string'||!d.ref.trim()||seen.has(d.ref))throw Error('Référence publique absente ou ambiguë');seen.add(d.ref)}return value;}
async function search(){let q=document.querySelector('#query').value;let rows=searchRows(await call('/search.json',{query:q}));ui.refs=rows.map(x=>(x.data||x).ref);ui.rows=rows;show(ui.rows);ui.phase='search'}
async function filter(){let max=Number(document.querySelector('#price').value);let rows=await call('/filter.json',{filter:field('prix_ttc','lt',max)});ui.rows=rows.filter(x=>ui.refs.includes((x.data||x).ref)).sort((a,b)=>ui.refs.indexOf((a.data||a).ref)-ui.refs.indexOf((b.data||b).ref));show(ui.rows);ui.phase='filtered'}
async function reloadCard(){ui.refreshing=true;try{await openCard(ui.card.ref);if(document.querySelector('#price').value.trim()!=='')await filter();else await search();ui.phase='card'}finally{ui.refreshing=false}}
function guarded(f){return ()=>f().catch(e=>{document.querySelector('#error').textContent=e.message;ui.phase='error'})}
document.querySelector('#search').onclick=guarded(search);document.querySelector('#filter').onclick=guarded(filter);document.querySelector('#reload').onclick=guarded(reloadCard);
</script></html>"#;

use super::*;
/// Transport/bootstrap below belongs to the test. All routes, HTML and stock came from agent tools.
pub(super) fn exercise(fixture:&mut dealer::DealerFixture,state:&Value,proof:&Path){
    let id=state["created"]["result"]["backend"].as_str().unwrap();
    let hosted=fixture.host.hosted_by_id(id).unwrap();
    // Transfer the exact idle backend instance to its existing loopback server, do not reopen/copy it.
    let backend=Arc::new(hosted.backend.write().unwrap().take().expect("created backend still open"));
    let listener=std::net::TcpListener::bind("127.0.0.1:0").unwrap();let addr=listener.local_addr().unwrap();assert_ne!(addr.port(),7991);
    let base=format!("http://{addr}");let server=tiny_http::Server::from_listener(listener,None).unwrap();let served=backend.clone();
    let worker=std::thread::spawn(move||crate::serve::serve_on(server,served,2));
    let mut owner=LocalOwner{base:base.clone(),worker:Some(worker),backend:Some(backend),proof:proof.to_path_buf(),finished:false};
    let binary=navigateur_ou_saut("visitor-local-catalogue").expect("browser required");let mut n=Navigateur::lancer(&binary);let _=n.end_the_film();n.set_capture_viewport(1920,1080);
    let film=Film::new(&proof.join("visitor-film"),"Local visitor search filter card from agent declarations");
    let entry=format!("{base}/catalogue?filter=%7B%22field%22%3A%7B%22key%22%3A%22prix_ttc%22%2C%22value%22%3A%5B%7B%22op%22%3A%22gt%22%2C%22value%22%3A0%7D%5D%7D%7D");
    n.aller(&entry,"!!document.querySelector('#search')");n.start_filming(film);n.prepare_model_capture(Path::new("ffmpeg")).unwrap();
    hold(&mut n,proof,"visitor_page_before_search",3);
    n.evaluer("document.querySelector('#query').value='Je cherche une 430d xDrive Coupe';true");n.cliquer("#search");
    n.attendre("ui.phase==='search'||ui.phase==='error'","visitor search returned");
    save(proof,"visitor-after-search.json",&n.evaluer("({ui,audit,error:document.querySelector('#error').textContent})"));
    let search_ok=n.evaluer("ui.phase==='search'")==json!(true);
    if search_ok {
        hold(&mut n,proof,"visitor_search_results",3);
        n.evaluer("document.querySelector('#price').value='12000';true");n.cliquer("#filter");
        n.attendre("ui.phase==='filtered'||ui.phase==='error'","visitor filter returned");
    }
    let filtered=n.evaluer("({ui,audit,error:document.querySelector('#error').textContent})");save(proof,"visitor-after-filter.json",&filtered);
    let filter_ok=filtered["ui"]["phase"]=="filtered"&&filtered["ui"]["rows"].as_array().is_some_and(|v|!v.is_empty());
    if filter_ok{hold(&mut n,proof,"visitor_filtered_results",3);n.cliquer("#results article button");n.attendre("ui.phase==='card'||ui.phase==='error'","visitor card returned");}
    let before=n.evaluer("({ui,audit,error:document.querySelector('#error').textContent})");save(proof,"visitor-card-before.json",&before);
    let card_ok=before["ui"]["phase"]=="card";
    if card_ok{
        hold(&mut n,proof,"visitor_card_before_mutation",3);
        let expected=&state["card_response"]["result"][0]["data"];
        assert_eq!(before["ui"]["card"]["ref"],expected["ref"]);assert!(json_price_eq(&before["ui"]["card"]["prix_ttc"],&expected["prix_ttc"]),"same decimal price already judged against independent pieces");
        let mut row=before["ui"]["card"].clone();row.as_object_mut().unwrap().retain(|k,_|!k.starts_with('_'));row["prix_ttc"]=json!(12345.0);
        let mutation=owner.backend.as_ref().unwrap().call("run_graph",json!({"mermaid":STOCK_MUTATION,"arguments":{"rows":[row]},"dry_run":false}));
        save(proof,"visitor-stock-mutation.json",&json!({"purpose":"controlled disposable stock modification by test after initial independent verdict, never agent delivery","backend_id":id,"result":mutation,"graph":STOCK_MUTATION}));
        let answer=mutation.as_ref().expect("mutation library call failed before reload");
        mutation_success(200,answer).expect("semantic write success required before reload; ResultOk alone is insufficient");
        let readback=owner.backend.as_ref().unwrap().call("fiche_vo",json!({"filter":{"field":{"key":"ref","value":[{"op":"eq","value":before["ui"]["card"]["ref"]}]}}}));
        save(proof,"visitor-stock-readback-before-reload.json",&json!({"backend_id":id,"response":readback,"purpose":"independent judge confirms actual store before visitor refresh"}));
        let stored=readback.as_ref().expect("stock readback failed");assert_eq!(stored["result"].as_array().unwrap().len(),1);
        assert_eq!(stored["result"][0]["data"]["ref"],before["ui"]["card"]["ref"]);assert!(json_price_eq(&stored["result"][0]["data"]["prix_ttc"],&json!(12345)));
        n.cliquer("#reload");n.attendre("ui.card&&ui.card.prix_ttc===12345&&!ui.refreshing||ui.phase==='error'","backend price visible after reload");
        hold(&mut n,proof,"visitor_card_after_stock_reload",3);
    }
    let after=n.evaluer("({ui,audit,error:document.querySelector('#error').textContent,storage:{local:Object.keys(localStorage),session:Object.keys(sessionStorage)},url:location.href,cookies:document.cookie})");save(proof,"visitor-after-reload.json",&after);
    let coherence=std::process::Command::new("python3").arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/banc/concession_view_coherence.py")).arg("--proof").arg(proof).arg("--output").arg(proof.join("visitor-coherence-verdict.json")).status().unwrap();
    let movie=n.end_the_film().unwrap();save(proof,"visitor-film.json",&json!({"movie":movie,"base":base,"backend_id":id,"same_backend_instance_transferred_to_existing_serve":true,"test_supplied_routes_or_html":false,"admin_token_supplied":false}));drop(n);
    owner.finish().expect("plain-text stop, join and unique backend shutdown; receipt retained even in failure");
    assert!(search_ok&&filter_ok&&card_ok,"visitor frontend failure, retained all observations and film");
    assert!(json_price_eq(&after["ui"]["card"]["prix_ttc"],&json!(12345.0)));assert_eq!(after["ui"]["card"]["ref"],before["ui"]["card"]["ref"]);
    assert!(movie.is_ok());
    assert!(coherence.success(),"view/list/filter coherence judge refused; film and closure retained");
}


fn stop_text(status:u16,text:&str)->Result<String,String>{
    if status!=200{return Err(format!("stop status {status}: {text}"));}
    if text.trim()!="arrêt"{return Err(format!("unexpected stop body: {text}"));}
    Ok(text.to_string())
}
#[test]
fn plain_stop_reply_is_text_not_task_json(){
    assert_eq!(stop_text(200,"arrêt").unwrap(),"arrêt");
    assert!(serde_json::from_str::<Value>("arrêt").is_err());
    assert!(stop_text(503,"arrêt").is_err());assert!(stop_text(200,"{\"ok\":true}").is_err());
}
struct LocalOwner{
    base:String,worker:Option<std::thread::JoinHandle<()>>,backend:Option<Arc<crate::backend::Backend>>,proof:PathBuf,finished:bool,
}
impl LocalOwner{
    fn finish(&mut self)->Result<(),String>{
        if self.finished{return Ok(());}
        self.finished=true;
        let reply=(||{
            let mut r=crate::daemon::agent_de_temoin().post(format!("{}/arret",self.base)).send("").map_err(|e|e.to_string())?;
            let status=r.status().as_u16();let text=r.body_mut().read_to_string().map_err(|e|e.to_string())?;
            let accepted=stop_text(status,&text);save(&self.proof,"visitor-stop-http.json",&json!({"status":status,"body_text":text,"accepted":accepted,"no_admin_token":true}));accepted
        })();
        let joined=if reply.is_ok(){self.worker.take().map(|w|w.join().map_err(|_|"server worker panicked".to_string())).unwrap_or(Ok(()))}else{Err("join not attempted after stop failure".into())};
        let closed=if joined.is_ok(){match self.backend.take().map(Arc::try_unwrap){Some(Ok(mut b))=>b.shutdown(),_=>Err("backend not uniquely owned after join".into())}}else{Err("shutdown not attempted before join".into())};
        save(&self.proof,"visitor-closure.json",&json!({"stop":reply,"joined":joined,"unique_backend_shutdown":closed,"during_panic":std::thread::panicking(),"same_instance_no_reopen":true}));
        reply.map(|_|()).and(joined).and(closed)
    }
}
impl Drop for LocalOwner{fn drop(&mut self){let _=self.finish();}}

// Compare exact decimal spellings of already-decoded JSON Numbers. No float epsilon,
// scaling to cents or recovery of precision lost upstream in an f64 transport.
fn json_price_eq(a:&Value,b:&Value)->bool{
    fn key(n:&serde_json::Number)->(bool,String,i64){
        let text=n.to_string();let negative=text.starts_with('-');let raw=text.trim_start_matches('-');
        let (mantissa,exponent)=raw.split_once('e').or_else(||raw.split_once('E')).map(|(m,e)|(m,e.parse::<i64>().expect("JSON Number exponent"))).unwrap_or((raw,0));
        let fraction=mantissa.split_once('.').map(|(_,f)|f.len() as i64).unwrap_or(0);
        let digits=mantissa.replace('.',"");let mut coefficient=digits.trim_start_matches('0').to_string();let mut scale=exponent-fraction;
        if coefficient.is_empty(){return (false,"0".into(),0);}
        while coefficient.ends_with('0'){coefficient.pop();scale+=1;}
        (negative,coefficient,scale)
    }
    match (a,b){(Value::Number(a),Value::Number(b))=>key(a)==key(b),_=>false}
}
#[test]
fn price_comparison_is_exact_decimal_and_never_coerces_non_numbers(){
    let positives=[(json!(11300),json!(11300.0)),(json!(10),serde_json::from_str::<Value>("1e1").unwrap()),(json!(0),json!(-0.0))];
    for (a,b) in positives{assert!(json_price_eq(&a,&b),"equal decimal values {a} and {b}");}
    let negatives=[(json!(11300),json!(11300.01)),(json!(0),Value::Null),(Value::Null,Value::Null),(json!("11300"),json!(11300)),(json!("0"),json!(0)),(json!(false),json!(0)),(json!(true),json!(1)),(json!(11300),json!(-11300)),(json!(0.1+0.2),json!(0.3)),(json!(9007199254740993u64),json!(9007199254740992.0))];
    for (a,b) in negatives{assert!(!json_price_eq(&a,&b),"must not conflate {a} with {b}");}
    let old=Path::new("/home/lucied/.cache/rag3weaver-build/banc-visitor-json-site-20261204");
    let browser:Value=serde_json::from_slice(&std::fs::read(old.join("visitor-card-before.json")).unwrap()).unwrap();
    let agent:Value=serde_json::from_slice(&std::fs::read(old.join("search-extension.json")).unwrap()).unwrap();
    assert!(json_price_eq(&browser["ui"]["card"]["prix_ttc"],&agent["card_response"]["result"][0]["data"]["prix_ttc"]));
    save(&root(),"price-control.json",&json!({"equal_cases":3,"different_or_non_numeric_cases":10,"actual_historical_receipt_compared":true,"approximation":false,"native_historical_verdict_unchanged":true}));
}

const STOCK_MUTATION:&str="%% tool: stock_mutation\n%% description: Mutate one record in the disposable test stock\n%% param: rows list! -- Controlled records in the disposable test stock\n%% result: i.report\ngraph LR\n v[\"ValueNode(type='Any',value=$rows)\"]\n i[\"IngestEntitiesNode(entity='Vehicule')\"]\n v -->|value:records| i\n";
fn mutation_success(status:u16,response:&Value)->Result<(),String>{
    if status!=200||response["valid"]==false||response["validation"]["accepted"]==false||!response["error"].is_null(){return Err(format!("mutation not admitted: {response}"));}
    if response["dry_run"]!=false||response["run"].as_str().is_none_or(str::is_empty)||response["result"]["entity"]!="Vehicule"||response["result"]["processed"].as_u64()!=Some(1){return Err(format!("one real stock write not established: {response}"));}
    Ok(())
}
#[test]
fn a_mutation_requires_semantic_success_then_real_stock_readback(){
    let historical:Value=serde_json::from_slice(&std::fs::read("/home/lucied/.cache/rag3weaver-build/banc-visitor-price-reload-20261204/visitor-stock-mutation.json").unwrap()).unwrap();
    assert!(mutation_success(200,&historical["result"]["Ok"]).is_err(),"HTTP200 with valid:false must never authorize reload");
    let good=json!({"dry_run":false,"run":"synthetic-control","result":{"entity":"Vehicule","processed":1}});
    for bad in [json!({}),json!({"valid":false}),json!({"error":"failure","result":{"entity":"Vehicule","processed":1}}),json!({"dry_run":true,"run":"x","result":{"entity":"Vehicule","processed":1}}),json!({"dry_run":false,"run":"x","result":{"entity":"Vehicule","processed":0}})]{assert!(mutation_success(200,&bad).is_err());}
    assert!(mutation_success(503,&good).is_err());assert!(mutation_success(200,&good).is_ok());
    // Native isolated test stock, not an agent delivery or a new runner. No services/models.
    let dir=tempfile::tempdir().unwrap();
    let manifest=json!({"version":1,"name":"stock-control","database":"control.rag3db","embeddings":{"model":"inert","dimensions":8},"entities":{"Vehicule":{"schema":"Vehicule.schema.json","config":{"fields":{"ref":{"type":"string","isContent":true},"prix_ttc":{"type":"double"}},"hashsafe":["ref"],"signals":[]}}},"graph_runs":{"nodes":["ValueNode","IngestEntitiesNode","SelectRecordsNode"]},"tools":{"read":{"graph":"read.mmd"}}});
    std::fs::write(dir.path().join("Vehicule.schema.json"),json!({"type":"object","properties":{"ref":{"type":"string"},"prix_ttc":{"type":"number"}}}).to_string()).unwrap();
    std::fs::write(dir.path().join("backend.json"),manifest.to_string()).unwrap();
    std::fs::write(dir.path().join("read.mmd"),"%% tool: read\n%% description: Read one record from the disposable control stock\n%% param: filter json! -- Exact control record\n%% result: s.results\ngraph LR\n s[\"SelectRecordsNode(entity='Vehicule',filter=$filter,limit=0)\"]\n").unwrap();
    let mut backend=crate::backend::PreparedBackend::load(&dir.path().join("backend.json")).unwrap().open_on_disk_with_embedder(|_|(None,None)).unwrap();
    let mut receipts=Vec::new();
    for price in [100,12345]{
        let answer=backend.call("run_graph",json!({"mermaid":STOCK_MUTATION,"arguments":{"rows":[{"ref":"CONTROL-ONLY","prix_ttc":price}]},"dry_run":false})).unwrap();
        mutation_success(200,&answer).expect("must report one real processed stock record");
        let read=backend.call("read",json!({"filter":{"field":{"key":"ref","value":[{"op":"eq","value":"CONTROL-ONLY"}]}}})).unwrap();
        assert_eq!(read["result"].as_array().unwrap().len(),1);assert!(json_price_eq(&read["result"][0]["data"]["prix_ttc"],&json!(price)));
        receipts.push(json!({"write":answer,"read":read,"expected_control_price":price}));
    }
    backend.shutdown().unwrap();
    save(&root(),"mutation-control.json",&json!({"native_control_only":true,"same_graph_as_visitor_test":true,"historical_invalid_blocked_at_http200":true,"receipts":receipts,"no_provider":true}));
}
