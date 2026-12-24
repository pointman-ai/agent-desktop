use crate::{AdapterError, DeliverySemantics, ErrorCode};
use std::fmt;

/// The site a web page belongs to: its scheme, host and port. A value meant for
/// one site is written only into a page whose own address has the same three.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageOrigin {
    scheme: &'static str,
    host: String,
    port: u16,
}

impl PageOrigin {
    /// The origin in `url`. `None` for any address that has none, such as
    /// `about:srcdoc`, `blob:` or `file:`, and for one that is not plainly
    /// written: a character that parsers disagree about is never interpreted.
    pub fn parse(url: &str) -> Option<Self> {
        let (scheme, rest) = url.split_once("://")?;
        let (scheme, default_port) = match scheme.to_ascii_lowercase().as_str() {
            "https" => ("https", 443),
            "http" => ("http", 80),
            _ => return None,
        };
        let authority = rest.split(['/', '?', '#']).next()?;
        let split = match authority.rfind(']') {
            Some(end) => authority[end..].find(':').map(|colon| end + colon),
            None => authority.find(':'),
        };
        let (host, port) = match split {
            Some(colon) => (&authority[..colon], port_number(&authority[colon + 1..])?),
            None => (authority, default_port),
        };
        is_plain_host(host).then(|| Self {
            scheme,
            host: host.to_ascii_lowercase(),
            port,
        })
    }

    /// Whether the page at `url` is on this site.
    pub fn is_of(&self, url: &str) -> bool {
        Self::parse(url).as_ref() == Some(self)
    }

    /// The refusal for a page that is on another site, or whose address could
    /// not be read. It leaves the page's address out: a path or a query can
    /// carry something private.
    pub fn refusal(&self, page: Option<&str>) -> AdapterError {
        let found = page.and_then(Self::parse).map(|origin| origin.to_string());
        let message = match &found {
            Some(found) => format!("The field's page is on {found}, not on {self}"),
            None => format!("The field's page could not be confirmed to be on {self}"),
        };
        AdapterError::new(ErrorCode::PolicyDenied, message)
            .with_details(serde_json::json!({
                "kind": "page_origin_mismatch",
                "expected_origin": self.to_string(),
                "page_origin": found,
            }))
            .with_disposition(DeliverySemantics::not_delivered())
            .with_suggestion(
                "Nothing was written. Open the expected site, take a new snapshot and use its ref.",
            )
    }
}

impl fmt::Display for PageOrigin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}://{}", self.scheme, self.host)?;
        match (self.scheme, self.port) {
            ("https", 443) | ("http", 80) => Ok(()),
            (_, port) => write!(f, ":{port}"),
        }
    }
}

fn port_number(port: &str) -> Option<u16> {
    port.bytes()
        .all(|byte| byte.is_ascii_digit())
        .then(|| port.parse().ok())?
}

/// A name, an IPv4 address or a bracketed IPv6 address, in ASCII. Browsers
/// report an international name in its `xn--` form.
fn is_plain_host(host: &str) -> bool {
    if let Some(address) = host
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
    {
        return address.parse::<std::net::Ipv6Addr>().is_ok();
    }
    !host.is_empty()
        && host
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'))
}

#[cfg(test)]
#[path = "page_origin_tests.rs"]
mod tests;
