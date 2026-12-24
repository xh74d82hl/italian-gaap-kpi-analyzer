use std::collections::BTreeMap;

/// Parses and validates the submitted `pos_*` fields.
///
/// Empty fields are treated as zero: the form shows every balance-sheet
/// position, so users are not expected to fill all of them.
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
            validated_data.insert(pos.clone(), 0.0);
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
    fn empty_fields_are_zero() {
        let (data, errors) = validate_financial_data(&form(&[]), &positions(&["31", "79"]));

        assert!(errors.is_empty());
        assert_eq!(data["31"], 0.0);
        assert_eq!(data["79"], 0.0);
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
    fn ignores_whitespace() {
        let (data, errors) =
            validate_financial_data(&form(&[("pos_31", "   ")]), &positions(&["31"]));

        assert!(errors.is_empty());
        assert_eq!(data["31"], 0.0);
    }
}
