//! Port of eona-dataspace-ui's `src/eona/filter_row.rs`: one row of
//! single-select facet chips. Local because `eona-ui-toolkit` v0.12.1 ships
//! only the `.filter-row` / `.filter-btn` CSS and no component. The chips
//! are plain data (`catalog_view::FacetChip`), so the filtering logic stays
//! out of the DOM wiring; each button carries `aria-pressed`.
use yew::prelude::*;

use crate::catalog_view::{chip_text, FacetChip};

#[derive(Properties, PartialEq)]
pub struct FilterRowProps {
    /// Accessible name of the chip group.
    pub label: AttrValue,
    pub chips: Vec<FacetChip>,
    /// Called with the chip's value; `None` for the "All" chip.
    pub onselect: Callback<Option<String>>,
}

#[function_component(FilterRow)]
pub fn filter_row(props: &FilterRowProps) -> Html {
    html! {
        <div class="filter-row" role="group" aria-label={props.label.clone()}>
            { for props.chips.iter().map(|chip| {
                let onclick = {
                    let onselect = props.onselect.clone();
                    let value = chip.value.clone();
                    Callback::from(move |_: MouseEvent| onselect.emit(value.clone()))
                };
                html! {
                    <button
                        type="button"
                        class={classes!("filter-btn", chip.active.then_some("active"))}
                        aria-pressed={chip.active.to_string()}
                        {onclick}
                    >
                        { chip_text(chip) }
                    </button>
                }
            }) }
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(flavor = "current_thread")]
    async fn renders_group_label_and_aria_pressed() {
        let props = FilterRowProps {
            label: "Publisher".into(),
            chips: vec![
                FacetChip { label: "All".into(), value: None, active: false, count: 3 },
                FacetChip { label: "W3C".into(), value: Some("W3C".into()), active: true, count: 2 },
            ],
            onselect: Callback::noop(),
        };
        let html = yew::LocalServerRenderer::<FilterRow>::with_props(props).render().await;
        assert!(html.contains(r#"role="group""#), "{html}");
        assert!(html.contains(r#"aria-label="Publisher""#), "{html}");
        assert!(html.contains(r#"aria-pressed="true""#), "{html}");
        assert!(html.contains(r#"aria-pressed="false""#), "{html}");
        assert!(html.contains("class=\"filter-btn active\""), "{html}");
        assert!(html.contains("W3C (2)") && html.contains("All (3)"), "{html}");
    }
}
