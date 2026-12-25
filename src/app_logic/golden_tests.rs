//! Golden cases and invariants.
//!
//! `tests/golden/cases.json` holds five balance sheets whose 19 expected KPI
//! values were derived independently of this code (see
//! `docs/kpi/golden-cases.md`). The inputs are art. 2424 c.c. line codes; the
//! table [`LINE_TO_POSITION`] loads each line into one position of the code
//! (kept in sync with `tests/golden/mapping.json`).

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::calculator::{calculate_selected_kpis, validate_balance_sheet};
use super::positions;

const CASES_JSON: &str = include_str!("../../tests/golden/cases.json");

/// Comparison tolerance for ratios (golden values are rounded to 4 decimals).
const RATIO_TOLERANCE: f64 = 0.00005;
/// Comparison tolerance for amounts in euro.
const AMOUNT_TOLERANCE: f64 = 0.5;

/// KPI number (as in `cases.json`) -> code key.
const KPI_KEYS: [&str; 19] = [
    "current_ratio",
    "quick_ratio",
    "cash_ratio",
    "debt_to_equity",
    "debt_ratio",
    "working_capital",
    "asset_rigidity_index",
    "asset_elasticity_index",
    "fixed_asset_coverage_ratio",
    "tax_social_debt_on_assets_ratio",
    "tangible_net_worth",
    "equity_multiplier",
    "long_term_debt_to_equity",
    "intangible_assets_ratio",
    "financial_assets_ratio",
    "non_current_assets_coverage",
    "net_working_capital_ratio",
    "debt_to_equity_excl_tfr",
    "debt_ratio_excl_tfr",
];

/// KPIs expressed as an amount in euro (all the others are pure ratios).
const AMOUNT_KPIS: [usize; 2] = [6, 11];

/// Art. 2424 line code -> position that receives the whole amount.
/// `Att.B.III`, `Att.B.III.entro`, `Pas.D.entro`, `Pas.D.oltre`, `Pas.D.12` and
/// `Pas.D.13`
/// are handled in [`build_input`] because they are totals with "di cui".
const LINE_TO_POSITION: &[(&str, &str)] = &[
    // Deriver default: crediti verso soci all current (always 0 in the cases).
    ("Att.A", "A.RICH"),
    ("Pas.A.VII", "59"),
    ("Att.B.I", "7"),
    ("Att.B.II", "11"),
    ("Att.C.I", "31"),
    ("Att.C.II.entro", "39"),
    ("Att.C.II.oltre", "39.NCA"),
    ("Att.C.III", "47"),
    ("Att.C.IV", "49"),
    ("Att.D", "51"),
    ("Pas.A.I", "52"),
    ("Pas.A.II", "54"),
    ("Pas.A.III", "55"),
    ("Pas.A.IV", "56"),
    ("Pas.A.V", "57"),
    ("Pas.A.VI", "58"),
    ("Pas.A.VIII", "64"),
    ("Pas.A.IX", "65"),
    ("Pas.A.X", "66"),
    ("Pas.B", "69"),
    ("Pas.C", "100"),
    ("Pas.E", "88"),
];

/// Position that receives `Att.B.III.entro` (crediti immobilizzati entro 12
/// mesi). `None` = the code has no such position: the amount stays inside the
/// B.III total.
const B_III_ENTRO_POSITION: Option<&str> = Some("B3.2");

/// Golden values the code does not reproduce, with the reason. Every entry is
/// asserted in an `#[ignore]` test below; everything else must match.
// KNOWN_OPEN_BEGIN
const KNOWN_OPEN: &[(&str, usize, &str)] = &[
    ("a_ordinario_sano", 2, "F9 definitional choice: the quick ratio keeps ratei e risconti attivi out (golden alternative 'senza ratei e risconti attivi' is asserted in quick_ratio_matches_documented_alternative)"),
    ("b_crisi_pn_negativo", 2, "F9 definitional choice: the quick ratio keeps ratei e risconti attivi out (golden alternative 'senza ratei e risconti attivi' is asserted in quick_ratio_matches_documented_alternative)"),
    ("d_abbreviato", 2, "F9 definitional choice: the quick ratio keeps ratei e risconti attivi out (golden alternative 'senza ratei e risconti attivi' is asserted in quick_ratio_matches_documented_alternative)"),
];
// KNOWN_OPEN_END

struct Case {
    id: String,
    inputs: BTreeMap<String, Option<f64>>,
    expected: BTreeMap<usize, Option<f64>>,
    quick_ratio_without_accruals: Option<f64>,
    total_assets: f64,
    equity: f64,
}

fn cases() -> Vec<Case> {
    let root: Value = serde_json::from_str(CASES_JSON).expect("cases.json is valid JSON");
    root["cases"]
        .as_array()
        .expect("cases array")
        .iter()
        .map(|case| {
            let inputs = case["inputs"]
                .as_object()
                .expect("inputs")
                .iter()
                .map(|(code, value)| (code.clone(), value.as_f64()))
                .collect();
            let expected = case["expected"]
                .as_object()
                .expect("expected")
                .iter()
                .map(|(number, entry)| {
                    (
                        number.parse::<usize>().expect("KPI number"),
                        entry["value"].as_f64(),
                    )
                })
                .collect();
            let quick_ratio_without_accruals = case["expected"]["2"]["alternatives"]
                ["senza ratei e risconti attivi (D) al numeratore"]
                .as_f64();
            Case {
                id: case["id"].as_str().expect("id").to_string(),
                inputs,
                expected,
                quick_ratio_without_accruals,
                total_assets: case["totals"]["totale_attivo"].as_f64().expect("total"),
                equity: case["totals"]["patrimonio_netto"].as_f64().expect("equity"),
            }
        })
        .collect()
}

/// Builds the calculator input from the art. 2424 line codes of a golden case.
/// `null` inputs are left out (= field not filled in).
fn build_input(case: &Case) -> BTreeMap<String, f64> {
    let mut data = BTreeMap::new();
    let line = |code: &str| case.inputs.get(code).copied().flatten();

    for (code, position) in LINE_TO_POSITION {
        if let Some(value) = line(code) {
            data.insert((*position).to_string(), value);
        }
    }
    // B.III total with its "di cui entro 12 mesi".
    let b_iii = line("Att.B.III").unwrap_or(0.0);
    let b_iii_entro = line("Att.B.III.entro").unwrap_or(0.0);
    match B_III_ENTRO_POSITION {
        Some(position) => {
            data.insert("30".to_string(), b_iii - b_iii_entro);
            data.insert(position.to_string(), b_iii_entro);
        }
        None => {
            data.insert("30".to_string(), b_iii);
        }
    }

    // D.12 and D.13 are "di cui" of class D (entro + oltre): they go to their
    // own positions, the rest of the debts within 12 months to position 79 and
    // the rest of the debts beyond 12 months to position 73 (banche oltre).
    let d_12 = line("Pas.D.12");
    let d_13 = line("Pas.D.13");
    let (d_12_beyond, d_13_beyond) = tax_social_beyond(&case.id);
    let mut d_entro_rest = line("Pas.D.entro").unwrap_or(0.0);
    let mut d_oltre_rest = line("Pas.D.oltre").unwrap_or(0.0);
    for (total, beyond, within_position, beyond_position) in [
        (d_12, d_12_beyond, "85", "85.NCL"),
        (d_13, d_13_beyond, "86", "86.NCL"),
    ] {
        match total {
            Some(total) => {
                data.insert(within_position.to_string(), total - beyond);
                data.insert(beyond_position.to_string(), beyond);
                d_entro_rest -= total - beyond;
                d_oltre_rest -= beyond;
            }
            None => assert_eq!(beyond, 0.0, "{}: split without a total", case.id),
        }
    }
    assert!(d_entro_rest >= 0.0 && d_oltre_rest >= 0.0, "{}", case.id);
    data.insert("79".to_string(), d_entro_rest);
    data.insert("73".to_string(), d_oltre_rest);

    data
}

/// Parts of D.12 and D.13 due beyond 12 months. `cases.json` gives D.12 and
/// D.13 only as totals; the split is stated in the case `description` (case b:
/// "debiti tributari 230.000 (190.000 entro + 40.000 oltre 12 mesi,
/// rateizzati)"). [`tax_social_split_matches_the_case_description`] ties this
/// table to that text.
const TAX_SOCIAL_BEYOND_12_MONTHS: &[(&str, f64, f64)] = &[("b_crisi_pn_negativo", 40_000.0, 0.0)];

fn tax_social_beyond(case_id: &str) -> (f64, f64) {
    TAX_SOCIAL_BEYOND_12_MONTHS
        .iter()
        .find(|(id, _, _)| *id == case_id)
        .map_or((0.0, 0.0), |(_, d_12, d_13)| (*d_12, *d_13))
}

fn computed(case: &Case) -> BTreeMap<usize, Option<f64>> {
    let data = build_input(case);
    let keys: Vec<String> = KPI_KEYS.iter().map(|key| (*key).to_string()).collect();
    let results = calculate_selected_kpis(&data, &keys);
    KPI_KEYS
        .iter()
        .enumerate()
        .map(|(index, key)| (index + 1, results[*key].value))
        .collect()
}

fn matches(number: usize, expected: Option<f64>, actual: Option<f64>) -> bool {
    let tolerance = if AMOUNT_KPIS.contains(&number) {
        AMOUNT_TOLERANCE
    } else {
        RATIO_TOLERANCE
    };
    match (expected, actual) {
        (None, None) => true,
        // Raw f64 against the golden value rounded to 4 decimals.
        (Some(expected), Some(actual)) => (expected - actual).abs() <= tolerance + 1e-9,
        _ => false,
    }
}

fn is_known_open(case_id: &str, number: usize) -> bool {
    KNOWN_OPEN
        .iter()
        .any(|(id, kpi, _)| *id == case_id && *kpi == number)
}

#[test]
fn tax_social_split_matches_the_case_description() {
    let root: Value = serde_json::from_str(CASES_JSON).unwrap();
    let case_b = root["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["id"] == "b_crisi_pn_negativo")
        .unwrap();
    let description = case_b["description"].as_str().unwrap();
    assert!(description.contains("190.000 entro + 40.000 oltre 12 mesi"));
    assert!(description.contains("previdenziali 120.000 (entro)"));
    // No other case states a part of D.12 / D.13 beyond 12 months.
    assert_eq!(TAX_SOCIAL_BEYOND_12_MONTHS.len(), 1);
}

/// Case b with the tax debt in instalments in its own position: 190,000 in 85,
/// 40,000 in 85.NCL (consolidated, in the KPI 10 numerator, not current, not
/// in the KPI 13 numerator), the other 140,000 of D oltre in 73.
#[test]
fn case_b_places_the_tax_debt_beyond_twelve_months_in_its_own_position() {
    let case = cases()
        .into_iter()
        .find(|case| case.id == "b_crisi_pn_negativo")
        .unwrap();
    let data = build_input(&case);
    assert_eq!(data["85"], 190_000.0);
    assert_eq!(data["85.NCL"], 40_000.0);
    assert_eq!(data["86"], 120_000.0);
    assert_eq!(data["73"], 140_000.0);
    assert_eq!(sum(&data, positions::CURRENT_LIABILITIES), 850_000.0);
    assert_eq!(sum(&data, positions::CONSOLIDATED_LIABILITIES), 355_000.0);
    assert_eq!(sum(&data, positions::LONG_TERM_DEBT), 140_000.0);
}

#[test]
fn golden_file_has_five_cases_with_nineteen_values() {
    let cases = cases();
    assert_eq!(cases.len(), 5);
    for case in &cases {
        assert_eq!(case.expected.len(), 19, "{}", case.id);
    }
}

#[test]
fn golden_cases_reproduce_expected_values() {
    let mut failures = Vec::new();
    let mut reproduced = 0;
    for case in cases() {
        let actual = computed(&case);
        for (number, expected) in &case.expected {
            let same = matches(*number, *expected, actual[number]);
            let open = is_known_open(&case.id, *number);
            if same {
                reproduced += 1;
            } else {
                // Machine-readable line, shown with `--nocapture`.
                println!(
                    "OPEN {} {number} {expected:?} {:?}",
                    case.id, actual[number]
                );
            }
            if same && open {
                failures.push(format!(
                    "{} KPI {number}: listed in KNOWN_OPEN but now reproduced",
                    case.id
                ));
            } else if !same && !open {
                failures.push(format!(
                    "{} KPI {number} ({}): expected {expected:?}, got {:?}",
                    case.id,
                    KPI_KEYS[number - 1],
                    actual[number]
                ));
            }
        }
    }
    println!("golden values reproduced: {reproduced} of 95");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert_eq!(reproduced + KNOWN_OPEN.len(), 95);
}

/// KPI 2 keeps ratei e risconti attivi out of the numerator (documented
/// choice, finding F9): the code must equal the golden alternative "senza
/// ratei e risconti attivi (D) al numeratore".
#[test]
fn quick_ratio_matches_documented_alternative() {
    for case in cases() {
        // Until B.III.entro has a position, case a differs by that amount.
        let b_iii_entro = case.inputs["Att.B.III.entro"].unwrap_or(0.0);
        if B_III_ENTRO_POSITION.is_none() && b_iii_entro != 0.0 {
            continue;
        }
        let actual = computed(&case)[&2];
        assert!(
            matches(2, case.quick_ratio_without_accruals, actual),
            "{}: expected {:?}, got {actual:?}",
            case.id,
            case.quick_ratio_without_accruals
        );
    }
}

#[test]
#[ignore = "KPI 2, cases a, b, d: the golden value puts ratei e risconti attivi in the quick-ratio numerator; the code keeps them out by documented decision (F9, fix 11). Expected to fail until the owner changes the decision or the golden value"]
fn golden_quick_ratio_with_accruals_in_the_numerator_is_an_open_question() {
    let mut failures = Vec::new();
    for case in cases() {
        let actual = computed(&case);
        for (id, number, reason) in KNOWN_OPEN {
            if *id == case.id && !matches(*number, case.expected[number], actual[number]) {
                failures.push(format!(
                    "{id} KPI {number}: expected {:?}, got {:?} — {reason}",
                    case.expected[number], actual[number]
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn golden_inputs_balance_with_the_totals_the_kpis_use() {
    for case in cases() {
        let data = build_input(&case);
        let check = validate_balance_sheet(&data);
        assert!(check.valid, "{}: {check:?}", case.id);
        assert_eq!(check.assets, case.total_assets, "{}", case.id);
    }
}

/// A deterministic, non-trivial input: every known position gets a distinct
/// positive amount.
fn dense_input() -> BTreeMap<String, f64> {
    let mut data = BTreeMap::new();
    let all = positions::TOTAL_ASSETS
        .iter()
        .chain(positions::TOTAL_EQUITY)
        .chain(positions::TOTAL_LIABILITIES);
    for (index, position) in all.enumerate() {
        data.insert((*position).to_string(), 1000.0 + 37.0 * index as f64);
    }
    data
}

fn kpi(data: &BTreeMap<String, f64>, key: &str) -> Option<f64> {
    calculate_selected_kpis(data, &[key.to_string()])[key].value
}

fn close(left: f64, right: f64) -> bool {
    (left - right).abs() < 1e-9
}

#[test]
fn working_capital_incidence_is_working_capital_over_total_assets() {
    let data = dense_input();
    let total_assets: f64 = positions::TOTAL_ASSETS.iter().map(|p| data[*p]).sum();
    let incidence = kpi(&data, "net_working_capital_ratio").unwrap();
    let working_capital = kpi(&data, "working_capital").unwrap();
    assert!(close(incidence, working_capital / total_assets));
}

#[test]
fn equity_multiplier_is_one_plus_debt_to_equity_when_balanced() {
    for case in cases() {
        let data = build_input(&case);
        let multiplier = kpi(&data, "equity_multiplier");
        let debt_to_equity = kpi(&data, "debt_to_equity");
        match (multiplier, debt_to_equity) {
            (Some(multiplier), Some(debt_to_equity)) => {
                assert!(close(multiplier, 1.0 + debt_to_equity), "{}", case.id)
            }
            (None, None) => {}
            other => panic!("{}: defined on one side only: {other:?}", case.id),
        }
        let _ = case.equity;
    }
}

fn set(positions: &[&str]) -> BTreeSet<String> {
    positions.iter().map(|p| (*p).to_string()).collect()
}

/// Every asset position is in exactly one of current / fixed assets; every
/// liability position in exactly one of current / consolidated liabilities.
#[test]
fn each_position_is_counted_in_exactly_one_class() {
    for (left, right, total) in [
        (
            positions::CURRENT_ASSETS,
            positions::FIXED_ASSETS,
            positions::TOTAL_ASSETS,
        ),
        (
            positions::CURRENT_LIABILITIES,
            positions::CONSOLIDATED_LIABILITIES,
            positions::TOTAL_LIABILITIES,
        ),
    ] {
        assert_eq!(left.len() + right.len(), total.len(), "overlap or gap");
        let union: BTreeSet<String> = set(left).union(&set(right)).cloned().collect();
        assert_eq!(union, set(total));
        assert_eq!(set(total).len(), total.len(), "duplicate in total");
    }
}

#[test]
fn rigidity_plus_elasticity_is_one() {
    let data = dense_input();
    let rigidity = kpi(&data, "asset_rigidity_index").unwrap();
    let elasticity = kpi(&data, "asset_elasticity_index").unwrap();
    assert!(close(rigidity + elasticity, 1.0));
    for case in cases() {
        let data = build_input(&case);
        if let (Some(rigidity), Some(elasticity)) = (
            kpi(&data, "asset_rigidity_index"),
            kpi(&data, "asset_elasticity_index"),
        ) {
            assert!(close(rigidity + elasticity, 1.0), "{}", case.id);
        }
    }
}

/// Structural identity: stable sources cover the fixed assets exactly when
/// working capital is not negative (balanced statements only).
#[test]
fn coverage_of_fixed_assets_is_at_least_one_iff_working_capital_is_not_negative() {
    for case in cases() {
        let data = build_input(&case);
        let working_capital = kpi(&data, "working_capital").unwrap();
        if let Some(coverage) = kpi(&data, "non_current_assets_coverage") {
            assert_eq!(coverage >= 1.0, working_capital >= 0.0, "{}", case.id);
        }
    }
}

fn sum(data: &BTreeMap<String, f64>, positions: &[&str]) -> f64 {
    positions
        .iter()
        .map(|p| data.get(*p).copied().unwrap_or(0.0))
        .sum()
}

/// The balance check uses exactly the totals the KPIs use, and one more euro
/// in any single position moves exactly one class and the check by one euro.
#[test]
fn balance_check_and_classes_move_together_for_every_position() {
    let base = dense_input();
    let check = validate_balance_sheet(&base);
    assert!(close(check.assets, sum(&base, positions::TOTAL_ASSETS)));
    let debt_ratio = kpi(&base, "debt_ratio").unwrap();
    assert!(close(
        debt_ratio,
        sum(&base, positions::TOTAL_LIABILITIES) / check.assets
    ));

    let classes: [&[&str]; 5] = [
        positions::CURRENT_ASSETS,
        positions::FIXED_ASSETS,
        positions::CURRENT_LIABILITIES,
        positions::CONSOLIDATED_LIABILITIES,
        positions::TOTAL_EQUITY,
    ];
    for position in base.keys() {
        let mut data = base.clone();
        *data.get_mut(position).unwrap() += 1.0;
        let moved: Vec<f64> = classes
            .iter()
            .map(|class| sum(&data, class) - sum(&base, class))
            .collect();
        let changed = moved.iter().filter(|delta| !close(**delta, 0.0)).count();
        assert_eq!(changed, 1, "position {position} moves {changed} classes");

        let after = validate_balance_sheet(&data);
        let delta =
            (after.assets - check.assets) + (after.liabilities_equity - check.liabilities_equity);
        // Position 66 is subtracted: one more euro lowers equity by one.
        let expected = if position == positions::TREASURY_SHARES_RESERVE {
            -1.0
        } else {
            1.0
        };
        assert!(
            close(delta, expected),
            "position {position}: check moved by {delta}"
        );
    }
}

#[test]
fn no_position_is_in_two_asset_or_liability_classes() {
    let groups: [&[&str]; 3] = [
        positions::TOTAL_ASSETS,
        positions::TOTAL_EQUITY,
        positions::TOTAL_LIABILITIES,
    ];
    let mut seen = BTreeSet::new();
    for group in groups {
        for position in group {
            assert!(seen.insert(*position), "position {position} listed twice");
        }
    }
}
