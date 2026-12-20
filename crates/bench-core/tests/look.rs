//! B1, looking (DESIGN.md §12): every view in the catalogue drawn as a picture, grouping by
//! package, what a selected thing says, and the rule that the page holds no list of its own.
//!
//! A picture is tested as what it is, the SVG the bench answers with: which boxes are in it, where
//! each was put, and what is inside what.

use bench_core::{Bench, Command, Error, views};
use roxmltree::{Document, Node};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const PERSON: &str = "tester";
const MODEL: &str = "model:@corner-clinic";
const SCHEMA: &str = "schema:@phase";

fn demo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/corner-clinic")
}

fn bench() -> Bench {
    Bench::open(&demo()).unwrap()
}

/// One drawn shape: what it stands for, and where it was put.
#[derive(Debug, Clone)]
struct Placed {
    id: String,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

impl Placed {
    fn holds(&self, other: &Placed) -> bool {
        other.x >= self.x
            && other.y >= self.y
            && other.x + other.width <= self.x + self.width + 0.5
            && other.y + other.height <= self.y + self.height + 0.5
    }

    fn overlaps(&self, other: &Placed) -> bool {
        self.x < other.x + other.width
            && other.x < self.x + self.width
            && self.y < other.y + other.height
            && other.y < self.y + self.height
    }
}

/// The groups in a picture whose first class is `kind`: `box`, `container` or `link`.
fn groups<'a>(picture: &'a Document, kind: &str) -> Vec<Node<'a, 'a>> {
    picture
        .root_element()
        .children()
        .filter(|child| child.has_tag_name("g"))
        .filter(|group| {
            let classes = group.attribute("class").unwrap_or_default();
            classes.split(' ').next() == Some(kind)
        })
        .collect()
}

/// The shapes of one kind in a picture (`box` or `container`), each with the rectangle drawn for
/// it.
fn shapes(svg: &str, kind: &str) -> Vec<Placed> {
    let picture = Document::parse(svg).unwrap();
    groups(&picture, kind)
        .into_iter()
        .map(|group| {
            let rectangle = group.first_element_child().unwrap();
            assert!(rectangle.has_tag_name("rect"));
            let number =
                |name: &str| -> f64 { rectangle.attribute(name).unwrap().parse().unwrap() };
            Placed {
                id: group.attribute("data-element").unwrap().to_string(),
                x: number("x"),
                y: number("y"),
                width: number("width"),
                height: number("height"),
            }
        })
        .collect()
}

/// Every link in a picture: what it is from, what it is called, and what it goes to.
fn links(svg: &str) -> Vec<(String, String, String)> {
    let picture = Document::parse(svg).unwrap();
    groups(&picture, "link")
        .into_iter()
        .map(|group| {
            let said = |name: &str| group.attribute(name).unwrap().to_string();
            (said("data-from"), said("data-name"), said("data-to"))
        })
        .collect()
}

/// The colour of the theme a box was drawn in, as its number.
fn tone(svg: &str, id: &str) -> String {
    let picture = Document::parse(svg).unwrap();
    groups(&picture, "box")
        .into_iter()
        .find(|group| group.attribute("data-element") == Some(id))
        .and_then(|group| group.attribute("data-tone"))
        .unwrap_or_else(|| panic!("no box for {id} with a tone"))
        .to_string()
}

fn short(id: &str) -> &str {
    id.rsplit(['#', '/']).next().unwrap()
}

fn view(bench: &Bench, arguments: Value) -> Value {
    bench
        .call(PERSON, Command::View, &arguments)
        .unwrap_or_else(|problem| panic!("{arguments}: {problem}"))
}

fn svg(answer: &Value) -> &str {
    answer["svg"].as_str().unwrap()
}

fn key(answer: &Value) -> Vec<&str> {
    answer["key"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["name"].as_str().unwrap())
        .collect()
}

/// What every picture must be: something in it, nothing on top of anything else, every box inside
/// the picture.
fn sound(answer: &Value) {
    let (picture, title) = (svg(answer), answer["title"].as_str().unwrap());
    assert!(
        picture.starts_with("<svg ") && picture.trim_end().ends_with("</svg>"),
        "{title} is not an SVG"
    );
    let boxes = shapes(picture, "box");
    assert!(!boxes.is_empty(), "{title} has nothing in it");
    let (width, height) = (
        answer["width"].as_f64().unwrap(),
        answer["height"].as_f64().unwrap(),
    );
    for (index, one) in boxes.iter().enumerate() {
        assert!(
            one.x >= 0.0
                && one.y >= 0.0
                && one.x + one.width <= width + 0.5
                && one.y + one.height <= height + 0.5,
            "{title}: {} is off the picture",
            one.id
        );
        for other in &boxes[index + 1..] {
            assert!(
                !one.overlaps(other),
                "{title}: {} is drawn on top of {}",
                one.id,
                other.id
            );
        }
    }
}

/// The views a target's catalogue lists, with the thing each needs to start from.
fn every_view(bench: &Bench, target: &str, focus: &str) -> Vec<(String, Value)> {
    let catalogue = bench
        .call(PERSON, Command::Views, &json!({ "target": target }))
        .unwrap();
    catalogue["views"]
        .as_array()
        .unwrap()
        .iter()
        // A view of what a query answers is of a selection only: `selecting.rs` tries it.
        .filter(|listed| listed["of_a_query"] == false)
        .map(|listed| {
            let name = listed["name"].as_str().unwrap().to_string();
            let mut arguments = json!({ "target": target, "view": name });
            if listed["focus"] == true {
                arguments["focus"] = json!(focus);
            }
            (name, view(bench, arguments))
        })
        .collect()
}

#[test]
fn every_view_of_a_model_is_drawn() {
    let bench = bench();
    let drawn = every_view(&bench, MODEL, "svc-day-surgery");
    assert_eq!(
        drawn
            .iter()
            .map(|(name, _)| name.as_str())
            .collect::<Vec<_>>(),
        [
            "text",
            "table",
            "changes",
            "flow",
            "map",
            "containment",
            "neighbourhood",
            "trace",
            "overview",
            "matrix"
        ]
    );
    for (name, answer) in &drawn {
        let words = match name.as_str() {
            "text" | "changes" => Some("words"),
            "table" => Some("tables"),
            "matrix" => Some("grid"),
            _ => None,
        };
        if let Some(kind) = words {
            assert_eq!(answer["kind"], kind);
            continue;
        }
        assert_eq!(
            (answer["kind"].as_str(), answer["view"].as_str()),
            (Some("picture"), Some(name.as_str()))
        );
        sound(answer);
    }
    let of = |name: &str| &drawn.iter().find(|(known, _)| known == name).unwrap().1;
    // The flow: every element, every link, by package.
    assert_eq!(
        (of("flow")["things"].as_u64(), of("flow")["links"].as_u64()),
        (Some(25), Some(32))
    );
    assert_eq!(
        key(of("flow")),
        [
            "Control",
            "Interest",
            "Operations",
            "Planning and Investment",
            "Policy"
        ]
    );
    // The overview: every element as a tile, and no lines.
    assert_eq!(
        (
            of("overview")["things"].as_u64(),
            of("overview")["links"].as_u64()
        ),
        (Some(25), Some(0))
    );
    // The neighbourhood of the day surgery: itself and the seven things one link away.
    let near: Vec<String> = shapes(svg(of("neighbourhood")), "box")
        .iter()
        .map(|placed| short(&placed.id).to_string())
        .collect();
    assert_eq!(near.len(), 8);
    assert!(
        near.contains(&"svc-day-surgery".to_string())
            && near.contains(&"proc-consult".to_string())
            && !near.contains(&"svc-prescriptions".to_string())
    );
    // The trace from it: only what its links lead to, and the ends it may be asked for.
    let traced: Vec<String> = shapes(svg(of("trace")), "box")
        .iter()
        .map(|placed| short(&placed.id).to_string())
        .collect();
    assert!(
        traced.contains(&"staff-reception".to_string())
            && !traced.contains(&"proc-consult".to_string()),
        "a process points at the service, so it is not downstream of it"
    );
    assert_eq!(
        of("trace")["choices"]["to"].as_array().unwrap().len(),
        traced.len() - 1
    );
}

#[test]
fn every_view_of_a_schema_is_drawn() {
    let bench = bench();
    let drawn = every_view(&bench, SCHEMA, "Service");
    assert_eq!(
        drawn
            .iter()
            .map(|(name, _)| name.as_str())
            .collect::<Vec<_>>(),
        [
            "text",
            "table",
            "changes",
            "class-map",
            "inheritance",
            "around",
            "usage",
            "overview",
            "matrix"
        ]
    );
    let pictures = drawn
        .iter()
        .filter(|(_, answer)| answer["kind"] == "picture");
    for (name, answer) in pictures {
        assert_eq!(answer["view"].as_str(), Some(name.as_str()));
        sound(answer);
    }
    let of = |name: &str| &drawn.iter().find(|(known, _)| known == name).unwrap().1;
    // The class map: every class, in its package, each package a container.
    let map = svg(of("class-map"));
    assert_eq!(shapes(map, "box").len(), 29);
    let packages: Vec<String> = shapes(map, "container")
        .iter()
        .map(|placed| placed.id.clone())
        .collect();
    assert_eq!(
        packages,
        [
            "package::Control",
            "package::Delivery",
            "package::Evidence and Research",
            "package::Interest",
            "package::Operations",
            "package::Planning and Investment",
            "package::Policy",
            "package::No package"
        ]
    );
    // Inheritance: only `extends`, and one for every class that is a kind of another.
    let kinds = links(svg(of("inheritance")));
    // PHASe is read from beside the repository as it stands, so how many classes it has, and how
    // many of them are a kind of something other than Element, is its own business.
    let of_element = |(_, _, to): &&(String, String, String)| short(to) == "Element";
    assert!(kinds.iter().filter(of_element).count() > 20);
    assert!(
        kinds.iter().all(|(_, name, _)| name.is_empty()),
        "an extends has no name of its own"
    );
    assert!(
        kinds
            .iter()
            .any(|(from, _, to)| short(from) == "Strategy" && short(to) == "Intervention"),
        "a strategy is a kind of intervention"
    );
    // Around Service: Service, and only classes one link from it.
    let around: Vec<String> = shapes(svg(of("around")), "box")
        .iter()
        .map(|placed| short(&placed.id).to_string())
        .collect();
    assert!(
        around.contains(&"Service".to_string())
            && around.contains(&"Population".to_string())
            && !around.contains(&"Risk".to_string()),
        "{around:?}"
    );
    // Usage: Corner Clinic has two services and no project.
    let usage = svg(of("usage"));
    assert!(usage.contains("«2 elements»") && usage.contains("«0 elements»"));
    // The matrix says which class refers to which.
    let matrix = of("matrix");
    let (row, column) = (
        matrix["rows"]
            .as_array()
            .unwrap()
            .iter()
            .position(|row| row == "Service")
            .unwrap(),
        matrix["columns"]
            .as_array()
            .unwrap()
            .iter()
            .position(|column| column == "Population")
            .unwrap(),
    );
    assert_eq!(matrix["cells"][row][column]["says"], "serves");
}

#[test]
fn by_package_every_thing_is_drawn_inside_its_package() {
    let bench = bench();
    let contents = bench
        .call(PERSON, Command::Contents, &json!({ "target": MODEL }))
        .unwrap();
    let flow = view(
        &bench,
        json!({ "target": MODEL, "view": "flow", "group": "package" }),
    );
    let (containers, boxes) = (shapes(svg(&flow), "container"), shapes(svg(&flow), "box"));
    assert_eq!(containers.len(), 5);
    for package in contents["packages"].as_array().unwrap() {
        let container = containers
            .iter()
            .find(|placed| placed.id == format!("package::{}", package["name"].as_str().unwrap()))
            .unwrap();
        for thing in package["things"].as_array().unwrap() {
            let placed = boxes
                .iter()
                .find(|placed| placed.id == thing["id"].as_str().unwrap())
                .unwrap_or_else(|| panic!("{} is not in the picture", thing["short"]));
            assert!(
                container.holds(placed),
                "{} is not inside {}",
                thing["short"],
                package["name"]
            );
        }
    }
    // The list on the left and the picture group the same way: the same packages, the same things
    // in each.
    assert_eq!(
        flow["groups"].as_array().unwrap().len(),
        contents["packages"].as_array().unwrap().len()
    );
    // By class, and by nothing.
    let by_class = view(
        &bench,
        json!({ "target": MODEL, "view": "flow", "group": "class" }),
    );
    assert!(
        shapes(svg(&by_class), "container")
            .iter()
            .any(|placed| placed.id == "class::Service")
    );
    assert!(key(&by_class).contains(&"Service"));
    assert!(
        shapes(
            svg(&view(
                &bench,
                json!({ "target": MODEL, "view": "flow", "group": "" })
            )),
            "container"
        )
        .is_empty()
    );
    let by_class = json!({ "target": SCHEMA, "view": "class-map", "group": "class" });
    let refused = bench.call(PERSON, Command::View, &by_class).unwrap_err();
    assert!(
        matches!(&refused, Error::Invalid(why) if why.contains("cannot be grouped by class")),
        "{refused:?}"
    );
}

#[test]
fn the_map_has_the_legends_bands_from_top_to_bottom() {
    let bench = bench();
    let map = view(&bench, json!({ "target": MODEL, "view": "map" }));
    assert_eq!(
        key(&map),
        [
            "People",
            "What they need, and what bears on it",
            "What is aimed for and proposed",
            "Services",
            "Who does the work, and how",
            "Systems"
        ]
    );
    let bands = shapes(svg(&map), "container");
    assert_eq!(
        bands
            .iter()
            .map(|band| band.id.as_str())
            .collect::<Vec<_>>(),
        [
            "band::0", "band::1", "band::2", "band::3", "band::4", "band::5"
        ]
    );
    for pair in bands.windows(2) {
        assert!(
            pair[0].y + pair[0].height <= pair[1].y,
            "{} is not above {}",
            pair[0].id,
            pair[1].id
        );
    }
    // Only what the legend places is on the map: a cost is in no band.
    let boxes = shapes(svg(&map), "box");
    assert_eq!(boxes.len(), 19);
    assert!(
        boxes
            .iter()
            .all(|placed| !short(&placed.id).starts_with("cost-"))
    );
    let people = bands.iter().find(|band| band.id == "band::0").unwrap();
    assert!(
        people.holds(
            boxes
                .iter()
                .find(|placed| short(&placed.id) == "pop-working-adults")
                .unwrap()
        )
    );
}

#[test]
fn a_project_with_no_legend_has_a_map_of_its_packages() {
    let project = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .parent()
        .unwrap()
        .join("corner-clinic-no-legend");
    let _ = std::fs::remove_dir_all(&project);
    std::fs::create_dir_all(project.join("models")).unwrap();
    for file in [
        "gulliver.yaml",
        "gulliver.lock",
        "models/operations.model.yaml",
        "models/interest.model.yaml",
        "models/control.model.yaml",
    ] {
        std::fs::copy(demo().join(file), project.join(file)).unwrap();
    }
    std::fs::write(project.join("bench.yaml"), "title: No legend\n").unwrap();
    let bench = Bench::open(&project).unwrap();
    let map = view(&bench, json!({ "target": MODEL, "view": "map" }));
    sound(&map);
    // A band for each package, and the key says them. Operations' things point at the others'
    // more than they are pointed at, so it stands first; Interest is only pointed at, and is last.
    let bands: Vec<&str> = map["key"]
        .as_array()
        .unwrap()
        .iter()
        .map(|band| band["name"].as_str().unwrap())
        .collect();
    assert_eq!(bands, ["Operations", "Control", "Interest"]);
    // Nothing is left off: every thing has a package, so every thing is in a band.
    let flow = view(&bench, json!({ "target": MODEL, "view": "flow" }));
    assert_eq!(map["things"], flow["things"]);
    // Every other view of it is still there.
    sound(&view(&bench, json!({ "target": MODEL, "view": "flow" })));
}

#[test]
fn containment_nests_by_the_link_that_is_chosen() {
    let bench = bench();
    let loose = view(&bench, json!({ "target": MODEL, "view": "containment" }));
    let offered: Vec<&str> = loose["choices"]["nest"]
        .as_array()
        .unwrap()
        .iter()
        .map(|choice| choice["value"].as_str().unwrap())
        .collect();
    assert!(
        offered.contains(&"realisedBy") && offered.contains(&"needs"),
        "{offered:?}"
    );
    let nested = view(
        &bench,
        json!({ "target": MODEL, "view": "containment", "nest": "needs" }),
    );
    sound(&nested);
    // A population holds what it needs, and the link that nests is drawn as nesting, not as a line.
    let holder = shapes(svg(&nested), "container")
        .into_iter()
        .find(|placed| short(&placed.id) == "pop-working-adults")
        .expect("the population is drawn as a container");
    let need = shapes(svg(&nested), "box")
        .into_iter()
        .find(|placed| short(&placed.id) == "need-repeat-prescription")
        .unwrap();
    assert!(holder.holds(&need));
    assert!(
        links(svg(&nested))
            .iter()
            .all(|(from, name, to)| !(name == "needs"
                && short(from) == "pop-working-adults"
                && short(to) == "need-repeat-prescription"))
    );
}

#[test]
fn a_shut_container_is_one_box_that_says_how_many_it_holds() {
    let bench = bench();
    let open = view(&bench, json!({ "target": MODEL, "view": "flow" }));
    assert!(
        open["containers"]
            .as_array()
            .unwrap()
            .contains(&json!("package::Operations"))
    );
    let shut = view(
        &bench,
        json!({ "target": MODEL, "view": "flow", "shut": ["package::Operations"] }),
    );
    sound(&shut);
    assert!(svg(&shut).contains("9 inside"));
    assert!(
        shapes(svg(&shut), "box")
            .iter()
            .any(|placed| placed.id == "package::Operations")
    );
    assert_eq!(
        shut["things"].as_u64(),
        Some(17),
        "sixteen things still drawn, and the one box that stands for nine"
    );
    assert_eq!(
        shut["groups"], open["groups"],
        "what is a grouping does not change when it is shut"
    );
}

#[test]
fn colour_by_file_says_which_file_says_each_thing() {
    let bench = bench();
    let by_file = view(
        &bench,
        json!({ "target": MODEL, "view": "flow", "colour": "file" }),
    );
    assert_eq!(
        key(&by_file),
        [
            "models/control.model.yaml",
            "models/interest.model.yaml",
            "models/operations.model.yaml",
            "models/planning-investment.model.yaml",
            "models/policy.model.yaml"
        ]
    );
    // Corner Clinic keeps one file for each package, so every package is one colour: the container
    // takes it.
    let picture = svg(&by_file);
    let tone = |id: &str| tone(picture, id);
    let boxes = shapes(picture, "box");
    let id = |name: &str| {
        boxes
            .iter()
            .find(|placed| short(&placed.id) == name)
            .unwrap()
            .id
            .clone()
    };
    assert_eq!(tone(&id("svc-day-surgery")), tone(&id("staff-gps")));
    assert_ne!(tone(&id("svc-day-surgery")), tone(&id("pop-carers")));
}

#[test]
fn the_same_ask_gives_the_same_picture() {
    let bench = bench();
    for arguments in [
        json!({ "target": MODEL, "view": "flow" }),
        json!({ "target": MODEL, "view": "map" }),
        json!({ "target": SCHEMA, "view": "class-map" }),
    ] {
        assert_eq!(
            view(&bench, arguments.clone()),
            view(&bench, arguments.clone()),
            "{arguments}"
        );
        assert_eq!(
            view(&bench, arguments.clone()),
            view(&self::bench(), arguments.clone()),
            "{arguments}: another bench on the same files"
        );
    }
}

#[test]
fn a_view_asked_for_wrongly_is_told_how() {
    let bench = bench();
    let wrong = |arguments: Value| bench.call(PERSON, Command::View, &arguments).unwrap_err();
    // Asked in a way that could never work: the error says what a view takes.
    let focus = json!({ "target": MODEL, "view": "neighbourhood" });
    let layout = json!({ "target": MODEL, "view": "flow", "layout": "sideways" });
    for (arguments, says) in [
        (focus, "starts from one element"),
        (layout, "expected one of `layered`, `mrtree`"),
        (
            json!({ "target": "corner-clinic" }),
            "`schema:@id` or `model:@id`",
        ),
        (
            json!({ "target": MODEL, "sideways": true }),
            "unknown field `sideways`",
        ),
    ] {
        let error = wrong(arguments);
        assert!(
            matches!(&error, Error::Invalid(why) if why.contains(says)),
            "{error:?}"
        );
    }
    // Asked about what is not there: the error says what is.
    let view = json!({ "target": MODEL, "view": "class-map" });
    let thing = json!({ "target": MODEL, "view": "neighbourhood", "focus": "nobody" });
    let path = json!({
        "target": MODEL,
        "view": "trace",
        "focus": "staff-gps",
        "to": "svc-day-surgery",
    });
    for (arguments, says) in [
        (view, "flow, map, containment"),
        (thing, "`nobody` is not in this view"),
        (path, "no path leads"),
        (
            json!({ "target": "model:@nowhere" }),
            "no model named `nowhere` on the library",
        ),
    ] {
        let error = wrong(arguments);
        assert!(
            matches!(&error, Error::NotFound(why) if why.contains(says)),
            "{error:?}"
        );
    }
}

#[test]
fn a_selected_element_says_what_it_is_its_properties_and_its_links() {
    let bench = bench();
    let thing = bench
        .call(
            PERSON,
            Command::Thing,
            &json!({ "target": MODEL, "id": "svc-day-surgery" }),
        )
        .unwrap();
    assert_eq!(
        (
            thing["kind"].as_str(),
            thing["name"].as_str(),
            thing["short"].as_str(),
            thing["package"].as_str()
        ),
        (
            Some("element"),
            Some("Daytime surgery"),
            Some("svc-day-surgery"),
            Some("Operations")
        )
    );
    assert_eq!(
        thing["class"],
        json!({
            "id": "https://humphries.tech/phase#Service",
            "name": "Service",
            "target": "schema:@phase",
        })
    );
    // Each property with the file that says it, and whose that file is.
    let properties: Vec<(&str, &str, &str, &str)> = thing["properties"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p["name"].as_str().unwrap(),
                p["value"].as_str().unwrap(),
                p["file"].as_str().unwrap(),
                p["where"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        properties,
        [
            (
                "name",
                "Daytime surgery",
                "models/operations.model.yaml",
                "common"
            ),
            (
                "description",
                "Weekdays, half past eight to six.",
                "models/operations.model.yaml",
                "common"
            )
        ]
    );
    let named = |links: &Value| {
        links
            .as_array()
            .unwrap()
            .iter()
            .map(|link| {
                format!(
                    "{} {}",
                    link["name"].as_str().unwrap(),
                    short(link["id"].as_str().unwrap())
                )
            })
            .collect::<Vec<_>>()
    };
    let mut out = named(&thing["out"]);
    out.sort();
    assert_eq!(
        out,
        [
            "ownedBy owner-practice-manager",
            "realisedBy sys-appointments",
            "realisedBy sys-patient-record",
            "serves pop-carers",
            "serves pop-working-adults"
        ]
    );
    assert_eq!(
        named(&thing["in"]),
        ["implements proc-book-by-phone", "implements proc-consult"]
    );
    // A link in is said by the file of the thing it comes from; each link says what is at its other
    // end.
    let need = bench
        .call(
            PERSON,
            Command::Thing,
            &json!({ "target": MODEL, "id": "An appointment outside working hours" }),
        )
        .unwrap();
    let from: Vec<(&str, &str, &str)> = need["in"]
        .as_array()
        .unwrap()
        .iter()
        .map(|link| {
            (
                link["label"].as_str().unwrap(),
                link["kind"].as_str().unwrap(),
                link["file"].as_str().unwrap(),
            )
        })
        .collect();
    assert!(
        from.contains(&(
            "Anyone registered can be seen within a week without missing work",
            "Objective",
            "models/policy.model.yaml"
        )),
        "a name is said in full, though its box cuts it short: {from:?}"
    );
    assert!(
        from.contains(&(
            "People who care for a relative",
            "Population",
            "models/interest.model.yaml"
        )),
        "{from:?}"
    );
    let by_name = json!({
        "target": MODEL,
        "id": "Anyone registered can be seen within a week without missing work",
    });
    assert_eq!(
        bench.call(PERSON, Command::Thing, &by_name).unwrap()["short"],
        "obj-seen-within-a-week"
    );
    // A thing is found by its id in full, the last part of its id, or its name; one that is not
    // there is said so.
    let by_id = bench
        .call(
            PERSON,
            Command::Thing,
            &json!({ "target": MODEL, "id": thing["id"] }),
        )
        .unwrap();
    assert_eq!(by_id, thing);
    let nobody = json!({ "target": MODEL, "id": "nobody" });
    let missing = bench.call(PERSON, Command::Thing, &nobody).unwrap_err();
    assert!(
        matches!(&missing, Error::NotFound(why) if why.contains("`contents` lists what is")),
        "{missing:?}"
    );
}

#[test]
fn a_selected_class_says_its_own_properties_and_those_it_inherits() {
    let bench = bench();
    let class = bench
        .call(
            PERSON,
            Command::Thing,
            &json!({ "target": SCHEMA, "id": "Service" }),
        )
        .unwrap();
    assert_eq!(
        (
            class["kind"].as_str(),
            class["package"].as_str(),
            class["about"].as_str(),
            class["around"].as_str()
        ),
        (
            Some("class"),
            Some("Operations"),
            Some("Something provided to a population on agreed terms."),
            Some("around")
        )
    );
    let properties = class["properties"].as_array().unwrap();
    let serves = properties.iter().find(|p| p["name"] == "serves").unwrap();
    assert_eq!(
        (
            serves["value"].as_str(),
            serves["to"]["label"].as_str(),
            serves["note"].as_str(),
            serves["from"].as_str(),
            serves["file"].as_str()
        ),
        (
            Some("Population"),
            Some("Population"),
            Some("any number"),
            None,
            Some("phase@v0.13.0:schemas/core/operations.schema.yaml")
        )
    );
    let name = properties.iter().find(|p| p["name"] == "name").unwrap();
    assert_eq!(
        (
            name["value"].as_str(),
            name["from"].as_str(),
            name["file"].as_str()
        ),
        (
            Some("string"),
            Some("Element"),
            Some("phase@v0.13.0:schemas/core/element.schema.yaml")
        )
    );
    let named = |links: &Value| {
        links
            .as_array()
            .unwrap()
            .iter()
            .map(|link| {
                format!(
                    "{} {}",
                    link["name"].as_str().unwrap(),
                    link["label"].as_str().unwrap()
                )
            })
            .collect::<Vec<_>>()
    };
    assert!(
        named(&class["out"]).contains(&"extends Element".to_string())
            && named(&class["out"]).contains(&"serves Population".to_string())
    );
    assert!(named(&class["in"]).contains(&"implements Process".to_string()));
    let element = bench
        .call(
            PERSON,
            Command::Thing,
            &json!({ "target": SCHEMA, "id": "Element" }),
        )
        .unwrap();
    assert!(named(&element["in"]).contains(&"extended by Service".to_string()));
    assert!(element["package"].is_null());
}

#[test]
fn the_page_holds_no_list_of_views_or_of_what_can_be_set() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/src");
    // The names of the views, and of the layouts and directions: words the page could only have if
    // it kept a list. (The other controls' names and values are everyday words, `links` or
    // `package`, and prove nothing by being on the page.)
    let mut names: Vec<String> = views::VIEWS
        .iter()
        .map(|view| view.name.to_string())
        .collect();
    let catalogue = bench()
        .call(PERSON, Command::Views, &json!({ "target": MODEL }))
        .unwrap();
    let views = catalogue["views"].as_array().unwrap();
    let flow = views.iter().find(|view| view["name"] == "flow").unwrap();
    let controls = flow["controls"].as_array().unwrap();
    for control in controls {
        if matches!(control["name"].as_str(), Some("layout" | "direction")) {
            let choices = control["choices"].as_array().unwrap();
            names.extend(
                choices
                    .iter()
                    .map(|choice| choice["value"].as_str().unwrap().to_string()),
            );
        }
    }
    // `text`, `table`, `changes` and `rows` are views, and everyday words of any page too
    // (`type="text"`, a query's `rows`): finding them there proves nothing. What the page acts on is the form of an answer, `words` or
    // `tables`, which the catalogue gives.
    let everyday = ["text", "table", "changes", "rows"];
    let names = names.iter().map(String::as_str);
    let names: Vec<&str> = names.filter(|name| !everyday.contains(name)).collect();
    assert!(
        names.contains(&"neighbourhood")
            && names.contains(&"rectpacking")
            && names.contains(&"DOWN")
    );
    for entry in std::fs::read_dir(&source).unwrap().flatten() {
        let text = std::fs::read_to_string(entry.path()).unwrap();
        for name in &names {
            for quote in ['"', '\'', '`'] {
                assert!(
                    !text.contains(&format!("{quote}{name}{quote}")),
                    "{} names `{name}`: which views there are and what can be set is the bench's \
                     to say (the `views` command), not the page's",
                    entry.path().display()
                );
            }
        }
    }
    // What it draws instead: the catalogue, where every control says its choices and where it
    // starts.
    let catalogue = bench()
        .call(PERSON, Command::Views, &json!({ "target": MODEL }))
        .unwrap();
    for listed in catalogue["views"].as_array().unwrap() {
        assert!(
            !listed["title"].as_str().unwrap().is_empty()
                && listed["about"].as_str().unwrap().ends_with('.')
        );
        for control in listed["controls"].as_array().unwrap() {
            assert!(
                control["tick"] == true
                    || control["asked"] == true
                    || control["choices"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|choice| choice["value"] == control["starts"]),
                "{}: {}",
                listed["name"],
                control["name"]
            );
        }
    }
}
