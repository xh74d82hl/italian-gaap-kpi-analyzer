//! Canonical position groups used by the KPI calculator and the form logic.
//!
//! The numbers follow the CEE (Art. 2424 Codice Civile) layout used by the
//! original Python implementation. Keeping them in one place avoids the
//! calculator and the KPI requirements drifting apart.

/// Attivo corrente (AC): C.I, C.II entro 12 mesi, C.III, C.IV e ratei e
/// risconti attivi (51, quota entro l'esercizio successivo; la quota oltre,
/// 51.NCA, è attivo fisso). I ratei e risconti passivi (88) sono simmetricamente
/// passività correnti, la loro quota oltre (88.NCA) passività consolidata.
pub const CURRENT_ASSETS: &[&str] = &[
    "31", "32", "33", "34", "35", "39", "40", "41", "42", "43", "44", "45", "46", "47", "48", "49",
    "50", "51",
];

/// Attività liquide (crediti a breve) usate dal Quick Ratio.
pub const LIQUID_ASSETS: &[&str] = &["39", "40", "41", "42", "43", "45"];

/// Disponibilità liquide.
pub const CASH: &[&str] = &["49", "50"];

/// Passività correnti (debiti entro 12 mesi + ratei e risconti passivi).
pub const CURRENT_LIABILITIES: &[&str] =
    &["79", "80", "81", "82", "83", "84", "85", "86", "87", "88"];

/// Debiti totali, inclusi fondi, TFR e passività correnti.
pub const TOTAL_LIABILITIES: &[&str] = &[
    "67", "68", "69", "100", "70", "71", "72", "73", "74", "75", "76", "77", "78", "79", "80",
    "81", "82", "83", "84", "85", "86", "87", "88", "88.NCA",
];

/// Patrimonio netto.
pub const TOTAL_EQUITY: &[&str] = &[
    "52", "53", "54", "55", "56", "57", "58", "59", "64", "65", "66",
];

/// A.X Riserva negativa per azioni proprie in portafoglio: always subtracted
/// in absolute value (see `calculator::get_total_equity`).
pub const TREASURY_SHARES_RESERVE: &str = "66";

/// B.I Immobilizzazioni immateriali (esclusi i placeholder 8-10).
pub const INTANGIBLE_ASSETS: &[&str] = &["1", "2", "3", "4", "5", "6", "7"];

/// B.II Immobilizzazioni materiali (esclusi i placeholder 16-25).
#[allow(dead_code)] // Kept for completeness alongside the other balance-sheet groups.
pub const TANGIBLE_ASSETS: &[&str] = &["11", "12", "13", "14", "15"];

/// B.III Immobilizzazioni finanziarie.
pub const FINANCIAL_FIXED_ASSETS: &[&str] = &["26", "27", "28", "29", "30"];

/// Immobilizzazioni di schema = B.I + B.II + B.III (senza riclassificazione).
/// Non più usato dai KPI: resta per poter riportare il denominatore del KPI 9
/// alla definizione precedente (decisione reversibile, vedi docs/kpi).
#[allow(dead_code)]
pub const NET_FIXED_ASSETS: &[&str] = &[
    "1", "2", "3", "4", "5", "6", "7", "11", "12", "13", "14", "15", "26", "27", "28", "29", "30",
];

/// Attivo fisso (AF) = B.I + B.II + B.III + crediti dell'attivo circolante
/// esigibili oltre 12 mesi. Numeratore del KPI 7, denominatore dei KPI 9 e 16.
/// Insieme a [`CURRENT_ASSETS`] ricopre [`TOTAL_ASSETS`] senza sovrapposizioni.
pub const FIXED_ASSETS: &[&str] = &[
    "1", "2", "3", "4", "5", "6", "7", "11", "12", "13", "14", "15", "26", "27", "28", "29", "30",
    "39.NCA", "40.NCA", "41.NCA", "42.NCA", "43.NCA", "44.NCA", "45.NCA", "51.NCA",
];

/// B) Fondi per rischi e oneri.
pub const PROVISIONS: &[&str] = &["67", "68", "69"];

/// Passività consolidate (PCons) = fondi + TFR + tutti i debiti oltre 12 mesi
/// (anche acconti 75 e fornitori 76). Fondi e TFR sono considerati interamente
/// oltre 12 mesi. Insieme a [`CURRENT_LIABILITIES`] ricopre
/// [`TOTAL_LIABILITIES`] senza sovrapposizioni.
pub const CONSOLIDATED_LIABILITIES: &[&str] = &[
    "67", "68", "69", "100", "70", "71", "72", "73", "74", "75", "76", "77", "78", "88.NCA",
];

/// C.III Attività finanziarie correnti.
pub const CURRENT_FINANCIAL_ASSETS: &[&str] = &["46", "47", "48"];

/// C.II Crediti oltre 12 mesi (porzione non corrente dei crediti).
pub const NON_CURRENT_RECEIVABLES: &[&str] = &[
    "39.NCA", "40.NCA", "41.NCA", "42.NCA", "43.NCA", "44.NCA", "45.NCA",
];

/// Totale attivo: immobilizzazioni nette + attivo circolante + crediti oltre
/// 12 mesi + ratei attivi.
pub const TOTAL_ASSETS: &[&str] = &[
    "1", "2", "3", "4", "5", "6", "7", "11", "12", "13", "14", "15", "26", "27", "28", "29", "30",
    "31", "32", "33", "34", "35", "39", "40", "41", "42", "43", "44", "45", "46", "47", "48", "49",
    "50", "51", "39.NCA", "40.NCA", "41.NCA", "42.NCA", "43.NCA", "44.NCA", "45.NCA", "51.NCA",
];

/// Debiti finanziari a medio/lungo termine (oltre 12 mesi): numeratore del
/// KPI 13.
///
/// Esclude di proposito acconti da clienti (75) e debiti verso fornitori (76),
/// che non sono debito finanziario a lungo termine (scelta documentata in
/// docs/kpi/definitions.md, reversibile). Le fonti stabili del KPI 16 usano
/// invece [`CONSOLIDATED_LIABILITIES`].
pub const LONG_TERM_DEBT: &[&str] = &["70", "71", "72", "73", "74", "77", "78"];

/// Debiti tributari.
pub const TAX_PAYABLES: &[&str] = &["85"];

/// Debiti verso istituti di previdenza e sicurezza sociale.
pub const SOCIAL_SECURITY_PAYABLES: &[&str] = &["86"];

/// Trattamento di fine rapporto.
pub const TFR: &[&str] = &["100"];

/// Asset positions in the order of the input form (art. 2424 layout).
pub const ASSETS_FORM_ORDER: &[&str] = &[
    "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17",
    "18", "19", "20", "21", "22", "23", "24", "25", "26", "27", "28", "29", "30", "31", "32", "33",
    "34", "35", "36", "37", "38", "39", "39.NCA", "40", "40.NCA", "41", "41.NCA", "42", "42.NCA",
    "43", "43.NCA", "44", "44.NCA", "45", "45.NCA", "46", "47", "48", "49", "50", "51", "51.NCA",
];

/// Equity and liability positions in the order of the input form.
pub const EQUITY_LIABILITIES_FORM_ORDER: &[&str] = &[
    "52", "53", "54", "55", "56", "57", "58", "59", "60", "61", "62", "63", "64", "65", "66", "67",
    "68", "69", "70", "71", "72", "73", "74", "75", "76", "77", "78", "79", "80", "81", "82", "83",
    "84", "85", "86", "87", "88", "88.NCA", "100",
];

/// Converts a `&[&str]` slice into owned `String`s (for requirement maps).
pub fn owned(positions: &[&str]) -> Vec<String> {
    positions.iter().map(|p| (*p).to_string()).collect()
}
