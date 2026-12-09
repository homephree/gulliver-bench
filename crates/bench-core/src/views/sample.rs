//! A small view to test with: a programme with two projects, a system one of them delivers, and
//! an owner.

use bench_view::{Graph, Link, LinkKind, Node};

/// Makes a thing of a class, labelled with its id.
pub fn thing(id: &str, kind: &str) -> Node {
    Node {
        id: id.into(),
        label: id.into(),
        kind: Some(kind.into()),
        ..Default::default()
    }
}

/// Makes a link with a name.
pub fn link(from: &str, name: &str, to: &str) -> Link {
    Link {
        kind: LinkKind::Reference,
        from: from.into(),
        to: to.into(),
        label: Some(name.into()),
        from_row: false,
        mark: None,
        back: false,
    }
}

pub fn small() -> Graph {
    Graph {
        title: "small".into(),
        nodes: vec![
            thing("programme", "Programme"),
            thing("p1", "Project"),
            thing("p2", "Project"),
            thing("system", "System"),
            thing("owner", "Owner"),
        ],
        links: vec![
            link("programme", "hasProject", "p1"),
            link("programme", "hasProject", "p2"),
            link("p1", "delivers", "system"),
            link("programme", "ownedBy", "owner"),
        ],
    }
}
