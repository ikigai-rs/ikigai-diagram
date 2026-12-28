//! Links (ledger #5395): a box whose name the host gives an address is a link to it, and
//! with no addresses the picture is the picture without links, byte for byte.

mod common;

use common::committed;
use ikigai_core::Topology;
use ikigai_diagram::links::Links;
use ikigai_diagram::palette::Colors;
use ikigai_diagram::state::Board;
use ikigai_diagram::{render_linked_in, render_with_state_linked_in};

fn tree(fixture: &str) -> Topology {
    Topology::from_turtle(&committed(&format!("fixtures/{fixture}.ttl")).expect("the fixture"))
        .expect("it parses")
}

fn board(name: &str) -> Board {
    Board::from_turtle(&committed(&format!("fixtures/state/{name}.ttl")).expect("the board"))
        .expect("the board parses")
}

/// The names the `<desc>` says the spaces claim, in the order it says them.
fn named_in_desc(svg: &str) -> Vec<String> {
    let doc = roxmltree::Document::parse(svg).expect("the SVG parses");
    let desc = doc
        .descendants()
        .find(|n| n.has_tag_name("desc"))
        .and_then(|n| n.text())
        .expect("a desc")
        .to_string();
    let listing = desc
        .split_once("Everything drawn, in reading order: ")
        .expect("a listing")
        .1;
    listing
        .split("; named ")
        .skip(1)
        .map(|rest| {
            rest.split([';', ' '])
                .next()
                .unwrap()
                .trim_end_matches('.')
                .to_string()
        })
        .collect()
}

/// Every link in document order (the order Tab and a screen reader meet them): its href
/// and its accessible name.
fn links_in(svg: &str) -> Vec<(String, String)> {
    let doc = roxmltree::Document::parse(svg).expect("the SVG parses");
    doc.descendants()
        .filter(|n| n.has_tag_name("a"))
        .map(|a| {
            (
                a.attribute("href").expect("an href").to_string(),
                a.attribute("aria-label").expect("a name").to_string(),
            )
        })
        .collect()
}

#[test]
fn with_no_addresses_every_golden_picture_is_unchanged_byte_for_byte() {
    for fixture in [
        "every-kind",
        "tic-tac-toe",
        "named-module",
        "dynamic",
        "swappable",
    ] {
        let svg = render_linked_in(&tree(fixture), Colors::Auto, &Links::none());
        assert!(
            Some(svg) == committed(&format!("golden/{fixture}.svg")),
            "{fixture} changed with no addresses"
        );
        let empty = Links::parse("[]").unwrap();
        assert_eq!(
            render_linked_in(&tree(fixture), Colors::Auto, &empty),
            ikigai_diagram::render(&tree(fixture))
        );
    }
    for name in ["board", "every-state"] {
        let svg = render_with_state_linked_in(
            &tree("state/governed"),
            &board(name),
            None,
            Colors::Auto,
            &Links::none(),
        );
        assert!(
            Some(svg) == committed(&format!("golden/state-{name}.svg")),
            "state-{name} changed with no addresses"
        );
    }
}

#[test]
fn a_box_with_an_address_is_a_link_named_for_what_it_opens() {
    let links = Links::from_pairs([
        ("urn:example:space:host", "https://example.org/host"),
        (
            "urn:example:level:tenant",
            "urn:iki:ui:home:resource:tenant",
        ),
    ])
    .unwrap();
    let svg = render_linked_in(&tree("every-kind"), Colors::Auto, &links);
    let found = links_in(&svg);
    assert_eq!(
        found.iter().map(|(h, _)| h.as_str()).collect::<Vec<_>>(),
        [
            "https://example.org/host",
            "urn:iki:ui:home:resource:tenant"
        ]
    );
    for (_, name) in &found {
        assert!(name.starts_with("Open urn:example:"), "{name}");
    }
    assert!(
        found[0]
            .1
            .starts_with("Open urn:example:space:host: space "),
        "{}",
        found[0].1
    );
    // The root is a group, still named by its title and described by its desc.
    let doc = roxmltree::Document::parse(&svg).unwrap();
    let root = doc.root_element();
    assert_eq!(root.attribute("role"), Some("group"));
    assert!(root.attribute("aria-labelledby").is_some());
    assert!(root.attribute("aria-describedby").is_some());
    // The drawn text is for the eye only: the link's name and the desc carry it.
    for text in doc.descendants().filter(|n| n.has_tag_name("text")) {
        assert_eq!(text.attribute("aria-hidden"), Some("true"));
    }
    // Every link has a focus ring, and the stylesheet draws it.
    for a in doc.descendants().filter(|n| n.has_tag_name("a")) {
        assert!(a
            .children()
            .any(|c| c.has_tag_name("rect") && c.attribute("class") == Some("ikd-ring")));
    }
    assert!(svg.contains(".ikd-a:focus-visible .ikd-ring{stroke:#1f2328}"));
    assert!(svg.contains(".ikd-a:focus-visible .ikd-ring{stroke:#e6edf3}"));
    // A box with no address is drawn as before: the mod space has no link.
    assert!(!found
        .iter()
        .any(|(_, n)| n.contains("urn:example:space:mod")));
}

#[test]
fn the_links_come_in_the_order_the_desc_states_the_same_boxes() {
    let named = named_in_desc(&ikigai_diagram::render(&tree("every-kind")));
    assert!(named.len() >= 5, "{named:?}");
    // A space reached twice is named twice in the desc, and is a link both times.
    let mut once = named.clone();
    once.sort();
    once.dedup();
    let links = Links::from_pairs(
        once.iter()
            .map(|n| (n.clone(), format!("https://example.org/r/{n}"))),
    )
    .unwrap();
    let svg = render_linked_in(&tree("every-kind"), Colors::Auto, &links);
    // The desc is words only, unchanged by the links.
    assert_eq!(named_in_desc(&svg), named);
    let opened: Vec<String> = links_in(&svg)
        .into_iter()
        .map(|(_, name)| {
            name.strip_prefix("Open ")
                .unwrap()
                .split(": space ")
                .next()
                .unwrap()
                .to_string()
        })
        .collect();
    assert_eq!(opened, named);
}

#[test]
fn a_refused_scheme_refuses_the_table() {
    for href in [
        "javascript:alert(1)",
        "data:text/html,<b>x</b>",
        "file:///etc/passwd",
        "/a/path",
        "java\tscript:alert(1)",
    ] {
        let json = serde_json::json!([{"name": "urn:example:space:host", "href": href}]);
        let refused = Links::parse(&json.to_string()).expect_err(href);
        assert!(refused.to_string().contains("refused"), "{refused}");
    }
}

#[test]
fn a_name_and_an_address_with_markup_in_them_are_escaped() {
    let svg_of = |links: &Links| render_linked_in(&tree("every-kind"), Colors::Light, links);
    let links = Links::from_pairs([(
        "urn:example:space:host",
        "https://example.org/a?b=1&c=\"><script>alert(1)</script>",
    )])
    .unwrap();
    let svg = svg_of(&links);
    assert!(!svg.contains("<script>"));
    assert!(svg.contains("href=\"https://example.org/a?b=1&amp;c=&quot;&gt;&lt;script&gt;"));
    let found = links_in(&svg);
    assert_eq!(
        found[0].0,
        "https://example.org/a?b=1&c=\"><script>alert(1)</script>"
    );

    // A name with markup in it: a space whose IRI holds `&` and `'`.
    let mut named = tree("named-module");
    named.id = Some(ikigai_core::Iri::parse("urn:x:a&b'c").unwrap());
    let links = Links::from_pairs([("urn:x:a&b'c", "urn:x:open")]).unwrap();
    let svg = render_linked_in(&named, Colors::Light, &links);
    assert!(
        svg.contains("aria-label=\"Open urn:x:a&amp;b&#39;c: space 1"),
        "{svg}"
    );
    assert_eq!(links_in(&svg)[0].1, "Open urn:x:a&b'c: space 1, Chain");
}

#[test]
fn a_state_picture_with_links_keeps_its_words_live_and_readable() {
    let links =
        Links::from_pairs([("urn:iki:space:demo-breaker", "https://example.org/b")]).unwrap();
    let svg = render_with_state_linked_in(
        &tree("state/governed"),
        &board("board"),
        None,
        Colors::Auto,
        &links,
    );
    let doc = roxmltree::Document::parse(&svg).unwrap();
    assert_eq!(doc.root_element().attribute("role"), Some("group"));
    let roles: Vec<&str> = doc
        .root_element()
        .children()
        .filter_map(|n| n.attribute("role"))
        .collect();
    assert_eq!(roles, ["group", "status"]);
    assert_eq!(links_in(&svg).len(), 1);
    let status = doc
        .descendants()
        .find(|n| n.attribute("role") == Some("status"))
        .unwrap();
    for text in status.descendants().filter(|n| n.has_tag_name("text")) {
        assert_eq!(
            text.attribute("aria-hidden"),
            None,
            "the words stay readable"
        );
    }
    // The status region keeps its id: links are the host's, the region is the arrangement's.
    let plain = committed("golden/state-board.svg").unwrap();
    let id = |s: &str| {
        roxmltree::Document::parse(s)
            .unwrap()
            .descendants()
            .find(|n| n.attribute("role") == Some("status"))
            .and_then(|n| n.attribute("id"))
            .map(str::to_string)
    };
    assert_eq!(id(&svg), id(&plain));
}
