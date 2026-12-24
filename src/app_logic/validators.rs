use std::collections::BTreeMap;

/// Parses and validates the submitted `pos_*` fields.
///
/// Empty fields are not an error and are left out of the result: the form
/// shows every balance-sheet position, so users are not expected to fill all
/// of them. The calculator sums a missing position as zero.
pub fn validate_financial_data(
    form_data: &BTreeMap<String, String>,
    required_positions: &[String],
) -> (BTreeMap<String, f64>, BTreeMap<String, String>) {
    let mut validated_data = BTreeMap::new();
    let mut errors = BTreeMap::new();

    for pos in required_positions {
        let field_name = format!("pos_{pos}");
        let raw_value = form_data
            .get(&field_name)
            .map(String::as_str)
            .unwrap_or("")
            .trim();

        if raw_value.is_empty() {
            // Left out on purpose: sums read a missing position as 0, and a
            // KPI can tell "not filled in" from "zero" (KPI 10, finding F14).
            continue;
        }

        // Accept the Italian decimal comma as well as the dot.
        let normalized = raw_value.replace(',', ".");

        match normalized.parse::<f64>() {
            Ok(value) if value.is_finite() => {
                validated_data.insert(pos.clone(), value);
            }
            _ => {
                validated_data.insert(pos.clone(), 0.0);
                errors.insert(
                    field_name,
                    "Valore non valido. Inserire un numero (es. 1234,56)".to_string(),
                );
            }
        }
    }

    (validated_data, errors)
}

/// Submitted `pos_*` fields that are not positions of the form (crafted or
/// stale requests). They must be rejected, not silently summed or dropped.
pub fn unknown_position_fields(
    form_data: &BTreeMap<String, String>,
    known_positions: &BTreeMap<String, String>,
) -> Vec<String> {
    form_data
        .keys()
        .filter(|field| {
            field
                .strip_prefix("pos_")
                .is_some_and(|position| !known_positions.contains_key(position))
        })
        .cloned()
        .collect()
}

/// Positions that may legitimately be negative: A.VII (59), utili/perdite a
/// nuovo (64), risultato d'esercizio (65), riserva negativa azioni proprie (66).
pub const SIGNED_POSITIONS: &[&str] = &["59", "64", "65", "66"];

/// Positions with a negative amount where art. 2424 c.c. expects a positive
/// one. Non-blocking: the caller shows them as a warning.
#[allow(dead_code)] // Not rendered yet: the results page will list them.
pub fn negative_value_warnings(data: &BTreeMap<String, f64>) -> Vec<String> {
    data.iter()
        .filter(|(position, value)| **value < 0.0 && !SIGNED_POSITIONS.contains(&position.as_str()))
        .map(|(position, _)| position.clone())
        .collect()
}

#[allow(dead_code)]
pub fn validate_kpi_selection(
    selected_kpi_keys: &[String],
    available_kpis: &BTreeMap<String, super::kpi_config::KpiDetails>,
) -> (bool, Option<String>) {
    if selected_kpi_keys.is_empty() {
        return (false, Some("Selezionare almeno un KPI.".to_string()));
    }

    let valid_kpis: Vec<&String> = selected_kpi_keys
        .iter()
        .filter(|k| available_kpis.contains_key(*k))
        .collect();

    if valid_kpis.is_empty() {
        return (false, Some("Nessun KPI valido selezionato.".to_string()));
    }

    (true, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn form(entries: &[(&str, &str)]) -> BTreeMap<String, String> {
        entries
            .iter()
            .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
            .collect()
    }

    fn positions(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| (*name).to_string()).collect()
    }

    #[test]
    fn empty_fields_are_left_out() {
        let (data, errors) = validate_financial_data(&form(&[]), &positions(&["31", "79"]));

        assert!(errors.is_empty());
        assert!(data.is_empty());
    }

    #[test]
    fn accepts_comma_and_dot_decimals() {
        let (data, errors) = validate_financial_data(
            &form(&[("pos_31", "1234,56"), ("pos_79", "10.5")]),
            &positions(&["31", "79"]),
        );

        assert!(errors.is_empty());
        assert_eq!(data["31"], 1234.56);
        assert_eq!(data["79"], 10.5);
    }

    #[test]
    fn rejects_non_numeric_values() {
        let (data, errors) =
            validate_financial_data(&form(&[("pos_31", "abc")]), &positions(&["31"]));

        assert_eq!(data["31"], 0.0);
        assert!(errors.contains_key("pos_31"));
    }

    #[test]
    fn negative_amounts_are_reported_except_for_signed_equity_lines() {
        let data: BTreeMap<String, f64> = [("31", -5.0), ("65", -10.0), ("66", -3.0), ("79", 4.0)]
            .iter()
            .map(|(position, value)| ((*position).to_string(), *value))
            .collect();

        assert_eq!(negative_value_warnings(&data), vec!["31".to_string()]);
    }

    #[test]
    fn unknown_position_fields_are_listed() {
        let known: BTreeMap<String, String> =
            [("31".to_string(), "Materie prime".to_string())].into();
        let unknown = unknown_position_fields(
            &form(&[("pos_31", "1"), ("pos_36", "5"), ("pos_99", "abc")]),
            &known,
        );

        assert_eq!(unknown, vec!["pos_36".to_string(), "pos_99".to_string()]);
    }

    #[test]
    fn ignores_whitespace() {
        let (data, errors) =
            validate_financial_data(&form(&[("pos_31", "   ")]), &positions(&["31"]));

        assert!(errors.is_empty());
        assert!(!data.contains_key("31"));
    }
}
