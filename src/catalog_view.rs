//! Pure filter / search / URL-query logic for the catalog page, modelled on
//! eona-dataspace-ui's `src/catalog_view.rs`. Kept out of the Yew component
//! so a host `cargo test` covers it, the same way `dcat.rs` is covered.
use crate::dcat::{CatalogDataset, CatalogModel, DatasetKind};

pub const PARAM_SEARCH: &str = "q";
pub const PARAM_TYPE: &str = "type";
pub const PARAM_PUBLISHER: &str = "publisher";

/// Publisher shown for datasets without a creator.
pub const OWN_PUBLISHER: &str = "Eona-X";

/// The asset types the catalog can filter on (`DatasetKind` minus `Other`,
/// which has no stable URL key).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum KindKey {
    Ontology,
    Shape,
    Crosswalk,
    Vocabulary,
    Codelist,
}

impl KindKey {
    pub fn from_kind(kind: &DatasetKind) -> Option<Self> {
        match kind {
            DatasetKind::Ontology => Some(Self::Ontology),
            DatasetKind::Shape => Some(Self::Shape),
            DatasetKind::Crosswalk => Some(Self::Crosswalk),
            DatasetKind::Vocabulary => Some(Self::Vocabulary),
            DatasetKind::Codelist => Some(Self::Codelist),
            DatasetKind::Other(_) => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Ontology => "ontology",
            Self::Shape => "shape",
            Self::Crosswalk => "crosswalk",
            Self::Vocabulary => "vocabulary",
            Self::Codelist => "codelist",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "ontology" => Some(Self::Ontology),
            "shape" => Some(Self::Shape),
            "crosswalk" => Some(Self::Crosswalk),
            "vocabulary" => Some(Self::Vocabulary),
            "codelist" => Some(Self::Codelist),
            _ => None,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Ontology => "Ontology",
            Self::Shape => "Shape",
            Self::Crosswalk => "Crosswalk",
            Self::Vocabulary => "Vocabulary",
            Self::Codelist => "Code list",
        }
    }
}

/// Filter state of the catalog page: free-text search plus two single-select
/// facets. Mirrors the `?q=&type=&publisher=` URL query.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CatalogQuery {
    pub search: String,
    pub kind: Option<KindKey>,
    pub publisher: Option<String>,
}

impl CatalogQuery {
    /// Build a query from URL key/value pairs. Unknown keys, unknown type
    /// values and empty values are dropped; the search text is trimmed.
    pub fn from_pairs<I, K, V>(pairs: I) -> Self
    where
        I: IntoIterator<Item = (K, V)>,
        K: AsRef<str>,
        V: AsRef<str>,
    {
        let mut q = Self::default();
        for (k, v) in pairs {
            let v = v.as_ref();
            match k.as_ref() {
                PARAM_SEARCH => q.search = v.trim().to_string(),
                PARAM_TYPE => q.kind = KindKey::parse(v),
                PARAM_PUBLISHER if !v.is_empty() => q.publisher = Some(v.to_string()),
                _ => {}
            }
        }
        q
    }

    /// Copy with the type facet set from a chip value. `None` clears it; an
    /// unknown value also leaves it unset.
    pub fn with_kind(&self, kind: Option<&str>) -> Self {
        Self { kind: kind.and_then(KindKey::parse), ..self.clone() }
    }

    /// Copy with the publisher facet set from a chip value (`None` clears it).
    pub fn with_publisher(&self, publisher: Option<&str>) -> Self {
        Self { publisher: publisher.map(str::to_string), ..self.clone() }
    }

    /// Non-empty fields as URL pairs, in the order q, type, publisher.
    pub fn to_pairs(&self) -> Vec<(&'static str, String)> {
        let mut out = Vec::new();
        if !self.search.is_empty() {
            out.push((PARAM_SEARCH, self.search.clone()));
        }
        if let Some(k) = self.kind {
            out.push((PARAM_TYPE, k.as_str().to_string()));
        }
        if let Some(p) = &self.publisher {
            out.push((PARAM_PUBLISHER, p.clone()));
        }
        out
    }
}

/// One chip of a facet row. `value` is `None` for the "All" chip.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FacetChip {
    pub label: String,
    pub value: Option<String>,
    pub active: bool,
    pub count: usize,
}

/// Chip text, e.g. "Ontology (4)".
pub fn chip_text(chip: &FacetChip) -> String {
    format!("{} ({})", chip.label, chip.count)
}

/// A facet row only helps when it can narrow something: more than the "All"
/// chip plus a single value.
pub fn facet_is_useful(chips: &[FacetChip]) -> bool {
    chips.len() > 2
}

/// What the catalog page renders for a given query.
#[derive(Debug)]
pub struct CatalogView<'a> {
    pub cards: Vec<&'a CatalogDataset>,
    pub kinds: Vec<FacetChip>,
    pub publishers: Vec<FacetChip>,
    /// Size of the unfiltered catalog.
    pub total: usize,
    /// Number of cards after search and facets.
    pub shown: usize,
}

/// "6 vocabularies" when nothing is filtered out, else "1 of 6 vocabularies".
/// Shared by the hero description and the live region.
pub fn result_summary(shown: usize, total: usize) -> String {
    if shown == total {
        format!("{total} vocabularies")
    } else {
        format!("{shown} of {total} vocabularies")
    }
}

/// The creator's name, else [`OWN_PUBLISHER`]: per `CatalogDataset::creator`,
/// an absent creator means one of Eona-X's own originals.
pub fn publisher_name(d: &CatalogDataset) -> &str {
    d.creator.as_ref().map_or(OWN_PUBLISHER, |c| c.name.as_str())
}

fn kind_key(d: &CatalogDataset) -> Option<KindKey> {
    d.kind.as_ref().and_then(KindKey::from_kind)
}

fn matches_search(d: &CatalogDataset, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    let kind_label = kind_key(d).map_or("", |k| k.label());
    [d.title.as_str(), d.description.as_deref().unwrap_or(""), d.slug.as_str(), publisher_name(d), kind_label]
        .iter()
        .any(|f| f.to_lowercase().contains(needle))
}

/// Apply `q` to the catalog: search (trimmed, case-insensitive, ORed across
/// title, description, slug, publisher and kind label), then the kind and
/// publisher facets, all ANDed. Model order is kept (`parse_catalog` already
/// sorts by lowercased title). As in eona-dataspace-ui, chip counts come from
/// the unfiltered list, so they do not change while filtering.
pub fn build_catalog_view<'a>(model: &'a CatalogModel, q: &CatalogQuery) -> CatalogView<'a> {
    let needle = q.search.trim().to_lowercase();
    let cards: Vec<&CatalogDataset> = model
        .datasets
        .iter()
        .filter(|d| matches_search(d, &needle))
        .filter(|d| q.kind.is_none_or(|k| kind_key(d) == Some(k)))
        .filter(|d| q.publisher.as_deref().is_none_or(|p| publisher_name(d) == p))
        .collect();

    let total = model.datasets.len();

    let mut kinds = vec![FacetChip { label: "All".into(), value: None, active: q.kind.is_none(), count: total }];
    let mut present: Vec<KindKey> = model.datasets.iter().filter_map(kind_key).collect();
    present.sort();
    present.dedup();
    for k in present {
        kinds.push(FacetChip {
            label: k.label().into(),
            value: Some(k.as_str().into()),
            active: q.kind == Some(k),
            count: model.datasets.iter().filter(|d| kind_key(d) == Some(k)).count(),
        });
    }

    let mut names: Vec<&str> = model.datasets.iter().filter_map(|d| d.creator.as_ref().map(|c| c.name.as_str())).collect();
    names.sort_by_key(|n| n.to_lowercase());
    names.dedup();
    if model.datasets.iter().any(|d| d.creator.is_none()) {
        names.push(OWN_PUBLISHER);
    }
    let mut publishers =
        vec![FacetChip { label: "All".into(), value: None, active: q.publisher.is_none(), count: total }];
    for n in names {
        publishers.push(FacetChip {
            label: n.into(),
            value: Some(n.into()),
            active: q.publisher.as_deref() == Some(n),
            count: model.datasets.iter().filter(|d| publisher_name(d) == n).count(),
        });
    }

    let shown = cards.len();
    CatalogView { cards, kinds, publishers, total, shown }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn result_summary_wording() {
        assert_eq!(result_summary(6, 6), "6 vocabularies");
        assert_eq!(result_summary(1, 6), "1 of 6 vocabularies");
        assert_eq!(result_summary(0, 6), "0 of 6 vocabularies");
    }

    #[test]
    fn kind_key_round_trips() {
        assert_eq!(KindKey::from_kind(&DatasetKind::Ontology), Some(KindKey::Ontology));
        assert_eq!(KindKey::Ontology.as_str(), "ontology");
        assert_eq!(KindKey::Codelist.as_str(), "codelist");
        assert_eq!(KindKey::from_kind(&DatasetKind::Other("x".into())), None);
        for k in [
            KindKey::Ontology,
            KindKey::Shape,
            KindKey::Crosswalk,
            KindKey::Vocabulary,
            KindKey::Codelist,
        ] {
            assert_eq!(KindKey::parse(k.as_str()), Some(k));
        }
        assert_eq!(KindKey::parse("bogus"), None);
        assert_eq!(KindKey::Codelist.label(), "Code list");
    }

    #[test]
    fn from_pairs_reads_and_trims() {
        let q = CatalogQuery::from_pairs([("q", " Odrl "), ("type", "shape"), ("publisher", "W3C")]);
        assert_eq!(q.search, "Odrl");
        assert_eq!(q.kind, Some(KindKey::Shape));
        assert_eq!(q.publisher.as_deref(), Some("W3C"));
    }

    #[test]
    fn from_pairs_drops_unknown_and_empty() {
        let q = CatalogQuery::from_pairs([("type", "bogus"), ("q", ""), ("ontology", "did")]);
        assert_eq!(q, CatalogQuery::default());
    }

    #[test]
    fn to_pairs_only_non_empty_in_order() {
        assert!(CatalogQuery::default().to_pairs().is_empty());
        let q = CatalogQuery {
            search: "x".into(),
            kind: Some(KindKey::Crosswalk),
            publisher: Some("CEN".into()),
        };
        assert_eq!(
            q.to_pairs(),
            vec![("q", "x".to_string()), ("type", "crosswalk".to_string()), ("publisher", "CEN".to_string())]
        );
        let only_kind = CatalogQuery { kind: Some(KindKey::Shape), ..Default::default() };
        assert_eq!(only_kind.to_pairs(), vec![("type", "shape".to_string())]);
    }

    #[test]
    fn pairs_round_trip() {
        let q = CatalogQuery {
            search: "odrl policy".into(),
            kind: Some(KindKey::Ontology),
            publisher: Some("DATEX II".into()),
        };
        assert_eq!(CatalogQuery::from_pairs(q.to_pairs()), q);
    }

    use crate::dcat::{parse_catalog, CatalogDataset, CatalogModel, Creator};

    fn ds(slug: &str, title: &str, desc: &str, kind: DatasetKind, creator: Option<&str>) -> CatalogDataset {
        CatalogDataset {
            slug: slug.into(),
            title: title.into(),
            description: Some(desc.into()),
            landing_page: None,
            conforms_to: None,
            version: None,
            thumbnail: None,
            creator: creator.map(|n| Creator { name: n.into() }),
            kind: Some(kind),
            distributions: Vec::new(),
        }
    }

    fn fixture() -> CatalogModel {
        parse_catalog(&serde_json::from_str(include_str!("../sample-data/docs/catalog.jsonld")).unwrap())
    }

    fn slugs(v: &CatalogView) -> Vec<String> {
        v.cards.iter().map(|d| d.slug.clone()).collect()
    }

    fn chips(c: &[FacetChip]) -> Vec<(String, Option<String>, bool, usize)> {
        c.iter().map(|c| (c.label.clone(), c.value.clone(), c.active, c.count)).collect()
    }

    fn chip(label: &str, value: Option<&str>, active: bool, count: usize) -> (String, Option<String>, bool, usize) {
        (label.into(), value.map(String::from), active, count)
    }

    #[test]
    fn default_query_shows_everything_in_model_order() {
        let m = fixture();
        let v = build_catalog_view(&m, &CatalogQuery::default());
        assert_eq!((v.total, v.shown), (6, 6));
        let expected: Vec<String> = m.datasets.iter().map(|d| d.slug.clone()).collect();
        assert_eq!(slugs(&v), expected);
    }

    #[test]
    fn kind_chips_on_fixture() {
        let m = fixture();
        let v = build_catalog_view(&m, &CatalogQuery::default());
        assert_eq!(
            chips(&v.kinds),
            vec![
                chip("All", None, true, 6),
                chip("Ontology", Some("ontology"), false, 4),
                chip("Shape", Some("shape"), false, 1),
                chip("Crosswalk", Some("crosswalk"), false, 1),
            ]
        );
    }

    #[test]
    fn kind_chips_skip_absent_kinds_and_other() {
        let m = CatalogModel {
            datasets: vec![
                ds("a", "A", "", DatasetKind::Codelist, None),
                ds("b", "B", "", DatasetKind::Other("x".into()), None),
                ds("c", "C", "", DatasetKind::Ontology, None),
            ],
            ..Default::default()
        };
        let v = build_catalog_view(&m, &CatalogQuery::default());
        assert_eq!(
            chips(&v.kinds),
            vec![
                chip("All", None, true, 3),
                chip("Ontology", Some("ontology"), false, 1),
                chip("Code list", Some("codelist"), false, 1),
            ]
        );
        assert_eq!(v.shown, 3);
    }

    #[test]
    fn publisher_chips_on_fixture() {
        let m = fixture();
        let v = build_catalog_view(&m, &CatalogQuery::default());
        assert_eq!(
            chips(&v.publishers),
            vec![
                chip("All", None, true, 6),
                chip("CEN", Some("CEN"), false, 1),
                chip("DATEX II", Some("DATEX II"), false, 1),
                chip("NAPCORE", Some("NAPCORE"), false, 1),
                chip("W3C", Some("W3C"), false, 1),
                chip("Eona-X", Some(OWN_PUBLISHER), false, 2),
            ]
        );
        assert_eq!(OWN_PUBLISHER, "Eona-X");
    }

    #[test]
    fn publisher_names_sort_case_insensitively() {
        let m = CatalogModel {
            datasets: vec![
                ds("a", "A", "", DatasetKind::Ontology, Some("beta")),
                ds("b", "B", "", DatasetKind::Ontology, Some("Alpha")),
                ds("c", "C", "", DatasetKind::Ontology, Some("Zed")),
            ],
            ..Default::default()
        };
        let v = build_catalog_view(&m, &CatalogQuery::default());
        let labels: Vec<&str> = v.publishers.iter().map(|c| c.label.as_str()).collect();
        assert_eq!(labels, vec!["All", "Alpha", "beta", "Zed"]);
    }

    #[test]
    fn publisher_name_falls_back_to_own() {
        let a = ds("a", "A", "", DatasetKind::Ontology, Some("W3C"));
        let b = ds("b", "B", "", DatasetKind::Ontology, None);
        assert_eq!(publisher_name(&a), "W3C");
        assert_eq!(publisher_name(&b), OWN_PUBLISHER);
    }

    #[test]
    fn search_is_case_insensitive_and_trimmed() {
        let m = fixture();
        let q = |s: &str| CatalogQuery { search: s.into(), ..Default::default() };
        let v = build_catalog_view(&m, &q("  DaTeX "));
        assert_eq!(slugs(&v), vec!["datex-ii", "crosswalk-netex-datex"]);
        assert_eq!((v.total, v.shown), (6, 2));
        assert_eq!(slugs(&build_catalog_view(&m, &q("SHACL"))), vec!["mobilitydcat-ap-shacl-ranges"]);
        let none = build_catalog_view(&m, &q("zzz"));
        assert_eq!(none.shown, 0);
        assert!(none.cards.is_empty());
        assert_eq!(build_catalog_view(&m, &q("   ")).shown, 6);
    }

    #[test]
    fn search_covers_description_publisher_and_kind_label() {
        let m = fixture();
        let q = |s: &str| CatalogQuery { search: s.into(), ..Default::default() };
        // description only
        assert_eq!(slugs(&build_catalog_view(&m, &q("Transmodel-based"))), vec!["netex"]);
        // publisher name only 
        let w3c = build_catalog_view(&m, &q("napcore"));
        assert_eq!(slugs(&w3c), vec!["mobilitydcat-ap-shacl-ranges"]);
        // kind label only
        assert_eq!(slugs(&build_catalog_view(&m, &q("crosswalk"))), vec!["crosswalk-netex-datex"]);
        // slug only
        assert_eq!(slugs(&build_catalog_view(&m, &q("eonax-odrl-profile"))), vec!["eonax-odrl-profile"]);
    }

    #[test]
    fn facets_and_together_with_unfiltered_counts() {
        let m = fixture();
        let q = CatalogQuery {
            kind: Some(KindKey::Ontology),
            publisher: Some("W3C".into()),
            ..Default::default()
        };
        let v = build_catalog_view(&m, &q);
        assert_eq!(slugs(&v), vec!["did"]);
        assert_eq!((v.total, v.shown), (6, 1));
        assert_eq!(
            chips(&v.kinds),
            vec![
                chip("All", None, false, 6),
                chip("Ontology", Some("ontology"), true, 4),
                chip("Shape", Some("shape"), false, 1),
                chip("Crosswalk", Some("crosswalk"), false, 1),
            ]
        );
        let pubs = chips(&v.publishers);
        assert_eq!(pubs.len(), 6);
        assert_eq!(pubs[0], chip("All", None, false, 6));
        assert_eq!(pubs[4], chip("W3C", Some("W3C"), true, 1));
        assert_eq!(pubs.iter().filter(|c| c.2).count(), 1);
    }

    #[test]
    fn unknown_publisher_shows_nothing_and_activates_no_chip() {
        let m = fixture();
        let q = CatalogQuery { publisher: Some("Nobody".into()), ..Default::default() };
        let v = build_catalog_view(&m, &q);
        assert_eq!((v.total, v.shown), (6, 0));
        assert!(v.cards.is_empty());
        assert_eq!(v.publishers.len(), 6);
        assert!(v.publishers.iter().all(|c| !c.active));
        assert_eq!(v.kinds.len(), 4);
        assert!(v.kinds[0].active);
    }

    #[test]
    fn own_publisher_filter_selects_datasets_without_creator() {
        let m = fixture();
        let q = CatalogQuery { publisher: Some(OWN_PUBLISHER.into()), ..Default::default() };
        assert_eq!(slugs(&build_catalog_view(&m, &q)), vec!["eonax-odrl-profile", "crosswalk-netex-datex"]);
    }

    fn mk_chip(label: &str, count: usize) -> FacetChip {
        FacetChip { label: label.into(), value: Some(label.to_lowercase()), active: false, count }
    }

    #[test]
    fn chip_text_appends_count() {
        assert_eq!(chip_text(&mk_chip("Ontology", 4)), "Ontology (4)");
        let all = FacetChip { label: "All".into(), value: None, active: true, count: 6 };
        assert_eq!(chip_text(&all), "All (6)");
    }

    #[test]
    fn with_kind_updates_and_keeps_search() {
        let q = CatalogQuery { search: "datex".into(), ..Default::default() };
        let q2 = q.with_kind(Some("shape"));
        assert_eq!(q2.kind, Some(KindKey::Shape));
        assert_eq!(q2.search, "datex");
        assert_eq!(q2.with_kind(None).kind, None);
        assert_eq!(q.with_kind(Some("bogus")).kind, None);
        assert_eq!(q2.with_kind(Some("bogus")).kind, None);
    }

    #[test]
    fn with_publisher_updates_and_clears() {
        let q = CatalogQuery { search: "x".into(), kind: Some(KindKey::Ontology), publisher: None };
        let q2 = q.with_publisher(Some("W3C"));
        assert_eq!(q2.publisher.as_deref(), Some("W3C"));
        assert_eq!(q2.search, "x");
        assert_eq!(q2.kind, Some(KindKey::Ontology));
        let q3 = q2.with_publisher(None);
        assert_eq!(q3.publisher, None);
        assert_eq!(q3.search, "x");
    }

    #[test]
    fn facet_is_useful_needs_more_than_two_chips() {
        let all = mk_chip("All", 6);
        assert!(!facet_is_useful(&[]));
        assert!(!facet_is_useful(&[all.clone()]));
        assert!(!facet_is_useful(&[all.clone(), mk_chip("W3C", 6)]));
        assert!(facet_is_useful(&[all, mk_chip("W3C", 3), mk_chip("CEN", 3)]));
    }
}
