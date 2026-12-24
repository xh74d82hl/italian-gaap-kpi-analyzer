use std::collections::BTreeMap;

use super::amounts::parse_amount;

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

        // Italian notation first, nothing guessed silently: see `amounts`.
        match parse_amount(raw_value) {
            Ok(amount) => {
                validated_data.insert(pos.clone(), amount.value);
            }
            Err(error) => {
                validated_data.insert(pos.clone(), 0.0);
                errors.insert(field_name, error.message_it());
            }
        }
    }

    (validated_data, errors)
}

/// Fields where a single dot was read as a thousands separator (`1.234` →
/// 1234, rule 4 of the amount grammar): position, text as typed, value read.
/// The results page must show them, because the user may have meant a decimal.
#[allow(dead_code)] // wired by the web layer (review finding W2/W5)
pub fn thousands_reading_notes(
    form_data: &BTreeMap<String, String>,
    required_positions: &[String],
) -> Vec<(String, String, f64)> {
    required_positions
        .iter()
        .filter_map(|pos| {
            let typed = form_data.get(&format!("pos_{pos}"))?.trim();
            let amount = parse_amount(typed).ok()?;
            amount
                .read_dot_as_thousands
                .then(|| (pos.clone(), typed.to_string(), amount.value))
        })
        .collect()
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
    fn italian_notation_is_read_first_and_the_ambiguous_dot_is_reported() {
        let submitted = form(&[
            ("pos_31", "1.234"),
            ("pos_39", "1.234,56"),
            ("pos_49", " 150.000 "),
            ("pos_52", "1234.56"),
            ("pos_79", "1.234.567"),
        ]);
        let required = positions(&["31", "39", "49", "52", "79", "88"]);
        let (data, errors) = validate_financial_data(&submitted, &required);

        assert!(errors.is_empty());
        assert_eq!(data["31"], 1234.0);
        assert_eq!(data["39"], 1234.56);
        assert_eq!(data["49"], 150_000.0);
        assert_eq!(data["52"], 1234.56);
        assert_eq!(data["79"], 1_234_567.0);
        assert!(!data.contains_key("88"));

        assert_eq!(
            thousands_reading_notes(&submitted, &required),
            vec![
                ("31".to_string(), "1.234".to_string(), 1234.0),
                ("49".to_string(), "150.000".to_string(), 150_000.0),
            ]
        );
    }

    #[test]
    fn errors_say_what_is_wrong() {
        let submitted = form(&[
            ("pos_31", "1,234.56"),
            ("pos_39", "1e308"),
            ("pos_49", "1,234,567"),
            ("pos_52", "99999999999999999999"),
        ]);
        let (data, errors) =
            validate_financial_data(&submitted, &positions(&["31", "39", "49", "52"]));

        assert!(errors["pos_31"].contains("notazione anglosassone"));
        assert!(errors["pos_39"].contains("notazione esponenziale"));
        assert!(errors["pos_49"].contains("più di una virgola"));
        assert!(errors["pos_52"].contains("importo fuori scala"));
        for (field, message) in &errors {
            assert!(
                message.starts_with("Valore non valido"),
                "{field}: {message}"
            );
        }
        assert!(data.values().all(|value| *value == 0.0));
    }

    #[test]
    fn ignores_whitespace() {
        let (data, errors) =
            validate_financial_data(&form(&[("pos_31", "   ")]), &positions(&["31"]));

        assert!(errors.is_empty());
        assert!(!data.contains_key("31"));
    }
}
