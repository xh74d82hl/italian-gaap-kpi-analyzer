//! Property tests for the KPI engine, without any extra dependency.
//!
//! A splitmix64 generator with a fixed seed builds [`CASES`] balance sheets
//! (see [`Kind`] for the mix). Every failure message carries the seed, the case
//! index and the non-zero input, so a case can be replayed with
//! `generate(index)`.
//!
//! Exactness: every generated amount is a whole number of euro (or of 1/64 of
//! a euro for the "small" kind), far below 2^53. Sums and differences of such
//! amounts are exact in `f64`, which is what makes the properties below
//! provable and not merely "true up to rounding".

use std::collections::BTreeMap;
use std::panic::{catch_unwind, AssertUnwindSafe};

use super::calculator::{
    calculate_selected_kpis, input_notes, validate_balance_sheet, BalanceCheck, KpiResult,
    STATUS_NOT_AVAILABLE, STATUS_NOT_MEANINGFUL, STATUS_OK,
};
use super::positions;

/// Fixed seed: failures are reproducible.
pub(super) const SEED: u64 = 0x2026_1224_C0FF_EE11;
/// Number of generated balance sheets (300 per kind).
const CASES: u64 = 2400;
const _: () = assert!(CASES >= 2000);

const ALL_KPIS: [&str; 19] = [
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
/// KPIs expressed in euro; all the others are pure ratios.
const AMOUNT_KPIS: [&str; 2] = ["working_capital", "tangible_net_worth"];
/// Ratios with equity as denominator: "n.s." when equity <= 0.
const EQUITY_RATIOS: [&str; 4] = [
    "debt_to_equity",
    "equity_multiplier",
    "long_term_debt_to_equity",
    "debt_to_equity_excl_tfr",
];
const LIQUIDITY_RATIOS: [&str; 3] = ["current_ratio", "quick_ratio", "cash_ratio"];
/// Ratios with total assets as denominator: "n.d." when total assets == 0.
const ON_TOTAL_ASSETS: [&str; 7] = [
    "debt_ratio",
    "asset_rigidity_index",
    "asset_elasticity_index",
    "intangible_assets_ratio",
    "financial_assets_ratio",
    "net_working_capital_ratio",
    "debt_ratio_excl_tfr",
];
const ON_FIXED_ASSETS: [&str; 2] = ["fixed_asset_coverage_ratio", "non_current_assets_coverage"];

/// splitmix64: tiny, deterministic, good enough to spread test inputs.
pub(super) struct Rng(u64);

impl Rng {
    pub(super) fn for_case(index: u64) -> Self {
        Rng(SEED ^ index.wrapping_mul(0x9E37_79B9_7F4A_7C15))
    }

    pub(super) fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub(super) fn below(&mut self, bound: u64) -> u64 {
        self.next() % bound
    }

    pub(super) fn chance(&mut self, percent: u64) -> bool {
        self.below(100) < percent
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    /// Most positions filled, amounts up to 2 million, balanced.
    Ordinary,
    /// Most amounts are zero; one case in 5 of this kind is entirely zero.
    Zeros,
    /// Amounts up to 10 billion.
    Large,
    /// Amounts in 1/64 of a euro, up to 64 euro.
    Small,
    /// Liabilities three times larger, losses carried forward: equity is
    /// usually negative; one case in 4 of this kind has equity exactly zero.
    NegativeEquity,
    /// Only one position in four is filled in (missing keys, not zeros).
    Sparse,
    /// Position 66 typed with a positive sign.
    SignError,
    /// Not balanced: no plug in position 65.
    Unbalanced,
}

const KINDS: [Kind; 8] = [
    Kind::Ordinary,
    Kind::Zeros,
    Kind::Large,
    Kind::Small,
    Kind::NegativeEquity,
    Kind::Sparse,
    Kind::SignError,
    Kind::Unbalanced,
];

fn amount(rng: &mut Rng, kind: Kind) -> f64 {
    let zero_chance = if kind == Kind::Zeros { 60 } else { 10 };
    if rng.chance(zero_chance) {
        return 0.0;
    }
    match kind {
        Kind::Large => rng.below(10_000_000_001) as f64,
        Kind::Small => rng.below(4097) as f64 / 64.0,
        _ => rng.below(2_000_001) as f64,
    }
}

/// Optional "di cui oltre / entro" fields (string ids with a suffix).
fn is_optional_split(position: &str) -> bool {
    position.ends_with(".NCA") || position.ends_with(".NCL") || position.ends_with(".CL")
}

fn sum(data: &BTreeMap<String, f64>, positions: &[&str]) -> f64 {
    positions
        .iter()
        .map(|p| data.get(*p).copied().unwrap_or(0.0))
        .sum()
}

/// Equity as defined in docs/kpi/definitions.md: A.I-A.IX signed, minus |A.X|.
fn equity(data: &BTreeMap<String, f64>) -> f64 {
    positions::TOTAL_EQUITY
        .iter()
        .map(|p| {
            let value = data.get(*p).copied().unwrap_or(0.0);
            if *p == positions::TREASURY_SHARES_RESERVE {
                -value.abs()
            } else {
                value
            }
        })
        .sum()
}

fn add(data: &mut BTreeMap<String, f64>, position: &str, delta: f64) {
    *data.entry(position.to_string()).or_insert(0.0) += delta;
}

/// Builds case `index`. Returns the kind, the input and whether it balances.
fn generate(index: u64) -> (Kind, BTreeMap<String, f64>, bool) {
    let kind = KINDS[(index % KINDS.len() as u64) as usize];
    let mut rng = Rng::for_case(index);
    let mut data = BTreeMap::new();
    let all_zero = kind == Kind::Zeros && index % 40 == 1;

    let present = |rng: &mut Rng, position: &str| {
        let percent = match (kind, is_optional_split(position)) {
            (Kind::Sparse, _) => 25,
            (_, true) => 50,
            (_, false) => 90,
        };
        rng.chance(percent)
    };

    for position in positions::TOTAL_ASSETS {
        if present(&mut rng, position) {
            let value = if all_zero {
                0.0
            } else {
                amount(&mut rng, kind)
            };
            data.insert((*position).to_string(), value);
        }
    }
    for position in positions::TOTAL_LIABILITIES {
        if present(&mut rng, position) {
            let factor = if kind == Kind::NegativeEquity {
                3.0
            } else {
                1.0
            };
            let value = if all_zero {
                0.0
            } else {
                amount(&mut rng, kind) * factor
            };
            data.insert((*position).to_string(), value);
        }
    }
    if kind == Kind::NegativeEquity && (index / KINDS.len() as u64) % 4 == 0 {
        // Equity exactly zero: make total assets equal to total liabilities.
        let gap = sum(&data, positions::TOTAL_ASSETS) - sum(&data, positions::TOTAL_LIABILITIES);
        if gap > 0.0 {
            add(&mut data, "79", gap);
        } else {
            add(&mut data, "49", -gap);
        }
    }

    for position in ["52", "53", "54", "55", "56", "57", "58"] {
        if present(&mut rng, position) {
            let value = if all_zero {
                0.0
            } else {
                amount(&mut rng, kind)
            };
            data.insert(position.to_string(), value);
        }
    }
    if !all_zero {
        // A.VII and A.VIII are signed lines.
        if rng.chance(30) {
            let value = amount(&mut rng, kind);
            let signed = if rng.chance(50) { -value } else { value };
            data.insert("59".to_string(), signed);
        }
        if rng.chance(70) {
            let value = amount(&mut rng, kind);
            let loss = kind == Kind::NegativeEquity || rng.chance(30);
            data.insert("64".to_string(), if loss { -value } else { value });
        }
        // A.X: negative as the law prints it, or positive (sign error).
        if kind == Kind::SignError {
            data.insert("66".to_string(), amount(&mut rng, kind) + 1.0);
        } else if rng.chance(40) {
            data.insert("66".to_string(), -amount(&mut rng, kind));
        }
    }

    let balanced = kind != Kind::Unbalanced;
    if balanced {
        // Result of the year as the plug: equity = total assets - liabilities.
        let target = sum(&data, positions::TOTAL_ASSETS) - sum(&data, positions::TOTAL_LIABILITIES);
        let plug = target - equity(&data);
        data.insert("65".to_string(), plug);
    } else if !all_zero {
        let value = amount(&mut rng, kind);
        data.insert(
            "65".to_string(),
            if rng.chance(40) { -value } else { value },
        );
    }

    (kind, data, balanced)
}

struct Sheet {
    index: u64,
    kind: Kind,
    balanced: bool,
    data: BTreeMap<String, f64>,
    results: BTreeMap<String, KpiResult>,
    check: BalanceCheck,
    notes: Vec<String>,
}

impl Sheet {
    fn fail(&self, message: &str) -> ! {
        let filled: Vec<String> = self
            .data
            .iter()
            .filter(|(_, value)| **value != 0.0)
            .map(|(position, value)| format!("{position}={value}"))
            .collect();
        panic!(
            "property failed: {message}\nseed {SEED:#x}, case {}, kind {:?}\ninput (non-zero): {}",
            self.index,
            self.kind,
            filled.join(" ")
        );
    }

    fn value(&self, key: &str) -> Option<f64> {
        self.results[key].value
    }

    fn status(&self, key: &str) -> &str {
        &self.results[key].status
    }

    fn sum(&self, positions: &[&str]) -> f64 {
        sum(&self.data, positions)
    }

    fn equity(&self) -> f64 {
        equity(&self.data)
    }

    /// The same sheet with other amounts (same index and kind in messages).
    fn with_data(&self, data: BTreeMap<String, f64>) -> Sheet {
        compute(self.index, self.kind, self.balanced, data)
    }
}

macro_rules! prop {
    ($sheet:expr, $cond:expr, $($arg:tt)+) => {
        // `if cond {} else` (not `!cond`): a NaN comparison must count as a failure.
        if $cond {
        } else {
            $sheet.fail(&format!($($arg)+));
        }
    };
}

/// Runs the engine; a panic inside it is reported with seed and case index.
fn compute(index: u64, kind: Kind, balanced: bool, data: BTreeMap<String, f64>) -> Sheet {
    let keys: Vec<String> = ALL_KPIS.iter().map(|key| (*key).to_string()).collect();
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        (
            calculate_selected_kpis(&data, &keys),
            validate_balance_sheet(&data),
            input_notes(&data),
        )
    }));
    match outcome {
        Ok((results, check, notes)) => Sheet {
            index,
            kind,
            balanced,
            data,
            results,
            check,
            notes,
        },
        Err(_) => {
            panic!("engine panicked: seed {SEED:#x}, case {index}, kind {kind:?}, input {data:?}")
        }
    }
}

fn sheet(index: u64) -> Sheet {
    let (kind, data, balanced) = generate(index);
    compute(index, kind, balanced, data)
}

fn relatively_close(left: f64, right: f64) -> bool {
    (left - right).abs() <= 1e-9 * left.abs().max(right.abs())
}

/// The generator really produces the mix the properties rely on.
#[test]
fn generator_covers_the_documented_mix() {
    let mut negative_equity = 0;
    let mut zero_equity = 0;
    let mut no_current_liabilities = 0;
    let mut no_assets = 0;
    let mut sign_errors = 0;
    let mut tax_fields_empty = 0;
    let mut optional_filled = 0;
    for index in 0..CASES {
        let (_, data, _) = generate(index);
        let eq = equity(&data);
        negative_equity += usize::from(eq < 0.0);
        zero_equity += usize::from(eq == 0.0);
        no_current_liabilities += usize::from(sum(&data, positions::CURRENT_LIABILITIES) == 0.0);
        no_assets += usize::from(sum(&data, positions::TOTAL_ASSETS) == 0.0);
        sign_errors += usize::from(data.get("66").is_some_and(|value| *value > 0.0));
        tax_fields_empty += usize::from(
            !["85", "85.NCL", "86", "86.NCL"]
                .iter()
                .any(|position| data.contains_key(*position)),
        );
        optional_filled += usize::from(
            ["51.NCA", "88.NCA", "85.NCL"]
                .iter()
                .any(|position| data.get(*position).is_some_and(|value| *value > 0.0)),
        );
    }
    assert!(negative_equity >= 200, "negative equity: {negative_equity}");
    assert!(zero_equity >= 50, "zero equity: {zero_equity}");
    assert!(
        no_current_liabilities >= 5,
        "no CL: {no_current_liabilities}"
    );
    assert!(no_assets >= 5, "no assets: {no_assets}");
    assert!(sign_errors >= 250, "sign errors: {sign_errors}");
    assert!(
        tax_fields_empty >= 20,
        "tax fields empty: {tax_fields_empty}"
    );
    assert!(
        optional_filled >= 1000,
        "optional fields: {optional_filled}"
    );
}

/// Property 1. Every result is a finite number with status ok, or no number
/// with one of the two documented states; never NaN, never infinite.
#[test]
fn every_result_is_finite_or_a_documented_state() {
    for index in 0..CASES {
        let sheet = sheet(index);
        for key in ALL_KPIS {
            let result = &sheet.results[key];
            match result.value {
                Some(value) => {
                    prop!(sheet, value.is_finite(), "{key} = {value}");
                    prop!(
                        sheet,
                        result.status == STATUS_OK,
                        "{key}: value with status {}",
                        result.status
                    );
                }
                None => {
                    let documented = result.status == STATUS_NOT_AVAILABLE
                        || result.status == STATUS_NOT_MEANINGFUL;
                    prop!(
                        sheet,
                        documented,
                        "{key}: no value, status {}",
                        result.status
                    );
                    prop!(sheet, !result.message.is_empty(), "{key}: no reason given");
                }
            }
        }
        prop!(
            sheet,
            sheet.check.assets.is_finite() && sheet.check.liabilities_equity.is_finite(),
            "balance check not finite"
        );
    }
}

/// Property 2a. The plug makes assets = equity + liabilities exactly (exact
/// sums), and the check must use the totals the KPIs use.
#[test]
fn balanced_inputs_are_balanced_on_the_kpi_totals() {
    for index in 0..CASES {
        let sheet = sheet(index);
        let assets = sheet.sum(positions::TOTAL_ASSETS);
        let sources = sheet.equity() + sheet.sum(positions::TOTAL_LIABILITIES);
        prop!(
            sheet,
            sheet.check.assets == assets,
            "check assets {} != KPI total {assets}",
            sheet.check.assets
        );
        prop!(
            sheet,
            sheet.check.liabilities_equity == sources,
            "check sources {} != {sources}",
            sheet.check.liabilities_equity
        );
        if sheet.balanced {
            prop!(
                sheet,
                sheet.check.valid,
                "balanced input reported as not balanced: {:?}",
                sheet.check
            );
        } else {
            prop!(
                sheet,
                sheet.check.valid == (((assets - sources) * 100.0).round() == 0.0),
                "validity disagrees with the totals"
            );
        }
    }
}

/// Property 2b. Ratios are homogeneous of degree 0 and amounts of degree 1.
/// Factors are whole numbers or powers of two, so every scaled amount and sum
/// stays exact and (k*n)/(k*d) rounds to the same f64 as n/d. A factor such as
/// 1.1 is not provable: equity that cancels to exactly 0 would stop doing so.
#[test]
fn scaling_every_amount_keeps_ratios_and_scales_amounts() {
    for index in 0..CASES {
        let sheet = sheet(index);
        for factor in [2.0, 7.0, 1000.0, 0.5] {
            let scaled_data = sheet
                .data
                .iter()
                .map(|(p, v)| (p.clone(), v * factor))
                .collect();
            let scaled = sheet.with_data(scaled_data);
            prop!(
                sheet,
                scaled.check.valid == sheet.check.valid,
                "x{factor}: balance validity changed"
            );
            for key in ALL_KPIS {
                prop!(
                    sheet,
                    scaled.status(key) == sheet.status(key),
                    "x{factor}: {key} status {} -> {}",
                    sheet.status(key),
                    scaled.status(key)
                );
                if let (Some(before), Some(after)) = (sheet.value(key), scaled.value(key)) {
                    let expected = if AMOUNT_KPIS.contains(&key) {
                        before * factor
                    } else {
                        before
                    };
                    prop!(
                        sheet,
                        relatively_close(after, expected),
                        "x{factor}: {key} {before} -> {after}, expected {expected}"
                    );
                }
            }
        }
    }
}

/// Property 3. Identities that follow from the definitions.
#[test]
fn identities_hold() {
    for index in 0..CASES {
        let sheet = sheet(index);
        let current_assets = sheet.sum(positions::CURRENT_ASSETS);
        let fixed_assets = sheet.sum(positions::FIXED_ASSETS);
        let total_assets = sheet.sum(positions::TOTAL_ASSETS);
        let current_liabilities = sheet.sum(positions::CURRENT_LIABILITIES);
        let consolidated = sheet.sum(positions::CONSOLIDATED_LIABILITIES);
        let liabilities = sheet.sum(positions::TOTAL_LIABILITIES);

        // Each position is in exactly one class, so the classes add up (exact sums).
        prop!(
            sheet,
            current_assets + fixed_assets == total_assets,
            "AC + AF != total assets"
        );
        prop!(
            sheet,
            current_liabilities + consolidated == liabilities,
            "PC + PCons != liabilities"
        );

        // AF/TA + AC/TA = (AF + AC)/TA = 1.
        if total_assets > 0.0 {
            let total = sheet.value("asset_rigidity_index").unwrap()
                + sheet.value("asset_elasticity_index").unwrap();
            prop!(
                sheet,
                (total - 1.0).abs() <= 1e-12,
                "rigidity + elasticity = {total}"
            );
        }

        // KPI 6 = AC - PC by definition (exact sums).
        let working_capital = sheet.value("working_capital").unwrap();
        prop!(
            sheet,
            working_capital == current_assets - current_liabilities,
            "working capital {working_capital}"
        );

        // KPI 17 = KPI 6 / TA, so KPI 17 * TA = KPI 6.
        if let Some(incidence) = sheet.value("net_working_capital_ratio") {
            let back = incidence * total_assets;
            prop!(
                sheet,
                (back - working_capital).abs() <= 1e-9 * working_capital.abs(),
                "incidence x TA = {back}, working capital {working_capital}"
            );
        }

        // KPI 11 = PN - B.I by definition.
        let tangible = sheet.value("tangible_net_worth").unwrap();
        prop!(
            sheet,
            tangible == sheet.equity() - sheet.sum(positions::INTANGIBLE_ASSETS),
            "tangible net worth {tangible}"
        );

        if sheet.balanced {
            // TA = PN + MT, so TA/PN = 1 + MT/PN when PN > 0.
            if sheet.equity() > 0.0 {
                let multiplier = sheet.value("equity_multiplier").unwrap();
                let leverage = sheet.value("debt_to_equity").unwrap();
                prop!(
                    sheet,
                    relatively_close(multiplier, 1.0 + leverage),
                    "multiplier {multiplier} != 1 + {leverage}"
                );
            }
            // PN + PCons = TA - PC and AF = TA - AC: coverage >= 1 <=> AC >= PC.
            if let Some(coverage) = sheet.value("non_current_assets_coverage") {
                prop!(
                    sheet,
                    (coverage >= 1.0) == (working_capital >= 0.0),
                    "coverage {coverage} vs working capital {working_capital}"
                );
            }
        }
    }
}

/// Property 4. Monotonicity that follows from the definitions.
#[test]
fn monotonicity_holds() {
    for index in 0..CASES {
        let sheet = sheet(index);
        let delta = if sheet.kind == Kind::Small {
            0.25
        } else {
            1000.0
        };

        // (a) More cash paid in as capital: the three numerators grow by delta,
        // PC is unchanged, and n/d is increasing in n for d > 0. Liabilities are
        // unchanged while total assets and equity grow, so MT/TA and MT/PN
        // cannot grow.
        let mut data = sheet.data.clone();
        add(&mut data, "49", delta);
        add(&mut data, "52", delta);
        let richer = sheet.with_data(data);
        for key in LIQUIDITY_RATIOS {
            match (sheet.value(key), richer.value(key)) {
                (Some(before), Some(after)) => prop!(
                    sheet,
                    after >= before,
                    "cash + equity lowered {key}: {before} -> {after}"
                ),
                (None, None) => {}
                other => sheet.fail(&format!(
                    "cash + equity changed the state of {key}: {other:?}"
                )),
            }
        }
        if let (Some(before), Some(after)) = (sheet.value("debt_ratio"), richer.value("debt_ratio"))
        {
            prop!(
                sheet,
                after <= before,
                "cash + equity raised the debt ratio: {before} -> {after}"
            );
        }
        if let (Some(before), Some(after)) = (
            sheet.value("debt_to_equity"),
            richer.value("debt_to_equity"),
        ) {
            prop!(
                sheet,
                after <= before,
                "cash + equity raised debt to equity: {before} -> {after}"
            );
        }

        // (b) Short-term bank debt kept as cash: (n + x)/(d + x) - 1 = (n - d)/(d + x),
        // same sign as n/d - 1 and smaller in size, so each ratio moves towards 1
        // and never crosses it. Working capital (n - d) is unchanged.
        let mut data = sheet.data.clone();
        add(&mut data, "80", delta);
        add(&mut data, "49", delta);
        let borrowed = sheet.with_data(data);
        for key in LIQUIDITY_RATIOS {
            if let (Some(before), Some(after)) = (sheet.value(key), borrowed.value(key)) {
                let towards_one = if before >= 1.0 {
                    after >= 1.0 && after <= before
                } else {
                    after <= 1.0 && after >= before
                };
                prop!(
                    sheet,
                    towards_one,
                    "short-term debt held as cash: {key} {before} -> {after}"
                );
            }
        }
        prop!(
            sheet,
            borrowed.value("working_capital") == sheet.value("working_capital"),
            "short-term debt held as cash changed working capital"
        );

        // (c) A fixed asset bought with a bank loan beyond 12 months touches
        // neither AC nor PC; AF and TA grow by the same amount and AF <= TA, so
        // AF/TA cannot fall.
        let mut data = sheet.data.clone();
        add(&mut data, "11", delta);
        add(&mut data, "73", delta);
        let invested = sheet.with_data(data);
        for key in [
            "current_ratio",
            "quick_ratio",
            "cash_ratio",
            "working_capital",
        ] {
            prop!(
                sheet,
                invested.value(key) == sheet.value(key),
                "long-term investment changed {key}"
            );
        }
        if let (Some(before), Some(after)) = (
            sheet.value("asset_rigidity_index"),
            invested.value("asset_rigidity_index"),
        ) {
            prop!(
                sheet,
                after >= before,
                "long-term investment lowered rigidity: {before} -> {after}"
            );
        }
    }
}

/// Property 5. Non-numeric states, signs and bounds.
#[test]
fn non_numeric_states_signs_and_bounds() {
    for index in 0..CASES {
        let sheet = sheet(index);
        let equity = sheet.equity();
        let total_assets = sheet.sum(positions::TOTAL_ASSETS);
        let current_liabilities = sheet.sum(positions::CURRENT_LIABILITIES);
        let fixed_assets = sheet.sum(positions::FIXED_ASSETS);

        // Equity <= 0 => "n.s." for the ratios on equity; otherwise a value.
        for key in EQUITY_RATIOS {
            let expected = if equity <= 0.0 {
                STATUS_NOT_MEANINGFUL
            } else {
                STATUS_OK
            };
            prop!(
                sheet,
                sheet.status(key) == expected,
                "{key}: equity {equity}, status {}",
                sheet.status(key)
            );
        }
        // Zero denominator => "n.d."; positive denominator => a value.
        let expect_available = |keys: &[&str], denominator: f64| {
            for key in keys {
                let expected = if denominator == 0.0 {
                    STATUS_NOT_AVAILABLE
                } else {
                    STATUS_OK
                };
                prop!(
                    sheet,
                    sheet.status(key) == expected,
                    "{key}: denominator {denominator}, status {}",
                    sheet.status(key)
                );
            }
        };
        expect_available(&LIQUIDITY_RATIOS, current_liabilities);
        expect_available(&ON_TOTAL_ASSETS, total_assets);
        expect_available(&ON_FIXED_ASSETS, fixed_assets);
        for key in AMOUNT_KPIS {
            prop!(
                sheet,
                sheet.status(key) == STATUS_OK,
                "{key} must always be computed"
            );
        }
        // KPI 10: "n.d." when D.12 and D.13 are not filled in or TA = 0.
        let tax_filled = ["85", "85.NCL", "86", "86.NCL"]
            .iter()
            .any(|p| sheet.data.contains_key(*p));
        let expected = if tax_filled && total_assets > 0.0 {
            STATUS_OK
        } else {
            STATUS_NOT_AVAILABLE
        };
        prop!(
            sheet,
            sheet.status("tax_social_debt_on_assets_ratio") == expected,
            "KPI 10 status {}",
            sheet.status("tax_social_debt_on_assets_ratio")
        );

        // Numerator and denominator are sums of non-negative amounts (and
        // equity > 0 where it is the denominator): the ratio cannot be negative.
        for key in ALL_KPIS {
            let signed = [
                "working_capital",
                "tangible_net_worth",
                "net_working_capital_ratio",
                "fixed_asset_coverage_ratio",
                "non_current_assets_coverage",
            ];
            if signed.contains(&key) {
                continue;
            }
            if let Some(value) = sheet.value(key) {
                prop!(sheet, value >= 0.0, "{key} is negative: {value}");
            }
        }
        // The numerator is a subset of the denominator: at most 1.
        for key in [
            "asset_rigidity_index",
            "asset_elasticity_index",
            "intangible_assets_ratio",
            "financial_assets_ratio",
        ] {
            if let Some(value) = sheet.value(key) {
                prop!(sheet, value <= 1.0, "{key} above 1: {value}");
            }
        }
        // Nested numerators over the same denominator: cash <= quick <= current,
        // and D.12 + D.13 <= D + E <= B + C + D + E.
        for (smaller, larger) in [
            ("cash_ratio", "quick_ratio"),
            ("quick_ratio", "current_ratio"),
            ("tax_social_debt_on_assets_ratio", "debt_ratio_excl_tfr"),
            ("debt_ratio_excl_tfr", "debt_ratio"),
        ] {
            if let (Some(low), Some(high)) = (sheet.value(smaller), sheet.value(larger)) {
                prop!(sheet, low <= high, "{smaller} {low} > {larger} {high}");
            }
        }
        // Negative equity is flagged where the value is still shown.
        for key in [
            "debt_ratio",
            "fixed_asset_coverage_ratio",
            "non_current_assets_coverage",
        ] {
            let warned = sheet.results[key].details.is_some();
            prop!(
                sheet,
                warned == (equity < 0.0 && sheet.value(key).is_some()),
                "{key}: warning {warned}, equity {equity}"
            );
        }

        // A.X is subtracted in absolute value: the typed sign cannot matter,
        // and the user is told when it was positive.
        let typed = sheet.data.get("66").copied().unwrap_or(0.0);
        let told = sheet.notes.iter().any(|note| note.contains("normalizzato"));
        prop!(
            sheet,
            told == (typed > 0.0),
            "sign note {told} for position 66 = {typed}"
        );
        if typed != 0.0 {
            let mut data = sheet.data.clone();
            data.insert("66".to_string(), -typed);
            let flipped = sheet.with_data(data);
            for key in ALL_KPIS {
                prop!(
                    sheet,
                    flipped.value(key) == sheet.value(key)
                        && flipped.status(key) == sheet.status(key),
                    "sign of position 66 changes {key}"
                );
            }
            prop!(
                sheet,
                flipped.check == sheet.check,
                "sign of position 66 changes the balance check"
            );
        }
    }
}
