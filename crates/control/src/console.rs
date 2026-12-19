//! The console (docs/control-protocol.md#console): a page the desktop's server gives at `GET /`
//! to try the methods by hand — the methods of `app.methods`, a form made from each one's
//! parameters' JSON Schema, the answer, the calls made. One file, its script and its style
//! inside, nothing loaded from elsewhere ([`crate::server`] serves it with a policy saying so).
//!
//! It holds no secret: the token comes in its address's fragment (`#<token>`), which a browser
//! never sends; the app's mark opens it so. Its texts are the app's, in its language, put in
//! at each load.

use serde_json::Value;

const PAGE: &str = include_str!("console.html");
/// Where the texts go in the page's script.
const SLOT: &str = "/*TEXTS*/{}";

/// The console's address on the server at `port`, its token in the fragment: what the app opens.
pub fn url(port: u16, token: &str) -> String {
    format!("http://127.0.0.1:{port}/#{token}")
}

/// The page, with `texts` (an object of the catalog's `console.*` texts by their last name).
pub fn page(texts: &Value) -> String {
    // Inside a script: no `</script>` nor `<!--` may come out of the texts.
    let json = texts.to_string().replace("</", "<\\/").replace("<!--", "<\\!--");
    PAGE.replacen(SLOT, &json, 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_texts_go_in_once_and_cannot_close_the_script() {
        assert_eq!(PAGE.matches(SLOT).count(), 1);
        let page = page(&json!({ "title": "</script><script>alert(1)</script><!--" }));
        assert!(!page.contains(SLOT));
        assert!(page.contains("<\\/script><script>alert(1)<\\/script><\\!--"));
        assert_eq!(page.matches("</script>").count(), 1);
    }
}
