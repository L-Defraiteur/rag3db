//! Bounded metadata XML; no DTD, external entities or resource resolution.
use std::collections::BTreeMap;
use quick_xml::{events::Event, name::ResolveResult, reader::NsReader};
use crate::archive::{Error, Result};
#[derive(Debug)]
pub(crate) struct Element { pub ns:String, pub name:String, pub attrs:BTreeMap<String,String> }
pub(crate) fn elements(bytes:&[u8]) -> Result<Vec<Element>> {
    let mut r=NsReader::from_reader(bytes);let mut buf=Vec::new();let mut out=Vec::new();let mut depth=0usize;let mut root=false;
    loop {
        let (ns,event)=r.read_resolved_event_into(&mut buf).map_err(|_|Error::Invalid)?;
        let ns=match ns {ResolveResult::Bound(n)=>String::from_utf8(n.0.to_vec()).map_err(|_|Error::Invalid)?,ResolveResult::Unbound=>String::new(),_=>return Err(Error::Invalid)};
        match event {
            Event::Start(ref e)|Event::Empty(ref e)=>{
                if depth==0 {if root{return Err(Error::Invalid);}root=true;}
                if matches!(event,Event::Start(_)){depth+=1;}
                if out.len()>=4096{return Err(Error::Limit);}
                let mut attrs=BTreeMap::new();
                for a in e.attributes(){let a=a.map_err(|_|Error::Invalid)?;attrs.insert(String::from_utf8(a.key.as_ref().to_vec()).map_err(|_|Error::Invalid)?,a.decode_and_unescape_value(r.decoder()).map_err(|_|Error::Invalid)?.into_owned());}
                out.push(Element{ns,name:String::from_utf8(e.local_name().as_ref().to_vec()).map_err(|_|Error::Invalid)?,attrs});
            }
            Event::End(_)=>{depth=depth.checked_sub(1).ok_or(Error::Invalid)?;}
            Event::DocType(_)|Event::GeneralRef(_)=>return Err(Error::Unsupported),
            Event::Text(e) if depth==0 && !e.as_ref().iter().all(u8::is_ascii_whitespace)=>return Err(Error::Invalid),
            Event::Eof=>{if depth!=0||!root{return Err(Error::Invalid);}return Ok(out);}
            _=>{}
        }
        buf.clear();
    }
}
