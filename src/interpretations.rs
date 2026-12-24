//! Sourced interpretation texts of the KPIs ("Come leggerlo").
//!
//! The texts live in `docs/kpi/interpretation.json`, written and sourced by a
//! separate research step; this module only loads them. The file is compiled
//! into the binary and parsed once. A malformed file or a missing KPI fails
//! the tests below; at request time a broken file never panics, the results
//! page simply leaves the section out.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;

const RAW: &str = include_str!("../docs/kpi/interpretation.json");

#[derive(Debug, Deserialize)]
pub struct Interpretations {
    pub kpis: BTreeMap<String, KpiInterpretation>,
    pub sources: BTreeMap<String, Source>,
}

#[derive(Debug, Deserialize)]
pub struct KpiInterpretation {
    pub text_it: String,
    pub sector_dependent: bool,
    #[serde(default)]
    pub sector_note_it: Option<String>,
    /// Historical reference of professional practice. Never a legal threshold.
    #[serde(default)]
    pub threshold: Option<Threshold>,
    pub source_ids: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct Threshold {
    pub text_it: String,
    /// What kind of reference it is, e.g. "prassi professionale".
    pub nature: String,
    pub source_ids: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct Source {
    /// Bibliographic reference, plain text.
    #[serde(rename = "ref")]
    pub reference: String,
    /// Link to the source. Never rendered: the pages contain no URL.
    pub url: String,
    pub consulted: String,
}

impl Interpretations {
    /// Parses the file and checks that every `source_ids` entry resolves.
    pub fn parse(raw: &str) -> Result<Self, String> {
        let parsed: Self = serde_json::from_str(raw).map_err(|error| error.to_string())?;
        for (key, kpi) in &parsed.kpis {
            let threshold_ids = kpi.threshold.iter().flat_map(|t| t.source_ids.iter());
            for id in kpi.source_ids.iter().chain(threshold_ids) {
                if !parsed.sources.contains_key(id) {
                    return Err(format!("{key}: unknown source id {id}"));
                }
            }
        }
        Ok(parsed)
    }

    /// References (plain text) of the sources of a KPI: its own first, then
    /// the ones cited only by its historical reference. No duplicates.
    pub fn source_references(&self, kpi_key: &str) -> Vec<String> {
        let Some(kpi) = self.kpis.get(kpi_key) else {
            return Vec::new();
        };
        let threshold_ids = kpi.threshold.iter().flat_map(|t| t.source_ids.iter());
        let mut ids: Vec<&String> = Vec::new();
        for id in kpi.source_ids.iter().chain(threshold_ids) {
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
        ids.into_iter()
            .filter_map(|id| self.sources.get(id))
            .map(|source| source.reference.clone())
            .collect()
    }
}

/// The interpretation texts, parsed once. `None` if the compiled-in file is
/// not valid (guarded by the tests, so it cannot reach a release).
pub fn interpretations() -> Option<&'static Interpretations> {
    static PARSED: OnceLock<Option<Interpretations>> = OnceLock::new();
    PARSED
        .get_or_init(|| Interpretations::parse(RAW).ok())
        .as_ref()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_logic::kpi_config::get_available_kpis;

    #[test]
    fn compiled_in_file_parses_and_every_source_id_resolves() {
        let parsed = Interpretations::parse(RAW).expect("docs/kpi/interpretation.json");
        assert!(interpretations().is_some());
        assert!(!parsed.sources.is_empty());
        for (id, source) in &parsed.sources {
            assert!(!source.reference.trim().is_empty(), "{id}");
            assert!(!source.reference.contains("http"), "{id}: URL in ref");
            assert!(source.url.starts_with("http"), "{id}");
            assert!(!source.consulted.is_empty(), "{id}");
        }
    }

    #[test]
    fn every_kpi_has_an_interpretation_and_nothing_else_is_listed() {
        let parsed = Interpretations::parse(RAW).unwrap();
        let kpis = get_available_kpis();
        assert_eq!(kpis.len(), 19);
        for key in kpis.keys() {
            let entry = parsed
                .kpis
                .get(key)
                .unwrap_or_else(|| panic!("no interpretation for {key}"));
            assert!(!entry.text_it.trim().is_empty(), "{key}");
            assert!(entry.text_it.chars().count() <= 600, "{key}");
            assert!(!entry.source_ids.is_empty(), "{key}");
            assert!(!parsed.source_references(key).is_empty(), "{key}");
            if entry.sector_dependent {
                let note = entry.sector_note_it.as_deref().unwrap_or("");
                assert!(!note.trim().is_empty(), "{key}: sector note missing");
            }
        }
        for key in parsed.kpis.keys() {
            assert!(kpis.contains_key(key), "unknown KPI key {key}");
        }
    }

    #[test]
    fn thresholds_are_only_the_three_historical_references() {
        let parsed = Interpretations::parse(RAW).unwrap();
        let with_threshold: Vec<&str> = parsed
            .kpis
            .iter()
            .filter(|(_, kpi)| kpi.threshold.is_some())
            .map(|(key, _)| key.as_str())
            .collect();
        assert_eq!(
            with_threshold,
            vec![
                "current_ratio",
                "debt_to_equity_excl_tfr",
                "tax_social_debt_on_assets_ratio"
            ]
        );
        for (key, kpi) in &parsed.kpis {
            if let Some(threshold) = &kpi.threshold {
                assert_eq!(threshold.nature, "prassi professionale", "{key}");
                assert!(!threshold.source_ids.is_empty(), "{key}");
            }
        }
    }

    #[test]
    fn malformed_or_inconsistent_files_are_rejected_not_panicked_on() {
        assert!(Interpretations::parse("").is_err());
        assert!(Interpretations::parse("{\"kpis\": {}}").is_err());
        assert!(Interpretations::parse("{\"kpis\": {\"x\": {}}, \"sources\": {}}").is_err());
        let dangling = r#"{"kpis": {"x": {"text_it": "t", "sector_dependent": false,
            "threshold": null, "source_ids": ["S9"]}}, "sources": {}}"#;
        let error = Interpretations::parse(dangling).unwrap_err();
        assert!(error.contains("S9"), "{error}");
    }

    #[test]
    fn sourced_texts_do_not_repeat_the_old_unsourced_ones() {
        let parsed = Interpretations::parse(RAW).unwrap();
        let rendered: String = parsed
            .kpis
            .values()
            .map(|kpi| {
                format!(
                    "{} {} {}",
                    kpi.text_it,
                    kpi.sector_note_it.as_deref().unwrap_or(""),
                    kpi.threshold.as_ref().map_or("", |t| t.text_it.as_str())
                )
            })
            .collect();
        for (key, details) in get_available_kpis() {
            let old = &details.tooltip_info;
            assert!(!rendered.contains(&old.rule_of_thumb_unsourced), "{key}");
            assert!(!rendered.contains(&old.interpretation_notes), "{key}");
        }
    }
}
