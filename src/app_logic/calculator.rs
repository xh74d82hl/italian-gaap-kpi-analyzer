use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::positions;

pub fn calculate_selected_kpis(
    data: &BTreeMap<String, f64>,
    selected_kpi_keys: &[String],
) -> BTreeMap<String, KpiResult> {
    let mut results = BTreeMap::new();

    for kpi_key in selected_kpi_keys {
        let result = match kpi_key.as_str() {
            "current_ratio" => calculate_current_ratio(data),
            "quick_ratio" => calculate_quick_ratio(data),
            "cash_ratio" => calculate_cash_ratio(data),
            "debt_to_equity" => calculate_debt_to_equity(data),
            "debt_ratio" => calculate_debt_ratio(data),
            "working_capital" => calculate_working_capital(data),
            "asset_rigidity_index" => calculate_asset_rigidity_index(data),
            "asset_elasticity_index" => calculate_asset_elasticity_index(data),
            "fixed_asset_coverage_ratio" => calculate_fixed_asset_coverage_ratio(data),
            "tax_social_debt_on_assets_ratio" => calculate_tax_social_debt_on_assets_ratio(data),
            "tangible_net_worth" => calculate_tangible_net_worth(data),
            "equity_multiplier" => calculate_equity_multiplier(data),
            "long_term_debt_to_equity" => calculate_long_term_debt_to_equity(data),
            "intangible_assets_ratio" => calculate_intangible_assets_ratio(data),
            "financial_assets_ratio" => calculate_financial_assets_ratio(data),
            "non_current_assets_coverage" => calculate_non_current_assets_coverage(data),
            "net_working_capital_ratio" => calculate_net_working_capital_ratio(data),
            "debt_to_equity_excl_tfr" => calculate_debt_to_equity_excl_tfr(data),
            "debt_ratio_excl_tfr" => calculate_debt_ratio_excl_tfr(data),
            _ => error("KPI non definito."),
        };
        results.insert(kpi_key.clone(), result);
    }

    results
}

/// Result of the assets vs. liabilities+equity check.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BalanceCheck {
    pub valid: bool,
    pub assets: f64,
    pub liabilities_equity: f64,
}

/// Verifica che il bilancio sia in equilibrio (Attivo = Passivo + Patrimonio).
///
/// One source of truth: the totals are exactly the ones the KPIs use
/// ([`positions::TOTAL_ASSETS`]; signed equity + [`positions::TOTAL_LIABILITIES`]),
/// so an amount cannot satisfy the check and be ignored by the KPIs. The two
/// totals balance when they are equal to the cent: one cent apart is a
/// difference, and the noise of `f64` sums, far below a cent, is not.
pub fn validate_balance_sheet(data: &BTreeMap<String, f64>) -> BalanceCheck {
    let assets = get_total_assets(data);
    let liabilities_equity = get_total_equity(data) + get_sum(data, positions::TOTAL_LIABILITIES);

    BalanceCheck {
        valid: ((assets - liabilities_equity) * 100.0).round() == 0.0,
        assets,
        liabilities_equity,
    }
}

fn get_value(data: &BTreeMap<String, f64>, position: &str) -> f64 {
    *data.get(position).unwrap_or(&0.0)
}

fn get_sum(data: &BTreeMap<String, f64>, positions: &[&str]) -> f64 {
    positions.iter().map(|p| get_value(data, p)).sum()
}

/// Patrimonio netto: A.I–A.IX are summed with the sign typed by the user;
/// A.X "Riserva negativa per azioni proprie in portafoglio" is always
/// subtracted in absolute value, whatever sign was typed (statements print it
/// both as -40.000 and as (40.000)).
pub fn get_total_equity(data: &BTreeMap<String, f64>) -> f64 {
    positions::TOTAL_EQUITY
        .iter()
        .map(|position| {
            let value = get_value(data, position);
            if *position == positions::TREASURY_SHARES_RESERVE {
                -value.abs()
            } else {
                value
            }
        })
        .sum()
}

/// Notes for the user about how the input was read (non-blocking). Today: the
/// sign of A.X was normalised; amounts that should be positive are negative.
pub fn input_notes(data: &BTreeMap<String, f64>) -> Vec<String> {
    let mut notes = Vec::new();
    if get_value(data, positions::TREASURY_SHARES_RESERVE) > 0.0 {
        notes.push(
            "La riserva negativa per azioni proprie in portafoglio (pos. 66, voce A.X) è stata inserita con segno positivo: il segno è stato normalizzato e l'importo è stato sottratto dal patrimonio netto, nei KPI e nella quadratura."
                .to_string(),
        );
    }
    let negatives = super::validators::negative_value_warnings(data);
    if !negatives.is_empty() {
        notes.push(format!(
            "Importi negativi in posizioni che di norma sono positive: {}. Verificare i dati inseriti.",
            negatives.join(", ")
        ));
    }
    notes
}

fn get_total_assets(data: &BTreeMap<String, f64>) -> f64 {
    get_sum(data, positions::TOTAL_ASSETS)
}

/// Status of a computed KPI.
pub const STATUS_OK: &str = "ok";
/// "n.d.": the value cannot be computed (zero or inconsistent denominator,
/// missing data).
pub const STATUS_NOT_AVAILABLE: &str = "not_available";
/// "n.s.": the arithmetic is possible but the result would mislead (equity
/// negative or zero).
pub const STATUS_NOT_MEANINGFUL: &str = "not_meaningful";

const EQUITY_NOT_POSITIVE: &str = "Patrimonio netto negativo o nullo: indice non significativo.";
const NEGATIVE_EQUITY_WARNING: &str = "Patrimonio netto negativo.";
const NEGATIVE_DENOMINATOR: &str = "Dati incoerenti: il denominatore del rapporto è negativo.";

fn ok(value: f64) -> KpiResult {
    KpiResult {
        value: Some(value),
        status: STATUS_OK.to_string(),
        message: String::new(),
        details: None,
    }
}

fn error(message: &str) -> KpiResult {
    KpiResult {
        value: None,
        status: "error".to_string(),
        message: message.to_string(),
        details: None,
    }
}

fn not_available(message: &str) -> KpiResult {
    KpiResult {
        value: None,
        status: STATUS_NOT_AVAILABLE.to_string(),
        message: message.to_string(),
        details: None,
    }
}

fn not_meaningful(message: &str) -> KpiResult {
    KpiResult {
        value: None,
        status: STATUS_NOT_MEANINGFUL.to_string(),
        message: message.to_string(),
        details: None,
    }
}

/// Ratio with a denominator that must be positive: zero gives "n.d." with the
/// given reason, a negative one (input error) gives "n.d." as well. Never 0,
/// never infinity.
fn ratio(numerator: f64, denominator: f64, zero_message: &str) -> KpiResult {
    if denominator == 0.0 {
        not_available(zero_message)
    } else if denominator < 0.0 {
        not_available(NEGATIVE_DENOMINATOR)
    } else {
        ok(numerator / denominator)
    }
}

/// Ratio on equity: with equity negative or zero the quotient is not shown
/// ("n.s."), because a negative debt/equity reads as "low debt".
fn ratio_on_equity(numerator: f64, equity: f64) -> KpiResult {
    if equity <= 0.0 {
        not_meaningful(EQUITY_NOT_POSITIVE)
    } else {
        ok(numerator / equity)
    }
}

/// Adds a non-blocking warning line (`details`) to a computed result.
fn warn_if(mut result: KpiResult, condition: bool, warning: &str) -> KpiResult {
    if condition && result.value.is_some() {
        result.details = Some(warning.to_string());
    }
    result
}

fn calculate_current_ratio(data: &BTreeMap<String, f64>) -> KpiResult {
    ratio(
        get_sum(data, positions::CURRENT_ASSETS),
        get_sum(data, positions::CURRENT_LIABILITIES),
        "Le passività correnti sono pari a zero: il rapporto non si può calcolare.",
    )
}

fn calculate_quick_ratio(data: &BTreeMap<String, f64>) -> KpiResult {
    // Crediti a breve + attività finanziarie correnti + disponibilità liquide.
    let liquid_assets = get_sum(data, positions::LIQUID_ASSETS)
        + get_sum(data, positions::CURRENT_FINANCIAL_ASSETS)
        + get_sum(data, positions::CASH);

    ratio(
        liquid_assets,
        get_sum(data, positions::CURRENT_LIABILITIES),
        "Le passività correnti sono pari a zero: il rapporto non si può calcolare.",
    )
}

fn calculate_cash_ratio(data: &BTreeMap<String, f64>) -> KpiResult {
    ratio(
        get_sum(data, positions::CASH),
        get_sum(data, positions::CURRENT_LIABILITIES),
        "Le passività correnti sono pari a zero: il rapporto non si può calcolare.",
    )
}

fn calculate_debt_to_equity(data: &BTreeMap<String, f64>) -> KpiResult {
    ratio_on_equity(
        get_sum(data, positions::TOTAL_LIABILITIES),
        get_total_equity(data),
    )
}

fn calculate_debt_ratio(data: &BTreeMap<String, f64>) -> KpiResult {
    warn_if(
        ratio(
            get_sum(data, positions::TOTAL_LIABILITIES),
            get_total_assets(data),
            "Il totale attivo è pari a zero: il rapporto non si può calcolare.",
        ),
        get_total_equity(data) < 0.0,
        NEGATIVE_EQUITY_WARNING,
    )
}

fn calculate_working_capital(data: &BTreeMap<String, f64>) -> KpiResult {
    ok(get_sum(data, positions::CURRENT_ASSETS) - get_sum(data, positions::CURRENT_LIABILITIES))
}

// Asset Rigidity Index: Non-current assets / Total assets
fn calculate_asset_rigidity_index(data: &BTreeMap<String, f64>) -> KpiResult {
    ratio(
        get_sum(data, positions::FIXED_ASSETS),
        get_total_assets(data),
        "Il totale attivo è pari a zero: il rapporto non si può calcolare.",
    )
}

// Asset Elasticity Index: Current assets / Total assets
fn calculate_asset_elasticity_index(data: &BTreeMap<String, f64>) -> KpiResult {
    ratio(
        get_sum(data, positions::CURRENT_ASSETS),
        get_total_assets(data),
        "Il totale attivo è pari a zero: il rapporto non si può calcolare.",
    )
}

// Fixed Asset Coverage Ratio: Equity / Fixed assets (AF)
fn calculate_fixed_asset_coverage_ratio(data: &BTreeMap<String, f64>) -> KpiResult {
    let equity = get_total_equity(data);
    warn_if(
        ratio(
            equity,
            get_sum(data, positions::FIXED_ASSETS),
            "L'attivo fisso è pari a zero: il rapporto non si può calcolare.",
        ),
        equity < 0.0,
        NEGATIVE_EQUITY_WARNING,
    )
}

// Tax/Social Debt on Assets Ratio: (Tax payables + Social security) / Total Assets
fn calculate_tax_social_debt_on_assets_ratio(data: &BTreeMap<String, f64>) -> KpiResult {
    // Abbreviated statements (art. 2435-bis) do not show D.12 and D.13: when
    // none of the four fields is filled in the index is "n.d.", not 0.
    let filled_in = positions::TAX_PAYABLES
        .iter()
        .chain(positions::SOCIAL_SECURITY_PAYABLES)
        .any(|position| data.contains_key(*position));
    if !filled_in {
        return not_available(
            "Debiti tributari (D.12) e previdenziali (D.13) non indicati: nel bilancio abbreviato non sono esposti. Inserire 0 se sono nulli.",
        );
    }

    let tax_and_social =
        get_sum(data, positions::TAX_PAYABLES) + get_sum(data, positions::SOCIAL_SECURITY_PAYABLES);

    ratio(
        tax_and_social,
        get_total_assets(data),
        "Il totale attivo è pari a zero: il rapporto non si può calcolare.",
    )
}

// Tangible Net Worth: Equity - Intangible Assets
fn calculate_tangible_net_worth(data: &BTreeMap<String, f64>) -> KpiResult {
    ok(get_total_equity(data) - get_sum(data, positions::INTANGIBLE_ASSETS))
}

// Equity Multiplier: Total Assets / Equity
fn calculate_equity_multiplier(data: &BTreeMap<String, f64>) -> KpiResult {
    ratio_on_equity(get_total_assets(data), get_total_equity(data))
}

// Long-term Debt to Equity: Long-term debt / Equity
fn calculate_long_term_debt_to_equity(data: &BTreeMap<String, f64>) -> KpiResult {
    ratio_on_equity(
        get_sum(data, positions::LONG_TERM_DEBT),
        get_total_equity(data),
    )
}

// Intangible Assets Ratio: Intangible Assets / Total Assets
fn calculate_intangible_assets_ratio(data: &BTreeMap<String, f64>) -> KpiResult {
    ratio(
        get_sum(data, positions::INTANGIBLE_ASSETS),
        get_total_assets(data),
        "Il totale attivo è pari a zero: il rapporto non si può calcolare.",
    )
}

// Financial Assets Ratio: (Fixed + current financial assets) / Total Assets
fn calculate_financial_assets_ratio(data: &BTreeMap<String, f64>) -> KpiResult {
    let financial_assets = get_sum(data, positions::FINANCIAL_FIXED_ASSETS)
        + get_sum(data, positions::CURRENT_FINANCIAL_ASSETS);

    ratio(
        financial_assets,
        get_total_assets(data),
        "Il totale attivo è pari a zero: il rapporto non si può calcolare.",
    )
}

// Non-current Assets Coverage: (Equity + consolidated liabilities) / Fixed assets (AF)
fn calculate_non_current_assets_coverage(data: &BTreeMap<String, f64>) -> KpiResult {
    // Fonti stabili = patrimonio netto + passività consolidate (fondi e TFR
    // considerati interamente oltre 12 mesi + tutti i debiti oltre 12 mesi).
    let equity = get_total_equity(data);
    let stable_sources = equity + get_sum(data, positions::CONSOLIDATED_LIABILITIES);

    warn_if(
        ratio(
            stable_sources,
            get_sum(data, positions::FIXED_ASSETS),
            "L'attivo fisso è pari a zero: il rapporto non si può calcolare.",
        ),
        equity < 0.0,
        NEGATIVE_EQUITY_WARNING,
    )
}

// Net Working Capital Ratio: Working Capital / Total Assets
fn calculate_net_working_capital_ratio(data: &BTreeMap<String, f64>) -> KpiResult {
    let working_capital =
        get_sum(data, positions::CURRENT_ASSETS) - get_sum(data, positions::CURRENT_LIABILITIES);

    ratio(
        working_capital,
        get_total_assets(data),
        "Il totale attivo è pari a zero: il rapporto non si può calcolare.",
    )
}

// KPI 18: (D + E) / Equity. Debts and accrued expenses; fondi and TFR excluded.
fn calculate_debt_to_equity_excl_tfr(data: &BTreeMap<String, f64>) -> KpiResult {
    ratio_on_equity(
        get_sum(data, positions::DEBTS_AND_ACCRUALS),
        get_total_equity(data),
    )
}

// KPI 19: (D + E) / Total assets. Debts and accrued expenses; fondi and TFR excluded.
fn calculate_debt_ratio_excl_tfr(data: &BTreeMap<String, f64>) -> KpiResult {
    ratio(
        get_sum(data, positions::DEBTS_AND_ACCRUALS),
        get_total_assets(data),
        "Il totale attivo è pari a zero: il rapporto non si può calcolare.",
    )
}

/// Display form of a KPI value, in Italian notation: ratios with 4 decimals
/// (0,0376 must not read "0,04"), amounts in euro with 2 and thousands dots
/// (620.000,00). Tests compare the raw `f64`, never this.
pub fn format_kpi_value(value: f64, is_ratio: bool) -> String {
    if is_ratio {
        super::amounts::format_decimal_it(value, 4)
    } else {
        super::amounts::format_amount_it(value)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KpiResult {
    pub value: Option<f64>,
    pub status: String,
    pub message: String,
    pub details: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_data() -> BTreeMap<String, f64> {
        (1..=100).map(|i| (i.to_string(), 0.0)).collect()
    }

    fn set(data: &mut BTreeMap<String, f64>, positions: &[&str], value: f64) {
        for position in positions {
            data.insert((*position).to_string(), value);
        }
    }

    fn calculate(key: &str, data: &BTreeMap<String, f64>) -> KpiResult {
        calculate_selected_kpis(data, &[key.to_string()])
            .remove(key)
            .expect("KPI result missing")
    }

    #[test]
    fn current_ratio_calculation() {
        let mut data = empty_data();
        set(&mut data, &positions::CURRENT_ASSETS[..5], 10.0); // 50
        set(&mut data, &positions::CURRENT_LIABILITIES[..4], 5.0); // 20

        assert_eq!(calculate("current_ratio", &data).value, Some(2.5));
    }

    #[test]
    fn current_ratio_division_by_zero() {
        let data = empty_data();
        assert_eq!(calculate("current_ratio", &data).value, None);
    }

    #[test]
    fn quick_ratio_includes_financial_assets_and_cash() {
        let mut data = empty_data();
        data.insert("39".into(), 10.0);
        data.insert("46".into(), 100.0);
        data.insert("49".into(), 40.0);
        data.insert("79".into(), 50.0);

        // (10 + 100 + 40) / 50
        assert_eq!(calculate("quick_ratio", &data).value, Some(3.0));
    }

    #[test]
    fn cash_ratio_calculation() {
        let mut data = empty_data();
        data.insert("49".into(), 30.0);
        data.insert("50".into(), 20.0);
        data.insert("79".into(), 100.0);

        assert_eq!(calculate("cash_ratio", &data).value, Some(0.5));
    }

    #[test]
    fn working_capital_calculation() {
        let mut data = empty_data();
        set(&mut data, &positions::CURRENT_ASSETS[..5], 10.0); // 50
        set(&mut data, &positions::CURRENT_LIABILITIES[..4], 5.0); // 20

        assert_eq!(calculate("working_capital", &data).value, Some(30.0));
    }

    #[test]
    fn asset_rigidity_index_uses_only_real_fixed_assets() {
        let mut data = empty_data();
        data.insert("1".into(), 10.0);
        data.insert("11".into(), 20.0);
        data.insert("26".into(), 5.0);
        data.insert("31".into(), 15.0);
        // A placeholder must not change the numerator.
        data.insert("16".into(), 999.0);

        let result = calculate("asset_rigidity_index", &data);
        assert_eq!(result.value, Some(35.0 / 50.0));
    }

    #[test]
    fn asset_elasticity_index_calculation() {
        let mut data = empty_data();
        data.insert("31".into(), 15.0);
        data.insert("32".into(), 25.0);
        data.insert("1".into(), 60.0);

        assert_eq!(
            calculate("asset_elasticity_index", &data).value,
            Some(40.0 / 100.0)
        );
    }

    #[test]
    fn fixed_asset_coverage_calculation() {
        let mut data = empty_data();
        data.insert("52".into(), 250.0);
        data.insert("1".into(), 100.0);
        data.insert("11".into(), 200.0);
        data.insert("26".into(), 50.0);

        assert_eq!(
            calculate("fixed_asset_coverage_ratio", &data).value,
            Some(250.0 / 350.0)
        );
    }

    #[test]
    fn fixed_asset_coverage_zero_denominator() {
        let mut data = empty_data();
        data.insert("52".into(), 250.0);

        let result = calculate("fixed_asset_coverage_ratio", &data);
        assert_eq!(result.value, None);
        assert_eq!(result.status, STATUS_NOT_AVAILABLE);
    }

    #[test]
    fn negative_or_zero_equity_is_not_meaningful() {
        for equity in [-100.0, 0.0] {
            let mut data = empty_data();
            data.insert("31".into(), 400.0);
            data.insert("73".into(), 500.0);
            data.insert("52".into(), equity);
            for key in [
                "debt_to_equity",
                "equity_multiplier",
                "long_term_debt_to_equity",
                "debt_to_equity_excl_tfr",
            ] {
                let result = calculate(key, &data);
                assert_eq!(result.value, None, "{key}");
                assert_eq!(result.status, STATUS_NOT_MEANINGFUL, "{key}");
            }
        }
    }

    #[test]
    fn negative_equity_adds_a_warning_where_the_value_is_still_shown() {
        let mut data = empty_data();
        data.insert("11".into(), 400.0);
        data.insert("73".into(), 500.0);
        data.insert("52".into(), -100.0);
        for key in [
            "debt_ratio",
            "fixed_asset_coverage_ratio",
            "non_current_assets_coverage",
        ] {
            let result = calculate(key, &data);
            assert!(result.value.is_some(), "{key}");
            assert_eq!(
                result.details.as_deref(),
                Some("Patrimonio netto negativo.")
            );
        }
    }

    #[test]
    fn negative_denominator_is_not_available() {
        let mut data = empty_data();
        data.insert("31".into(), 100.0);
        data.insert("79".into(), -50.0);
        let result = calculate("current_ratio", &data);
        assert_eq!(result.value, None);
        assert_eq!(result.status, STATUS_NOT_AVAILABLE);
    }

    #[test]
    fn tax_social_debt_uses_tax_and_social_payables() {
        let mut data = empty_data();
        data.insert("85".into(), 20.0);
        data.insert("86".into(), 10.0);
        data.insert("31".into(), 500.0);
        // TFR must not be used by this indicator.
        data.insert("100".into(), 999.0);

        assert_eq!(
            calculate("tax_social_debt_on_assets_ratio", &data).value,
            Some(30.0 / 500.0)
        );
    }

    #[test]
    fn tax_social_debt_is_not_available_when_d12_and_d13_are_not_filled_in() {
        let mut data = BTreeMap::new();
        data.insert("31".to_string(), 500.0);

        let result = calculate("tax_social_debt_on_assets_ratio", &data);
        assert_eq!(result.value, None);
        assert_eq!(result.status, STATUS_NOT_AVAILABLE);

        // An explicit zero is a value.
        data.insert("85".to_string(), 0.0);
        assert_eq!(
            calculate("tax_social_debt_on_assets_ratio", &data).value,
            Some(0.0)
        );
    }

    #[test]
    fn tangible_net_worth_calculation() {
        let mut data = empty_data();
        data.insert("52".into(), 250.0);
        data.insert("1".into(), 50.0);
        data.insert("5".into(), 100.0);

        assert_eq!(calculate("tangible_net_worth", &data).value, Some(100.0));
    }

    #[test]
    fn equity_multiplier_calculation() {
        let mut data = empty_data();
        data.insert("31".into(), 1000.0);
        data.insert("11".into(), 500.0);
        data.insert("52".into(), 300.0);

        assert_eq!(
            calculate("equity_multiplier", &data).value,
            Some(1500.0 / 300.0)
        );
    }

    #[test]
    fn long_term_debt_excludes_advances_and_trade_payables() {
        let mut data = empty_data();
        data.insert("70".into(), 100.0);
        data.insert("73".into(), 150.0);
        data.insert("75".into(), 999.0);
        data.insert("76".into(), 999.0);
        data.insert("52".into(), 500.0);

        assert_eq!(
            calculate("long_term_debt_to_equity", &data).value,
            Some(250.0 / 500.0)
        );
    }

    #[test]
    fn intangible_assets_ratio_calculation() {
        let mut data = empty_data();
        data.insert("1".into(), 50.0);
        data.insert("5".into(), 100.0);
        data.insert("31".into(), 200.0);
        data.insert("11".into(), 150.0);

        assert_eq!(
            calculate("intangible_assets_ratio", &data).value,
            Some(150.0 / 500.0)
        );
    }

    #[test]
    fn financial_assets_ratio_includes_fixed_and_current_financial_assets() {
        let mut data = empty_data();
        data.insert("26".into(), 100.0);
        data.insert("46".into(), 50.0);
        data.insert("47".into(), 25.0);
        data.insert("31".into(), 100.0);
        data.insert("1".into(), 125.0);

        assert_eq!(
            calculate("financial_assets_ratio", &data).value,
            Some(175.0 / 400.0)
        );
    }

    #[test]
    fn non_current_assets_coverage_includes_long_term_debt() {
        let mut data = empty_data();
        data.insert("52".into(), 2000.0);
        data.insert("70".into(), 1000.0);
        data.insert("11".into(), 1500.0);

        assert_eq!(
            calculate("non_current_assets_coverage", &data).value,
            Some(2.0)
        );
    }

    #[test]
    fn stable_sources_include_provisions_tfr_and_every_debt_beyond_twelve_months() {
        let mut data = empty_data();
        data.insert("52".into(), 1000.0);
        data.insert("69".into(), 100.0); // fondi
        data.insert("100".into(), 200.0); // TFR
        data.insert("73".into(), 300.0); // banche oltre
        data.insert("76".into(), 400.0); // fornitori oltre
        data.insert("79".into(), 999.0); // current: out
        data.insert("11".into(), 1500.0);
        data.insert("39.NCA".into(), 500.0);

        assert_eq!(
            calculate("non_current_assets_coverage", &data).value,
            Some(2000.0 / 2000.0)
        );
    }

    #[test]
    fn receivables_beyond_twelve_months_are_fixed_assets() {
        let mut data = empty_data();
        data.insert("11".into(), 300.0);
        data.insert("39.NCA".into(), 100.0);
        data.insert("31".into(), 600.0);
        data.insert("52".into(), 200.0);

        assert_eq!(calculate("asset_rigidity_index", &data).value, Some(0.4));
        assert_eq!(
            calculate("fixed_asset_coverage_ratio", &data).value,
            Some(0.5)
        );
    }

    #[test]
    fn accrued_income_and_prepayments_are_current_except_the_part_beyond_twelve_months() {
        let mut data = empty_data();
        data.insert("31".into(), 100.0);
        data.insert("51".into(), 50.0);
        data.insert("51.NCA".into(), 30.0);
        data.insert("79".into(), 60.0);
        data.insert("88".into(), 15.0);
        data.insert("88.NCA".into(), 25.0);

        // (100 + 50) / (60 + 15): the parts beyond 12 months stay out.
        assert_eq!(calculate("current_ratio", &data).value, Some(2.0));
        assert_eq!(calculate("working_capital", &data).value, Some(75.0));
        assert_eq!(
            calculate("asset_rigidity_index", &data).value,
            Some(30.0 / 180.0)
        );
        // 88.NCA is a stable source.
        assert_eq!(
            calculate("non_current_assets_coverage", &data).value,
            Some(25.0 / 30.0)
        );
    }

    #[test]
    fn fixed_financial_receivables_within_twelve_months_are_current_but_stay_financial() {
        let mut data = empty_data();
        data.insert("B3.2".into(), 30.0);
        data.insert("B3.2.NCA".into(), 70.0);
        data.insert("26".into(), 100.0);
        data.insert("31".into(), 200.0);
        data.insert("79".into(), 115.0);

        // Current assets = 200 + 30; fixed = 100 + 70; financial = 100 + 30 + 70.
        assert_eq!(calculate("current_ratio", &data).value, Some(2.0));
        assert_eq!(calculate("quick_ratio", &data).value, Some(30.0 / 115.0));
        assert_eq!(
            calculate("asset_rigidity_index", &data).value,
            Some(170.0 / 400.0)
        );
        assert_eq!(calculate("financial_assets_ratio", &data).value, Some(0.5));
    }

    #[test]
    fn called_shareholder_credits_are_current_and_uncalled_are_fixed() {
        let mut data = empty_data();
        data.insert("A.RICH".into(), 40.0);
        data.insert("A.NRICH".into(), 60.0);
        data.insert("79".into(), 20.0);

        assert_eq!(calculate("current_ratio", &data).value, Some(2.0));
        assert_eq!(calculate("asset_rigidity_index", &data).value, Some(0.6));
    }

    #[test]
    fn tax_debts_beyond_twelve_months_count_for_kpi_10_but_are_not_current() {
        let mut data = empty_data();
        data.insert("85".into(), 60.0);
        data.insert("85.NCL".into(), 40.0);
        data.insert("86.NCL".into(), 50.0);
        data.insert("70.CL".into(), 40.0);
        data.insert("31".into(), 1000.0);

        assert_eq!(
            calculate("tax_social_debt_on_assets_ratio", &data).value,
            Some(0.15)
        );
        // Current liabilities = 60 + 40 (bond due within 12 months).
        assert_eq!(calculate("current_ratio", &data).value, Some(10.0));
        assert_eq!(calculate("debt_ratio", &data).value, Some(0.19));
    }

    #[test]
    fn net_working_capital_ratio_calculation() {
        let mut data = empty_data();
        data.insert("31".into(), 1500.0);
        data.insert("79".into(), 500.0);
        data.insert("11".into(), 500.0);

        assert_eq!(
            calculate("net_working_capital_ratio", &data).value,
            Some(0.5)
        );
    }

    #[test]
    fn debt_to_equity_excluding_tfr() {
        let mut data = empty_data();
        data.insert("70".into(), 600.0);
        data.insert("100".into(), 100.0);
        data.insert("52".into(), 500.0);

        assert_eq!(calculate("debt_to_equity_excl_tfr", &data).value, Some(1.2));
        assert_eq!(
            calculate("debt_to_equity", &data).value,
            Some(700.0 / 500.0)
        );
    }

    #[test]
    fn debt_ratio_excluding_tfr() {
        let mut data = empty_data();
        data.insert("70".into(), 600.0);
        data.insert("100".into(), 100.0);
        data.insert("31".into(), 1000.0);

        assert_eq!(calculate("debt_ratio_excl_tfr", &data).value, Some(0.6));
    }

    #[test]
    fn kpi_18_and_19_use_debts_and_accruals_without_provisions_and_tfr() {
        let mut data = empty_data();
        data.insert("73".into(), 300.0); // D oltre
        data.insert("79".into(), 250.0); // D entro
        data.insert("88".into(), 50.0); // E
        data.insert("69".into(), 999.0); // fondi: out
        data.insert("100".into(), 999.0); // TFR: out
        data.insert("52".into(), 500.0);
        data.insert("31".into(), 2000.0);

        assert_eq!(calculate("debt_to_equity_excl_tfr", &data).value, Some(1.2));
        assert_eq!(calculate("debt_ratio_excl_tfr", &data).value, Some(0.3));
    }

    #[test]
    fn total_assets_include_prepaid_expenses() {
        let mut data = empty_data();
        data.insert("31".into(), 100.0);
        data.insert("51".into(), 100.0);
        data.insert("70".into(), 100.0);

        assert_eq!(calculate("debt_ratio", &data).value, Some(0.5));
    }

    #[test]
    fn total_assets_include_non_current_receivables() {
        let mut data = empty_data();
        data.insert("31".into(), 100.0);
        data.insert("39.NCA".into(), 100.0);
        data.insert("70".into(), 100.0);

        assert_eq!(calculate("debt_ratio", &data).value, Some(0.5));
    }

    #[test]
    fn balance_check_includes_non_current_receivables() {
        let mut data = empty_data();
        data.insert("39.NCA".into(), 100.0);
        data.insert("52".into(), 100.0);

        assert!(validate_balance_sheet(&data).valid);
    }

    #[test]
    fn balance_sheet_validation() {
        let mut data = empty_data();
        data.insert("31".into(), 100.0);
        data.insert("52".into(), 60.0);
        data.insert("70".into(), 40.0);

        let check = validate_balance_sheet(&data);
        assert!(check.valid);
        assert_eq!(check.assets, 100.0);
        assert_eq!(check.liabilities_equity, 100.0);

        data.insert("52".into(), 50.0);
        assert!(!validate_balance_sheet(&data).valid);
    }

    #[test]
    fn treasury_shares_reserve_is_subtracted_whatever_sign_is_typed() {
        for typed in [40.0, -40.0] {
            let mut data = empty_data();
            data.insert("31".into(), 160.0);
            data.insert("52".into(), 200.0);
            data.insert("66".into(), typed);

            assert_eq!(get_total_equity(&data), 160.0);
            assert_eq!(calculate("tangible_net_worth", &data).value, Some(160.0));
            let check = validate_balance_sheet(&data);
            assert!(check.valid, "{check:?}");
        }
    }

    #[test]
    fn ratios_are_displayed_with_four_decimals_and_amounts_with_two() {
        assert_eq!(format_kpi_value(0.037_649_88, true), "0,0376");
        assert_eq!(format_kpi_value(2.5, true), "2,5000");
        assert_eq!(format_kpi_value(620_000.0, false), "620.000,00");
        assert_eq!(format_kpi_value(-355_000.0, false), "-355.000,00");
    }

    #[test]
    fn balance_check_compares_cents() {
        for (assets, sources, valid) in [
            (100.02, 100.01, false),
            (100.01, 100.0, false),
            (100.0, 100.01, false),
            (100.01, 100.01, true),
            (4_170_000.01, 4_170_000.02, false),
        ] {
            let data = BTreeMap::from([("49".to_string(), assets), ("79".to_string(), sources)]);
            assert_eq!(
                validate_balance_sheet(&data).valid,
                valid,
                "{assets} / {sources}"
            );
        }

        // Binary noise of the sum is not a difference: 0.1 + 0.2 != 0.3.
        let data = BTreeMap::from([
            ("49".to_string(), 0.1),
            ("50".to_string(), 0.2),
            ("79".to_string(), 0.3),
        ]);
        let check = validate_balance_sheet(&data);
        assert_ne!(check.assets, check.liabilities_equity);
        assert!(check.valid);
    }

    #[test]
    fn balance_check_ignores_what_the_kpis_ignore() {
        // Position 36 was a form field ("Rimanenze 36") read by no KPI.
        let mut data = empty_data();
        data.insert("36".into(), 100.0);
        data.insert("52".into(), 100.0);

        let check = validate_balance_sheet(&data);
        assert!(!check.valid);
        assert_eq!(check.assets, 0.0);
    }

    #[test]
    fn user_is_told_when_the_sign_of_the_treasury_reserve_is_normalised() {
        let mut data = empty_data();
        data.insert("66".into(), 40.0);
        let notes = input_notes(&data);
        assert_eq!(notes.len(), 1);
        assert!(notes[0].contains("segno è stato normalizzato"));

        data.insert("66".into(), -40.0);
        assert!(input_notes(&data).is_empty());

        data.insert("31".into(), -1.0);
        assert!(input_notes(&data)[0].contains("31"));
    }

    #[test]
    fn unknown_kpi_returns_error() {
        let data = empty_data();
        let result = calculate("does_not_exist", &data);
        assert_eq!(result.status, "error");
        assert_eq!(result.value, None);
    }
}
