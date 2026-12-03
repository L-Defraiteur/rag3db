//! Configured customer actions, separate from the authenticated upstream relay.
//! No key is required to read these links and no upstream request is made.
use serde::Serialize;

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub(crate) struct Links {
    pub topup: Option<String>,
    pub upgrade: Option<String>,
}
#[cfg(test)]
pub(crate) static TEST_LINKS: std::sync::Mutex<Option<Links>> = std::sync::Mutex::new(None);

// Unreachable until the route is implemented; the red witnesses must compile first.
#[allow(dead_code)]
pub(crate) fn configured() -> Links {
    #[cfg(test)]
    if let Some(links) = TEST_LINKS.lock().unwrap().as_ref() { return links.clone(); }
    from_lookup(|name| std::env::var(name).ok())
}

// Witness scaffold: valid links are not interpreted yet.
fn from_lookup(_lookup: impl Fn(&str) -> Option<String>) -> Links { Links::default() }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn absent_links_are_explicitly_absent() {
        assert_eq!(from_lookup(|_| None), Links::default());
    }
    #[test]
    fn configured_customer_actions_accept_https_and_localhost_only() {
        let links = from_lookup(|name| Some(if name == "RAG3WEAVER_TOPUP_URL" { "https://billing.example.test/pay" } else { "http://localhost:4812/info" }.into()));
        assert_eq!(links.topup.as_deref(), Some("https://billing.example.test/pay"));
        assert_eq!(links.upgrade.as_deref(), Some("http://localhost:4812/info"));
    }
    #[test]
    fn insecure_or_credential_bearing_actions_are_not_sent_to_the_page() {
        for value in ["javascript:alert(1)", "data:text/html,test", "/relative", "http://billing.example.test/pay", "http://localhost.evil.test/pay", "https://user:password@example.test/pay", "https://", ""] {
            assert_eq!(from_lookup(|_| Some(value.into())), Links::default(), "invalid action {value}");
        }
    }
}
