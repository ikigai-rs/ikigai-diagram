//! The addresses a HOST gives the picture's boxes: which name opens where.
//!
//! The diagram never guesses an address. A host that wants the boxes to open the
//! resources they stand for passes a table of `name` (a space's IRI, exactly as the
//! arrangement names it) to `href` (where a browser or an editor opens it). A box whose
//! name is in the table is drawn as an SVG `<a href>`; a box whose name is not is drawn as
//! it always was. With no table, or an empty one, the picture is byte for byte the
//! picture without links.
//!
//! The table is JSON, `[{"name": …, "href": …}]`: the shape ikigai-ui's home mapping
//! (`urn:iki:ui:home`, `[{"prefix": …, "href": …}]`) takes its addresses in, keyed on
//! `name` rather than `prefix` because a picture links a box only to the address given for
//! exactly its name, never to one derived from a prefix.
//!
//! An `href` is accepted only with the scheme `http`, `https` or `urn`; anything else
//! (`javascript:`, `data:`, `file:`, a path with no scheme, a control character anywhere)
//! is refused, and so is the whole table, so a host learns about the mistake instead of
//! getting a picture that silently lacks the link. An accepted `href` is written through
//! `ikigai_fn::html::attr`.

use std::collections::BTreeMap;

use ikigai_core::Iri;
use ikigai_fn::html::safe_href;

/// A table of names to addresses: see the [module](self).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Links(BTreeMap<String, String>);

/// Why a table of links was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused(pub String);

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Refused {}

impl Links {
    /// No links: the picture is drawn as it is without them.
    pub fn none() -> Links {
        Links::default()
    }

    /// The table as JSON: `[{"name": "urn:iki:space:demo", "href": "https://…"}]`.
    ///
    /// ```
    /// use ikigai_diagram::links::Links;
    ///
    /// let links = Links::parse(r#"[{"name": "urn:iki:space:demo", "href": "https://example.org/demo"}]"#).unwrap();
    /// assert_eq!(links.href("urn:iki:space:demo"), Some("https://example.org/demo"));
    /// assert!(Links::parse(r#"[{"name": "urn:x:y", "href": "javascript:alert(1)"}]"#).is_err());
    /// ```
    pub fn parse(json: &str) -> Result<Links, Refused> {
        let rows: Vec<BTreeMap<String, String>> = serde_json::from_str(json).map_err(|e| {
            Refused(format!(
                "not a table of links, [{{\"name\": …, \"href\": …}}]: {e}"
            ))
        })?;
        let mut pairs = Vec::with_capacity(rows.len());
        for (i, mut row) in rows.into_iter().enumerate() {
            let n = i + 1;
            let name = row
                .remove("name")
                .ok_or_else(|| Refused(format!("entry {n} has no \"name\"")))?;
            let href = row
                .remove("href")
                .ok_or_else(|| Refused(format!("entry {n} has no \"href\"")))?;
            if let Some(extra) = row.keys().next() {
                return Err(Refused(format!(
                    "entry {n} has \"{extra}\": an entry is a \"name\" and an \"href\""
                )));
            }
            pairs.push((name, href));
        }
        Links::from_pairs(pairs)
    }

    /// The table from `(name, href)` pairs. A refused scheme, or a name given twice, refuses
    /// the table.
    pub fn from_pairs<N, H>(pairs: impl IntoIterator<Item = (N, H)>) -> Result<Links, Refused>
    where
        N: Into<String>,
        H: AsRef<str>,
    {
        let mut table = BTreeMap::new();
        for (name, href) in pairs {
            let name = name.into();
            let href = href.as_ref();
            let Some(accepted) = allowed(href) else {
                return Err(Refused(format!(
                    "the address for {name} is refused: only http, https and urn addresses \
                     are linked"
                )));
            };
            if table.insert(name.clone(), accepted.to_string()).is_some() {
                return Err(Refused(format!("{name} is given more than one address")));
            }
        }
        Ok(Links(table))
    }

    /// Whether the table holds no address: the picture is then drawn without links.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The address given for exactly `name`, unescaped.
    pub fn href(&self, name: &str) -> Option<&str> {
        self.0.get(name).map(String::as_str)
    }
}

/// `href`, trimmed as a browser trims it, when its scheme is `http`, `https` or `urn`.
///
/// `http` and `https` go through `ikigai_fn::html::safe_href`, the ecosystem's link gate,
/// less the same-origin paths it also allows: a picture saved as a file has no origin to
/// resolve one against. `urn` is checked here with the same trimming and control-character
/// rule, and must name a namespace and a name in it and parse as an IRI.
fn allowed(href: &str) -> Option<&str> {
    if let Some(h) = safe_href(href) {
        return (!h.starts_with('/')).then_some(h);
    }
    let h = href.trim_matches(|c: char| c <= ' ');
    if h.chars().any(|c| c < ' ' || c == '\u{7F}') {
        return None;
    }
    // `urn:<namespace>:<rest>`, both parts present (RFC 8141), and an IRI.
    let urn = h.get(..4).is_some_and(|p| p.eq_ignore_ascii_case("urn:"))
        && h[4..]
            .split_once(':')
            .is_some_and(|(nid, nss)| !nid.is_empty() && !nss.is_empty());
    (urn && Iri::parse(h).is_ok()).then_some(h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_http_https_and_urn_are_accepted() {
        for ok in [
            "http://example.org/",
            "HTTPS://example.org/a?b=1&c=2",
            "urn:iki:space:demo",
            " URN:x:y\n",
        ] {
            assert!(allowed(ok).is_some(), "{ok:?}");
        }
        for refused in [
            "javascript:alert(1)",
            "java\tscript:alert(1)",
            "data:image/svg+xml,<svg/>",
            "file:///etc/passwd",
            "mailto:a@example.org",
            "vbscript:x",
            "/relative/path",
            "//evil.example/",
            "relative",
            "urn:x\ty",
            "urn:",
            "urn:x",
            "urn::y",
            "",
        ] {
            assert_eq!(allowed(refused), None, "{refused:?}");
        }
    }

    #[test]
    fn a_table_is_refused_whole() {
        assert!(Links::parse("{}").is_err());
        assert!(Links::parse(r#"[{"name": "urn:a:b"}]"#).is_err());
        assert!(Links::parse(r#"[{"href": "urn:a:b"}]"#).is_err());
        assert!(Links::parse(r#"[{"name": "urn:a:b", "href": "urn:a:b", "x": "y"}]"#).is_err());
        assert!(Links::parse(
            r#"[{"name": "urn:a:b", "href": "urn:a:b"}, {"name": "urn:a:b", "href": "urn:a:c"}]"#
        )
        .is_err());
        assert!(Links::parse(
            r#"[{"name": "urn:a:b", "href": "https://ok.example/"}, {"name": "urn:a:c", "href": "data:x"}]"#
        )
        .is_err());
        assert_eq!(Links::parse("[]"), Ok(Links::none()));
    }
}
