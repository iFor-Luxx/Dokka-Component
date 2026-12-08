//! Qué resultados se enseñan y cómo se completa lo escrito.

use crate::filter::{filter_search_order, normalized};
use crate::{SearchCategory, SearchPanelItem, SearchPanelProps};

/// Los resultados que casan con la consulta y la categoría, ya ordenados.
pub fn filter_search_items(
    items: &[SearchPanelItem],
    query: &str,
    category: Option<SearchCategory>,
) -> Vec<SearchPanelItem> {
    let kept: Vec<&SearchPanelItem> = items
        .iter()
        .filter(|item| category.is_none_or(|wanted| item.category == wanted))
        .collect();
    let names: Vec<String> = kept.iter().map(|item| item.name.clone()).collect();
    filter_search_order(&names, query)
        .into_iter()
        .filter_map(|index| kept.get(index).map(|item| (*item).clone()))
        .collect()
}

/// Lo que falta por escribir del resultado resaltado, si empieza como la consulta.
pub fn search_panel_completion(props: &SearchPanelProps) -> Option<String> {
    let item = props.results.get(props.highlighted.unwrap_or(0))?;
    if props.query.is_empty() || !normalized(&item.name).starts_with(&normalized(&props.query)) {
        return None;
    }
    let rest: String = item
        .name
        .chars()
        .skip(props.query.chars().count())
        .collect();
    (!rest.is_empty()).then_some(rest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completes_the_highlighted_result_ignoring_accents() {
        let item = |name: &str, category| SearchPanelItem {
            name: name.to_owned(),
            category,
            ..SearchPanelItem::default()
        };
        let all = [
            item("Música", SearchCategory::Apps),
            item("Mudanza.pdf", SearchCategory::Files),
        ];
        let files = filter_search_items(&all, "mu", Some(SearchCategory::Files));
        assert_eq!(files.len(), 1);
        let props = SearchPanelProps {
            query: "mus".to_owned(),
            results: filter_search_items(&all, "mus", None),
            ..SearchPanelProps::default()
        };
        assert_eq!(search_panel_completion(&props).as_deref(), Some("ica"));
    }
}
