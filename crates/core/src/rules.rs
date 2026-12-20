//! Native predicates for the basic phase of the bundled libSBGN Schematron.
use crate::{Issue, language};
use roxmltree::{Document, Node};
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

struct Diagnostic {
    order: usize,
    message: String,
    reports_id: bool,
}

// Keep the original assertion text and pattern order, including upstream typos.
static DIAGNOSTICS: LazyLock<HashMap<String, Diagnostic>> = LazyLock::new(|| {
    let mut rules = HashMap::new();
    for schema in [
        include_str!("../../../src/libsbgnpy/schema/sbgn_af.sch"),
        include_str!("../../../src/libsbgnpy/schema/sbgn_er.sch"),
        include_str!("../../../src/libsbgnpy/schema/sbgn_pd.sch"),
    ] {
        let doc = Document::parse(schema).expect("bundled Schematron");
        let active: HashSet<_> = doc
            .descendants()
            .filter(|n| n.attribute("id") == Some("basic"))
            .flat_map(|p| p.children().filter_map(|a| a.attribute("pattern")))
            .collect();
        for (order, a) in doc
            .descendants()
            .filter(|n| n.has_tag_name("assert"))
            .enumerate()
        {
            let id = a.attribute("id").unwrap();
            if active.contains(id) {
                rules.insert(
                    id.to_owned(),
                    Diagnostic {
                        order,
                        message: a
                            .text()
                            .unwrap_or_default()
                            .split_whitespace()
                            .collect::<Vec<_>>()
                            .join(" "),
                        reports_id: a
                            .attribute("diagnostics")
                            .unwrap_or_default()
                            .split_whitespace()
                            .any(|d| d == "id"),
                    },
                );
            }
        }
    }
    rules
});

fn class<'a>(node: Node<'a, '_>) -> &'a str {
    node.attribute("class").unwrap_or_default()
}
fn logic(c: &str) -> bool {
    matches!(c, "and" | "or" | "not")
}
fn logic_delay(c: &str) -> bool {
    logic(c) || c == "delay"
}
fn process(c: &str) -> bool {
    matches!(
        c,
        "process" | "omitted process" | "uncertain process" | "association" | "dissociation"
    )
}
fn process_or_phenotype(c: &str) -> bool {
    process(c) || c == "phenotype"
}
fn entity(c: &str) -> bool {
    matches!(
        c,
        "unspecified entity"
            | "simple chemical"
            | "macromolecule"
            | "nucleic acid feature"
            | "complex"
            | "complex multimer"
            | "macromolecule multimer"
            | "simple chemical multimer"
            | "nucleic acid feature multimer"
    )
}
fn pool(c: &str) -> bool {
    entity(c) || c == "source and sink"
}
fn epn(c: &str) -> bool {
    pool(c) || c == "perturbing agent"
}
fn tag(c: &str) -> bool {
    matches!(c, "tag" | "submap" | "terminal")
}
fn modulation(c: &str) -> bool {
    matches!(
        c,
        "modulation" | "stimulation" | "inhibition" | "necessary stimulation"
    )
}
fn influence(c: &str) -> bool {
    matches!(
        c,
        "positive influence" | "negative influence" | "unknown influence" | "necessary stimulation"
    )
}

type Index<'a, 'input> = HashMap<&'a str, Vec<Node<'a, 'input>>>;
struct Map<'a, 'input> {
    ids: Index<'a, 'input>,
    incoming: Index<'a, 'input>,
    outgoing: Index<'a, 'input>,
    compartments: bool,
    first_subunit: Option<&'a str>,
}

fn subunit(n: Node<'_, '_>) -> bool {
    n.has_tag_name("glyph")
        && n.parent_element()
            .is_some_and(|p| p.has_tag_name("glyph") && class(p) == "complex")
}

impl<'a, 'input> Map<'a, 'input> {
    fn new(nodes: &[Node<'a, 'input>], ns: Option<&str>) -> Self {
        let mut map = Self {
            ids: HashMap::new(),
            incoming: HashMap::new(),
            outgoing: HashMap::new(),
            compartments: false,
            first_subunit: None,
        };
        for &n in nodes {
            if let Some(id) = n.attribute("id") {
                map.ids.entry(id).or_default().push(n);
                if n.tag_name().namespace() == ns && subunit(n) && class(n) != "complex" {
                    map.first_subunit.get_or_insert(id);
                }
            }
            if n.tag_name().namespace() != ns {
                continue;
            }
            if n.has_tag_name("arc") {
                if let Some(id) = n.attribute("source") {
                    map.outgoing.entry(id).or_default().push(n);
                }
                if let Some(id) = n.attribute("target") {
                    map.incoming.entry(id).or_default().push(n);
                }
            }
            map.compartments |= n.has_tag_name("glyph") && class(n) == "compartment";
        }
        map
    }

    fn arc(&self, n: Node<'a, 'input>, lang: &str, mut require: impl FnMut(&str, bool)) {
        let refs = |attr: &str| {
            n.attribute(attr)
                .and_then(|id| self.ids.get(id))
                .into_iter()
                .flatten()
                .copied()
        };
        let sbgn_refs = |attr: &str| {
            refs(attr).filter(|r| r.tag_name().namespace() == n.tag_name().namespace())
        };
        let glyph = |attr: &str, pred: fn(&str) -> bool| {
            sbgn_refs(attr).any(|g| g.has_tag_name("glyph") && pred(class(g)))
        };
        let port = |attr: &str, pred: fn(&str) -> bool| {
            sbgn_refs(attr).any(|p| {
                p.has_tag_name("port") && p.parent_element().is_some_and(|g| pred(class(g)))
            })
        };
        let source = |pred| glyph("source", pred);
        let target = |pred| glyph("target", pred);
        let from = |pred| port("source", pred);
        let to = |pred| port("target", pred);
        require("00002", refs("target").next().is_some());
        let c = class(n);
        match lang {
            "activity flow" => match c {
                "logic arc" => {
                    require("af10109", source(|g| g == "biological activity"));
                    require("af10110", to(logic_delay));
                }
                "equivalence arc" => {
                    require(
                        "af10112",
                        source(|g| matches!(g, "biological activity" | "compartment")),
                    );
                    require("af10113", target(tag));
                }
                _ if influence(c) => {
                    require(
                        "af10101",
                        source(|g| matches!(g, "biological activity" | "perturbation"))
                            || from(logic_delay),
                    );
                    require(
                        "af10102",
                        target(|g| matches!(g, "biological activity" | "phenotype")),
                    );
                }
                _ => require("af10103", false),
            },
            "entity relationship" => match c {
                "assignment" => {
                    require(
                        "er10101",
                        source(|g| matches!(g, "variable value" | "implicit xor")),
                    );
                    require(
                        "er10102",
                        target(|g| {
                            matches!(
                                g,
                                "state variable" | "existence" | "location" | "implicit xor"
                            )
                        }),
                    );
                }
                "interaction" => {
                    require(
                        "er10103",
                        source(|g| {
                            matches!(
                                g,
                                "entity" | "outcome" | "unit of information" | "interaction"
                            )
                        }),
                    );
                    require(
                        "er10104",
                        target(|g| matches!(g, "entity" | "outcome" | "unit of information")),
                    );
                }
                "logic arc" => require("er10109", to(logic_delay)),
                _ if modulation(c)
                    || matches!(c, "absolute inhibition" | "absolute stimulation") =>
                {
                    require(
                        "er10106",
                        source(|g| matches!(g, "entity" | "outcome" | "perturbing agent"))
                            || from(logic_delay),
                    );
                    require(
                        "er10107",
                        to(|g| {
                            modulation(g)
                                || matches!(
                                    g,
                                    "absolute stimulation" | "assignment" | "interaction"
                                )
                        }) || target(|g| g == "phenotype"),
                    );
                }
                _ => {}
            },
            "process description" => {
                if sbgn_refs("source").any(subunit) {
                    require("pd10130", c == "modulation");
                }
                match c {
                    "consumption" => {
                        require("pd10101", source(pool));
                        require("pd10102", to(process_or_phenotype));
                    }
                    "production" => {
                        require("pd10105", from(process_or_phenotype));
                        require("pd10106", target(pool));
                    }
                    "logic arc" => {
                        require("pd10124", source(entity) || from(logic));
                        require("pd10125", to(logic));
                        require("pd10142", from(logic) || to(logic));
                    }
                    "equivalence arc" => {
                        require("pd10127", source(epn));
                        require("pd10128", target(tag));
                    }
                    _ if modulation(c) || c == "catalysis" => {
                        require(
                            "pd10109",
                            source(|g| entity(g) || g == "perturbing agent") || from(logic),
                        );
                        require("pd10110", target(process_or_phenotype));
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn glyph(&self, n: Node<'a, 'input>, lang: &str, mut require: impl FnMut(&str, bool)) {
        let ports = || {
            n.children().filter(|p| {
                p.has_tag_name("port") && p.tag_name().namespace() == n.tag_name().namespace()
            })
        };
        let port_ids: HashSet<_> = ports().filter_map(|p| p.attribute("id")).collect();
        let incoming = || {
            port_ids
                .iter()
                .filter_map(|id| self.incoming.get(id))
                .flatten()
        };
        let outgoing = || {
            port_ids
                .iter()
                .filter_map(|id| self.outgoing.get(id))
                .flatten()
        };
        let logic_inputs = || incoming().filter(|a| class(**a) == "logic arc").count();
        let top_level = n.parent_element().is_some_and(|p| p.has_tag_name("map"));
        let compartment = n.has_attribute("compartmentRef") == self.compartments;
        let c = class(n);
        match lang {
            "activity flow" => {
                require(
                    "af10104",
                    logic_delay(c)
                        || tag(c)
                        || matches!(
                            c,
                            "biological activity"
                                | "unit of information"
                                | "compartment"
                                | "perturbation"
                                | "phenotype"
                        ),
                );
                if c == "not" {
                    require("af10111", logic_inputs() == 1);
                }
                if top_level && c == "biological activity" {
                    require("af10114", compartment);
                }
            }
            "entity relationship" => {
                if c == "interaction" {
                    require(
                        "er20001",
                        n.parent_element()
                            .is_some_and(|p| p.has_tag_name("arcgroup")),
                    );
                }
                if c == "outcome" {
                    require(
                        "er10105",
                        incoming().filter(|a| class(**a) == "interaction").count() <= 1
                            && outgoing().filter(|a| class(**a) == "interaction").count() <= 1,
                    );
                }
                if c == "outcome" || logic_delay(c) {
                    require("er10108", outgoing().count() <= 1);
                }
                if matches!(c, "not" | "delay") {
                    require("er10111", logic_inputs() <= 1);
                }
            }
            "process description" => {
                let id = n.attribute("id");
                let direct_in = id
                    .and_then(|id| self.incoming.get(id))
                    .into_iter()
                    .flatten();
                let direct_out = id
                    .and_then(|id| self.outgoing.get(id))
                    .into_iter()
                    .flatten();
                if c == "source and sink" {
                    require(
                        "pd10103",
                        direct_out
                            .clone()
                            .filter(|a| class(**a) == "consumption")
                            .count()
                            <= 1,
                    );
                    require(
                        "pd10107",
                        direct_in
                            .clone()
                            .filter(|a| class(**a) == "production")
                            .count()
                            <= 1,
                    );
                }
                if c == "dissociation" {
                    require(
                        "pd10104",
                        incoming().filter(|a| class(**a) == "consumption").count() == 1,
                    );
                }
                if c == "association" {
                    require(
                        "pd10108",
                        outgoing().filter(|a| class(**a) == "production").count() == 1,
                    );
                }
                if logic(c) {
                    require("pd10111", outgoing().count() == 1);
                }
                if c == "not" {
                    require("pd10126", logic_inputs() == 1);
                }
                if top_level && epn(c) {
                    require("pd10112", compartment);
                    require(
                        "pd10131",
                        direct_in.chain(direct_out).any(|a| {
                            modulation(class(*a))
                                || matches!(
                                    class(*a),
                                    "production"
                                        | "consumption"
                                        | "catalysis"
                                        | "logic arc"
                                        | "equivalence arc"
                                )
                        }),
                    );
                }
                if process(c) {
                    require("pd10132", ports().count() == 2);
                    require(
                        "pd10133",
                        ports().take(2).filter_map(|p| p.attribute("id")).all(|id| {
                            let mut targets = HashSet::new();
                            self.outgoing
                                .get(id)
                                .into_iter()
                                .flatten()
                                .all(|a| a.attribute("target").is_some_and(|t| targets.insert(t)))
                        }),
                    );
                }
                require(
                    "pd10140",
                    !matches!(
                        c,
                        "biological activity" | "outcome" | "variable value" | "entity"
                    ),
                );
                if c == "process" {
                    // An arc between two ports of the same process counts once.
                    require(
                        "pd10141",
                        incoming()
                            .chain(outgoing())
                            .map(|a| a.id())
                            .collect::<HashSet<_>>()
                            .len()
                            >= 2,
                    );
                }
            }
            _ => {}
        }
    }
}

fn check_states(glyph: Node<'_, '_>, issues: &mut Vec<Issue>) {
    let ns = glyph.tag_name().namespace();
    let states = || {
        glyph
            .children()
            .filter(|p| p.has_tag_name("port") && p.tag_name().namespace() == ns)
            .flat_map(|p| p.children())
            .filter(|s| s.has_tag_name("state") && s.tag_name().namespace() == ns)
            .filter_map(|s| s.attribute("variable").map(|v| (s, v)))
    };
    let mut counts = HashMap::new();
    for (_, var) in states() {
        *counts.entry(var).or_insert(0) += 1;
    }
    for (s, var) in states() {
        if counts[var] > 2 {
            issues.push(Issue::error("pd10129", &DIAGNOSTICS["pd10129"].message, s));
        }
    }
}

pub fn check(doc: &Document<'_>) -> Vec<Issue> {
    let mut issues = Vec::new();
    let root = doc.root_element();
    let ns = root.tag_name().namespace();
    if !root.has_tag_name("sbgn") || !crate::sbgn_namespace(ns) {
        return issues;
    }
    for map in root
        .children()
        .filter(|n| n.has_tag_name("map") && n.tag_name().namespace() == ns)
    {
        let Some(lang) = language(map) else { continue };
        let start = issues.len();
        // Global ID assertions also see extension elements, including those
        // on the document root. Exclude only the sibling maps.
        let nodes: Vec<_> = std::iter::once(root)
            .chain(
                root.children()
                    .filter(|n| {
                        *n == map || !n.has_tag_name("map") || n.tag_name().namespace() != ns
                    })
                    .flat_map(|child| child.descendants()),
            )
            .filter(Node::is_element)
            .collect();
        let index = Map::new(&nodes, ns);
        for n in nodes {
            let mut require = |code: &str, valid: bool| {
                if valid {
                    return;
                }
                let diag = &DIAGNOSTICS[code];
                let mut issue = Issue::error(code, &diag.message, n);
                if !diag.reports_id {
                    issue.element_id = None;
                }
                if code == "pd10130" {
                    issue.element_id = index.first_subunit.map(str::to_owned);
                }
                issues.push(issue);
            };
            if let Some(id) = n.attribute("id") {
                require("00001", index.ids[id].len() == 1);
            }
            if n.tag_name().namespace() != ns {
                continue;
            }
            match n.tag_name().name() {
                "arc" => index.arc(n, lang, require),
                "glyph" => {
                    index.glyph(n, lang, require);
                    if lang == "process description" && class(n) == "and" {
                        check_states(n, &mut issues);
                    }
                }
                _ => {}
            }
        }
        issues[start..].sort_by_key(|i| DIAGNOSTICS[&i.code].order);
    }
    issues
}
