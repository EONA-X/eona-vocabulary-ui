//! Small fetch / URL-query-sync helpers shared by every page — both
//! `pages::ontologies` and `pages::crosswalk` fetch static `/docs/*.json`
//! manifests and documents the same way, and both deep-link their current
//! selection into the URL the same way. `pages::catalog` keeps its search and
//! facet filters in the query too (`query_pairs` / `replace_query`).
#![allow(dead_code)]

use serde::Deserialize;
use wasm_bindgen::JsValue;
use web_sys::{window, UrlSearchParams};

use crate::catalog_view::{PARAM_PUBLISHER, PARAM_SEARCH, PARAM_TYPE};

/// Fetch a static file as plain text — robust regardless of the
/// content-type nginx serves it with (`.jsonld` has no default MIME
/// mapping). The raw text itself matters (not just its parsed shape) to
/// `pages::crosswalk`, which hands the alignment document's raw JSON-LD to
/// `eona_crosswalk_transform::build_mapping` (it wants the reified-SKOS
/// document text, not the `OntologyModel` `parse_ontology` builds from it).
pub async fn fetch_text(url: &str) -> Result<String, String> {
    let resp = gloo_net::http::Request::get(url).send().await.map_err(|e| e.to_string())?;
    if !resp.ok() {
        return Err(format!("HTTP {}", resp.status()));
    }
    resp.text().await.map_err(|e| e.to_string())
}

/// [`fetch_text`] + `serde_json`-parse, mirroring the Vue source's
/// `fetchJson` helper.
pub async fn fetch_json<T: for<'de> Deserialize<'de>>(url: &str) -> Result<T, String> {
    let text = fetch_text(url).await?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

/// Read a query parameter from `window.location.search`.
pub fn query_param(name: &str) -> Option<String> {
    let search = window()?.location().search().ok()?;
    UrlSearchParams::new_with_str(&search).ok()?.get(name)
}

/// Reflect the selected slug into `?<param>=<slug>` via
/// `history.replaceState` (no navigation/reload) so the view stays
/// deep-linkable/shareable — mirrors the Vue source's
/// `router.replace({ query: { ...route.query, [param]: slug } })`, only
/// touching the URL when the query param doesn't already name this slug.
pub fn sync_url_slug(param: &str, slug: &str) {
    if query_param(param).as_deref() == Some(slug) {
        return;
    }
    let Some(win) = window() else { return };
    let loc = win.location();
    let Ok(search) = loc.search() else { return };
    let Ok(params) = UrlSearchParams::new_with_str(&search) else { return };
    params.set(param, slug);
    let Ok(pathname) = loc.pathname() else { return };
    let hash = loc.hash().unwrap_or_default();
    let query = String::from(params.to_string());
    let new_url = format!("{pathname}?{query}{hash}");
    if let Ok(history) = win.history() {
        let _ = history.replace_state_with_url(&JsValue::NULL, "", Some(&new_url));
    }
}

/// The catalog's filter params currently in the URL, as key/value pairs.
/// `UrlSearchParams` has no iterator without extra web-sys features, so the
/// three known names are read with `get`.
pub fn query_pairs() -> Vec<(String, String)> {
    [PARAM_SEARCH, PARAM_TYPE, PARAM_PUBLISHER]
        .into_iter()
        .filter_map(|k| query_param(k).map(|v| (k.to_string(), v)))
        .collect()
}

/// Replace the catalog's params (`q`, `type`, `publisher`) in the URL with
/// `pairs` via `history.replaceState`, leaving any other param and the hash
/// alone. Like [`sync_url_slug`], it never navigates.
pub fn replace_query(pairs: &[(&str, String)]) {
    let Some(win) = window() else { return };
    let loc = win.location();
    let Ok(search) = loc.search() else { return };
    let Ok(params) = UrlSearchParams::new_with_str(&search) else { return };
    for k in [PARAM_SEARCH, PARAM_TYPE, PARAM_PUBLISHER] {
        params.delete(k);
    }
    for (k, v) in pairs {
        params.set(k, v);
    }
    let Ok(pathname) = loc.pathname() else { return };
    let hash = loc.hash().unwrap_or_default();
    let query = String::from(params.to_string());
    let new_url = if query.is_empty() { format!("{pathname}{hash}") } else { format!("{pathname}?{query}{hash}") };
    if let Ok(history) = win.history() {
        let _ = history.replace_state_with_url(&JsValue::NULL, "", Some(&new_url));
    }
}
