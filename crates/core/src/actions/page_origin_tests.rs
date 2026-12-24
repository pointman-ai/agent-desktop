use super::*;

fn origin(url: &str) -> PageOrigin {
    PageOrigin::parse(url).unwrap_or_else(|| panic!("{url} has an origin"))
}

#[test]
fn a_page_is_on_the_site_when_scheme_host_and_port_match() {
    let shop = origin("https://shop.example");
    for page in [
        "https://shop.example",
        "https://shop.example/login?next=/cart#top",
        "https://SHOP.example:443/",
        "HTTPS://shop.example?x=https://evil.example",
    ] {
        assert!(shop.is_of(page), "{page}");
    }
    for page in [
        "http://shop.example/",
        "https://shop.example:8443/",
        "https://www.shop.example/",
        "https://shop.example.evil.example/",
        "https://evil.example/shop.example",
        "https://evil.example/?https://shop.example",
    ] {
        assert!(!shop.is_of(page), "{page}");
    }
    assert!(origin("http://[::1]:8799").is_of("http://[::1]:8799/index.html"));
    assert!(!origin("http://[::1]:8799").is_of("http://[::1]/"));
}

#[test]
fn an_address_without_a_plain_origin_has_none() {
    for url in [
        "",
        "shop.example",
        "about:blank",
        "about:srcdoc",
        "file:///shop.example",
        "data:text/html,https://shop.example",
        "blob:https://shop.example/1",
        "https://",
        "https://shop.example:/",
        "https://shop.example:99999/",
        "https://shop.example:+443/",
        "https://shop%2eexample/",
        "https://shöp.example/",
        "https://shop.example /",
        "https://[::1/",
        "https://[::1]x:1/",
    ] {
        assert_eq!(PageOrigin::parse(url), None, "{url}");
    }
    for before in ["shop.example", "user:1", "evil.example\\"] {
        let url = format!("https://{before}{}evil.example/", '@');
        assert_eq!(PageOrigin::parse(&url), None, "{url}");
    }
}

#[test]
fn a_refusal_says_nothing_was_written_and_keeps_the_path_out() {
    let shop = origin("https://shop.example");
    let error = shop.refusal(Some("https://evil.example:8443/reset?token=private"));
    assert_eq!(error.code, ErrorCode::PolicyDenied);
    let shown = serde_json::to_string(&error.details).unwrap() + &error.message;
    assert!(shown.contains("https://evil.example:8443") && !shown.contains("private"));
    assert_eq!(error.disposition, DeliverySemantics::not_delivered());
    assert!(
        shop.refusal(Some("about:srcdoc"))
            .message
            .contains("could not be confirmed")
    );
}
