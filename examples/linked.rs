//! Prints the every-kind picture with every named space linked, in `scheme` (argument 1:
//! auto, light or dark): the picture the browser checks of ledger #5395 were run against.
fn main() {
    let scheme = std::env::args().nth(1).unwrap_or_else(|| "auto".into());
    let colors = ikigai_diagram::palette::Colors::parse(&scheme).expect("auto, light or dark");
    let ttl = include_str!("../tests/fixtures/every-kind.ttl");
    let tree = ikigai_core::Topology::from_turtle(ttl).expect("the fixture parses");
    let names = [
        "urn:example:corridor:game:42",
        "urn:example:space:host",
        "urn:example:space:mod",
        "urn:example:corridor:sandbox",
        "urn:example:level:tenant",
        "urn:example:peer:remote",
        "urn:example:space:live",
    ];
    let links = ikigai_diagram::links::Links::from_pairs(
        names.map(|n| (n, format!("https://example.org/r/{n}"))),
    )
    .expect("accepted");
    print!(
        "{}",
        ikigai_diagram::render_linked_in(&tree, colors, &links)
    );
}
