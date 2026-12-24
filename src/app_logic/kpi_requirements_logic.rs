use std::collections::BTreeMap;

use super::positions;

/// Positions required to calculate each KPI.
///
/// These lists drive which form fields are mandatory. They mirror the groups in
/// [`super::positions`] so the calculator and the form cannot drift apart.
pub fn get_kpi_requirements() -> BTreeMap<String, Vec<String>> {
    let mut requirements = BTreeMap::new();

    let current_assets = positions::owned(positions::CURRENT_ASSETS);
    let current_liabilities = positions::owned(positions::CURRENT_LIABILITIES);
    let total_assets = positions::owned(positions::TOTAL_ASSETS);
    let total_equity = positions::owned(positions::TOTAL_EQUITY);
    let net_fixed_assets = positions::owned(positions::NET_FIXED_ASSETS);

    let mut with = |key: &str, groups: &[&[String]]| {
        let mut positions: Vec<String> = groups
            .iter()
            .flat_map(|group| group.iter().cloned())
            .collect();
        positions.sort();
        positions.dedup();
        requirements.insert(key.to_string(), positions);
    };

    with("current_ratio", &[&current_assets, &current_liabilities]);
    with(
        "quick_ratio",
        &[
            &positions::owned(positions::LIQUID_ASSETS),
            &positions::owned(positions::CURRENT_FINANCIAL_ASSETS),
            &positions::owned(positions::CASH),
            &current_liabilities,
        ],
    );
    with(
        "cash_ratio",
        &[&positions::owned(positions::CASH), &current_liabilities],
    );
    with(
        "debt_to_equity",
        &[
            &positions::owned(positions::TOTAL_LIABILITIES),
            &total_equity,
        ],
    );
    with(
        "debt_ratio",
        &[
            &positions::owned(positions::TOTAL_LIABILITIES),
            &total_assets,
        ],
    );
    with("working_capital", &[&current_assets, &current_liabilities]);
    with("asset_rigidity_index", &[&net_fixed_assets, &total_assets]);
    with("asset_elasticity_index", &[&current_assets, &total_assets]);
    with(
        "fixed_asset_coverage_ratio",
        &[&total_equity, &net_fixed_assets],
    );
    with(
        "tax_social_debt_on_assets_ratio",
        &[
            &positions::owned(positions::TAX_PAYABLES),
            &positions::owned(positions::SOCIAL_SECURITY_PAYABLES),
            &total_assets,
        ],
    );
    with(
        "tangible_net_worth",
        &[
            &total_equity,
            &positions::owned(positions::INTANGIBLE_ASSETS),
        ],
    );
    with("equity_multiplier", &[&total_assets, &total_equity]);
    with(
        "long_term_debt_to_equity",
        &[&positions::owned(positions::LONG_TERM_DEBT), &total_equity],
    );
    with(
        "intangible_assets_ratio",
        &[
            &positions::owned(positions::INTANGIBLE_ASSETS),
            &total_assets,
        ],
    );
    with(
        "financial_assets_ratio",
        &[
            &positions::owned(positions::FINANCIAL_FIXED_ASSETS),
            &positions::owned(positions::CURRENT_FINANCIAL_ASSETS),
            &total_assets,
        ],
    );
    with(
        "non_current_assets_coverage",
        &[
            &total_equity,
            &positions::owned(positions::LONG_TERM_DEBT),
            &net_fixed_assets,
        ],
    );
    with(
        "net_working_capital_ratio",
        &[&current_assets, &current_liabilities, &total_assets],
    );

    // Total liabilities excluding TFR (position 100).
    let liabilities_excl_tfr: Vec<String> = positions::owned(positions::TOTAL_LIABILITIES)
        .into_iter()
        .filter(|position| position != "100")
        .collect();
    with(
        "debt_to_equity_excl_tfr",
        &[&liabilities_excl_tfr, &total_equity],
    );
    with(
        "debt_ratio_excl_tfr",
        &[&liabilities_excl_tfr, &total_assets],
    );

    requirements
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_logic::kpi_config::get_available_kpis;

    #[test]
    fn every_available_kpi_has_requirements() {
        let requirements = get_kpi_requirements();
        for key in get_available_kpis().keys() {
            assert!(
                requirements.contains_key(key),
                "missing requirements for {key}"
            );
            assert!(
                !requirements[key].is_empty(),
                "empty requirements for {key}"
            );
        }
    }

    #[test]
    fn quick_ratio_requires_financial_assets_and_cash() {
        let requirements = get_kpi_requirements();
        for position in ["46", "47", "48", "49", "50"] {
            assert!(requirements["quick_ratio"].contains(&position.to_string()));
        }
    }

    #[test]
    fn tax_social_ratio_requires_tax_and_social_not_tfr() {
        let requirements = get_kpi_requirements();
        assert!(requirements["tax_social_debt_on_assets_ratio"].contains(&"85".to_string()));
        assert!(requirements["tax_social_debt_on_assets_ratio"].contains(&"86".to_string()));
        assert!(!requirements["tax_social_debt_on_assets_ratio"].contains(&"100".to_string()));
    }
}
