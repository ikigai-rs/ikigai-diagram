//! Golden files: the same tree renders byte-identical SVG, and that SVG is the one
//! committed under `tests/golden/`.
//!
//! Two layers, each pinned:
//!
//! 1. **The fixtures are real.** `tests/fixtures/*.ttl` must be exactly what core's
//!    `Topology::to_turtle` writes for the trees in `common` — the every-kind tree
//!    from core's builders, the tic-tac-toe tree from a kernel over real spaces —
//!    and must parse back to the same tree. A fixture cannot drift into a graph
//!    core would never write.
//! 2. **The pictures are stable.** Parsing each fixture and rendering it gives the
//!    committed `tests/golden/*.svg` byte for byte.
//!
//! On a mismatch the actual output is written beside the build
//! (`CARGO_TARGET_TMPDIR/golden-actual/`) and the failure names the copy command.
//! An intended change is blessed by running it and committing the result; there is
//! no environment switch that rewrites goldens from inside a test.

mod common;

use common::{committed, every_kind, named_module_kernel, tic_tac_toe_kernel};
use ikigai_core::Topology;

/// Compare `actual` with the committed `tests/{relative}`, writing the actual out
/// when they differ.
fn matches(relative: &str, actual: &str) {
    if committed(relative).as_deref() == Some(actual) {
        return;
    }
    let out = format!("{}/golden-actual/{relative}", env!("CARGO_TARGET_TMPDIR"));
    let dir = std::path::Path::new(&out).parent().expect("a parent");
    std::fs::create_dir_all(dir).expect("create the actual-output dir");
    std::fs::write(&out, actual).expect("write the actual output");
    panic!(
        "tests/{relative} differs from what the code produces (or is missing).\n\
         If the change is intended:  cp {out} tests/{relative}"
    );
}

#[test]
fn the_every_kind_fixture_is_what_core_writes_for_it() {
    let tree = every_kind();
    matches("fixtures/every-kind.ttl", &tree.to_turtle());
    let text = committed("fixtures/every-kind.ttl").expect("the fixture");
    assert_eq!(Topology::from_turtle(&text).expect("it parses"), tree);
}

#[test]
fn the_tic_tac_toe_fixture_is_a_real_kernels_topology() {
    let tree = tic_tac_toe_kernel().topology();
    matches("fixtures/tic-tac-toe.ttl", &tree.to_turtle());
    let text = committed("fixtures/tic-tac-toe.ttl").expect("the fixture");
    assert_eq!(Topology::from_turtle(&text).expect("it parses"), tree);
}

#[test]
fn the_every_kind_picture_is_stable() {
    let text = committed("fixtures/every-kind.ttl").expect("the fixture");
    let tree = Topology::from_turtle(&text).expect("it parses");
    let svg = ikigai_diagram::render(&tree);
    assert_eq!(svg, ikigai_diagram::render(&tree), "deterministic");
    matches("golden/every-kind.svg", &svg);
}

#[test]
fn the_tic_tac_toe_picture_is_stable() {
    let text = committed("fixtures/tic-tac-toe.ttl").expect("the fixture");
    let tree = Topology::from_turtle(&text).expect("it parses");
    let svg = ikigai_diagram::render(&tree);
    assert_eq!(svg, ikigai_diagram::render(&tree), "deterministic");
    matches("golden/tic-tac-toe.svg", &svg);
}

#[test]
fn the_named_module_fixture_is_a_real_kernels_topology() {
    let tree = named_module_kernel().topology();
    matches("fixtures/named-module.ttl", &tree.to_turtle());
    let text = committed("fixtures/named-module.ttl").expect("the fixture");
    assert_eq!(Topology::from_turtle(&text).expect("it parses"), tree);
}

#[test]
fn the_named_module_picture_is_stable() {
    let text = committed("fixtures/named-module.ttl").expect("the fixture");
    let tree = Topology::from_turtle(&text).expect("it parses");
    let svg = ikigai_diagram::render(&tree);
    assert_eq!(svg, ikigai_diagram::render(&tree), "deterministic");
    matches("golden/named-module.svg", &svg);
}

#[test]
fn dynamic_space_has_its_own_label_declaration_and_inner_tree() {
    let svg = ikigai_diagram::render(&common::dynamic_space());
    assert!(
        svg.contains(">Dynamic space</tspan>"),
        "dynamic header: {svg}"
    );
    assert!(svg.contains("urn:example:declaration:live"));
    assert!(svg.contains("ikd-k-dynamic"));
    assert!(svg.contains("1 dynamic space"));
    assert!(svg.contains("outermost space is a dynamic space"));
    assert!(!svg.contains("Unknown kind"));
    assert!(svg.contains(">Fallback</tspan>"));
    assert!(svg.contains(">Mount</tspan>"));
    assert!(svg.contains("live-hello"));
}

#[test]
fn the_dynamic_fixture_is_what_core_writes_for_it() {
    let tree = common::dynamic_space();
    matches("fixtures/dynamic.ttl", &tree.to_turtle());
    let text = committed("fixtures/dynamic.ttl").expect("the fixture");
    assert_eq!(Topology::from_turtle(&text).expect("it parses"), tree);
}

#[test]
fn the_dynamic_picture_is_stable() {
    let text = committed("fixtures/dynamic.ttl").expect("the fixture");
    let tree = Topology::from_turtle(&text).expect("it parses");
    let svg = ikigai_diagram::render(&tree);
    assert_eq!(svg, ikigai_diagram::render(&tree), "deterministic");
    matches("golden/dynamic.svg", &svg);
}

#[test]
fn xml_edge_cases_are_a_stable_picture() {
    use ikigai_core::{Door, MatchKind, SpaceKind};
    let tree = Topology::new(SpaceKind::EndpointSpace {
        doors: vec![
            Door::new("<&\"']]>", MatchKind::Exact, "café 日本 😀"),
            Door::new(
                "controls:\0\t\n\r\u{1f}\u{7f}\u{85}",
                MatchKind::Prefix,
                "controls",
            ),
            Door::new(
                "noncharacters:\u{fffe}\u{ffff}",
                MatchKind::Custom,
                "replaced",
            ),
            Door::new(
                "long".repeat(300),
                MatchKind::Template,
                "endpoint".repeat(80),
            ),
        ],
    });
    let svg = ikigai_diagram::render(&tree);
    assert_eq!(svg, ikigai_diagram::render(&tree));
    matches("golden/xml-edge-cases.svg", &svg);
}

#[test]
fn the_swappable_fixture_is_a_real_kernels_topology() {
    let tree = common::swappable_space();
    matches("fixtures/swappable.ttl", &tree.to_turtle());
    let text = committed("fixtures/swappable.ttl").expect("the fixture");
    assert_eq!(Topology::from_turtle(&text).expect("it parses"), tree);
}

#[test]
fn the_swappable_picture_is_stable() {
    let text = committed("fixtures/swappable.ttl").expect("the fixture");
    let tree = Topology::from_turtle(&text).expect("it parses");
    let svg = ikigai_diagram::render(&tree);
    assert_eq!(svg, ikigai_diagram::render(&tree), "deterministic");
    matches("golden/swappable.svg", &svg);
}
