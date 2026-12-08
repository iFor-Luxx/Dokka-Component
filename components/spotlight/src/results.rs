//! Qué resultados se enseñan y cómo se completa lo escrito.

use crate::filter::{filter_spotlight_order, normalized};
use crate::{SpotlightCategory, SpotlightItem, SpotlightProps};

/// Los resultados que casan con la consulta y la categoría, ya ordenados.
pub fn filter_spotlight_items(
    items: &[SpotlightItem],
    query: &str,
    category: Option<SpotlightCategory>,
) -> Vec<SpotlightItem> {
    let kept: Vec<&SpotlightItem> = items
        .iter()
        .filter(|item| category.is_none_or(|wanted| item.category == wanted))
        .collect();
    let names: Vec<String> = kept.iter().map(|item| item.name.clone()).collect();
    filter_spotlight_order(&names, query)
        .into_iter()
        .filter_map(|index| kept.get(index).map(|item| (*item).clone()))
        .collect()
}

/// Lo que falta por escribir del resultado resaltado, si empieza como la consulta.
pub fn spotlight_completion(props: &SpotlightProps) -> Option<String> {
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
        let item = |name: &str, category| SpotlightItem {
            name: name.to_owned(),
            category,
            ..SpotlightItem::default()
        };
        let all = [
            item("Música", SpotlightCategory::Apps),
            item("Mudanza.pdf", SpotlightCategory::Files),
        ];
        let files = filter_spotlight_items(&all, "mu", Some(SpotlightCategory::Files));
        assert_eq!(files.len(), 1);
        let props = SpotlightProps {
            query: "mus".to_owned(),
            results: filter_spotlight_items(&all, "mus", None),
            ..SpotlightProps::default()
        };
        assert_eq!(spotlight_completion(&props).as_deref(), Some("ica"));
    }
}
