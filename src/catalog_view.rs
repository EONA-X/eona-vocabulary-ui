//! Pure filter / search / URL-query logic for the catalog page, modelled on
//! eona-dataspace-ui's `src/catalog_view.rs`. Kept out of the Yew component
//! so a host `cargo test` covers it, the same way `dcat.rs` is covered.
#![allow(dead_code)]

use crate::dcat::DatasetKind;

pub const PARAM_SEARCH: &str = "q";
pub const PARAM_TYPE: &str = "type";
pub const PARAM_PUBLISHER: &str = "publisher";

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

#[cfg(test)]
mod tests {
    use super::*;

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
}
