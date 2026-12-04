//! Bounded metadata XML; no DTD, external entities or resource resolution.
use crate::archive::{Error, Result};
use quick_xml::{events::Event, name::ResolveResult, reader::NsReader};
use std::collections::BTreeMap;
#[derive(Debug)]
pub(crate) struct Element {
    pub ns: String,
    pub name: String,
    pub attrs: BTreeMap<String, String>,
}
pub(crate) fn elements(bytes: &[u8]) -> Result<Vec<Element>> {
    let mut r = NsReader::from_reader(bytes);
    let mut buf = Vec::new();
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut root = false;
    loop {
        let (ns, event) = r
            .read_resolved_event_into(&mut buf)
            .map_err(|_| Error::Invalid)?;
        let ns = match ns {
            ResolveResult::Bound(n) => {
                if n.0.len() > 4096 {
                    return Err(Error::Limit);
                }
                n.0.to_owned()
            }
            ResolveResult::Unbound => String::new(),
            _ => return Err(Error::Invalid),
        };
        match event {
            Event::Start(ref e) | Event::Empty(ref e) => {
                if depth == 0 {
                    if root {
                        return Err(Error::Invalid);
                    }
                    root = true;
                }
                if matches!(event, Event::Start(_)) {
                    depth += 1;
                }
                if out.len() >= 4096 {
                    return Err(Error::Limit);
                }
                let mut attrs = BTreeMap::new();
                for a in e.attributes() {
                    let a = a.map_err(|_| Error::Invalid)?;
                    if a.value.len() > 65536 {
                        return Err(Error::Limit);
                    }
                    let value = a
                        .normalized_value(quick_xml::XmlVersion::Implicit1_0)
                        .map_err(|_| Error::Invalid)?
                        .into_owned();
                    attrs.insert(a.key.as_ref().to_owned(), value.clone());
                    let (resolved, local) = r.resolver().resolve_attribute(a.key);
                    if let ResolveResult::Bound(n) = resolved {
                        if n.0.len() > 4096 {
                            return Err(Error::Limit);
                        }
                        attrs.insert(format!("{{{}}}{}", n.0, local.as_ref()), value);
                    }
                }
                out.push(Element {
                    ns,
                    name: e.local_name().as_ref().to_owned(),
                    attrs,
                });
            }
            Event::End(_) => {
                depth = depth.checked_sub(1).ok_or(Error::Invalid)?;
            }
            Event::DocType(_) => return Err(Error::Unsupported),
            Event::GeneralRef(e) => {
                if e.resolve_char_ref().map_err(|_| Error::Invalid)?.is_none()
                    && quick_xml::escape::resolve_predefined_entity(e.as_ref()).is_none()
                {
                    return Err(Error::Unsupported);
                }
            }
            Event::Text(e)
                if depth == 0 && !e.as_ref().bytes().all(|b| b.is_ascii_whitespace()) =>
            {
                return Err(Error::Invalid)
            }
            Event::Eof => {
                if depth != 0 || !root {
                    return Err(Error::Invalid);
                }
                return Ok(out);
            }
            _ => {}
        }
        buf.clear();
    }
}
