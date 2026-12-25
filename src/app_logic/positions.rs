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
    "A.RICH", "B3.2", "31", "32", "33", "34", "35", "39", "40", "41", "42", "C2.5", "43", "44",
    "45", "C3.1", "C3.2", "C3.3", "C3.3B", "46", "47", "48", "49", "50", "51",
];

/// Crediti del numeratore del Quick Ratio: C.II entro 12 mesi senza imposte
/// anticipate (44), crediti immobilizzati entro 12 mesi (B3.2) e crediti verso
/// soci già richiamati. Ratei e risconti attivi (51) restano fuori (F9).
pub const LIQUID_ASSETS: &[&str] = &["39", "40", "41", "42", "C2.5", "43", "45", "B3.2", "A.RICH"];

/// Disponibilità liquide.
pub const CASH: &[&str] = &["49", "50"];

/// Passività correnti (debiti entro 12 mesi + ratei e risconti passivi).
pub const CURRENT_LIABILITIES: &[&str] = &[
    "70.CL", "71.CL", "72.CL", "79", "80", "81", "82", "83", "84", "85", "86", "87", "88",
];

/// Debiti totali, inclusi fondi, TFR e passività correnti.
pub const TOTAL_LIABILITIES: &[&str] = &[
    "67", "68", "B.3", "69", "100", "70", "71", "72", "73", "74", "75", "76", "77", "78", "85.NCL",
    "86.NCL", "87.NCL", "88.NCA", "70.CL", "71.CL", "72.CL", "79", "80", "81", "82", "83", "84",
    "85", "86", "87", "88",
];

/// Debiti (D) + ratei e risconti passivi (E): numeratore dei KPI 18 e 19.
/// Fondi (B) e TFR (C) esclusi. Per tornare alla definizione precedente
/// aggiungere [`PROVISIONS`] (67, 68, B.3, 69).
pub const DEBTS_AND_ACCRUALS: &[&str] = &[
    "70", "71", "72", "73", "74", "75", "76", "77", "78", "85.NCL", "86.NCL", "87.NCL", "88.NCA",
    "70.CL", "71.CL", "72.CL", "79", "80", "81", "82", "83", "84", "85", "86", "87", "88",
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

/// B.III Immobilizzazioni finanziarie (totale di schema): comprende i crediti
/// immobilizzati entro 12 mesi (B3.2), che sono attivo corrente ma restano nel
/// numeratore del KPI 15.
pub const FINANCIAL_FIXED_ASSETS: &[&str] = &[
    "26", "27", "28", "B3.1D", "29", "B3.2", "B3.2.NCA", "30", "B3.4",
];

/// Immobilizzazioni di schema = B.I + B.II + B.III (senza riclassificazione).
/// Non più usato dai KPI: resta per poter riportare il denominatore del KPI 9
/// alla definizione precedente (decisione reversibile, vedi docs/kpi).
#[allow(dead_code)]
pub const NET_FIXED_ASSETS: &[&str] = &[
    "1", "2", "3", "4", "5", "6", "7", "11", "12", "13", "14", "15", "26", "27", "28", "B3.1D",
    "29", "B3.2", "B3.2.NCA", "30", "B3.4",
];

/// Attivo fisso (AF) = B.I + B.II + B.III senza i crediti immobilizzati entro
/// 12 mesi (B3.2) + crediti dell'attivo circolante oltre 12 mesi + crediti
/// verso soci non richiamati + ratei e risconti attivi oltre 12 mesi. Numeratore del KPI 7, denominatore dei KPI 9 e 16.
/// Insieme a [`CURRENT_ASSETS`] ricopre [`TOTAL_ASSETS`] senza sovrapposizioni.
pub const FIXED_ASSETS: &[&str] = &[
    "A.NRICH", "1", "2", "3", "4", "5", "6", "7", "11", "12", "13", "14", "15", "26", "27", "28",
    "B3.1D", "29", "B3.2.NCA", "30", "B3.4", "39.NCA", "40.NCA", "41.NCA", "42.NCA", "C2.5.NCA",
    "43.NCA", "44.NCA", "45.NCA", "51.NCA",
];

/// B) Fondi per rischi e oneri.
#[allow(dead_code)] // Named group; add it to DEBTS_AND_ACCRUALS to reverse fix 7.
pub const PROVISIONS: &[&str] = &["67", "68", "B.3", "69"];

/// Passività consolidate (PCons) = fondi + TFR + tutti i debiti oltre 12 mesi
/// (anche acconti 75 e fornitori 76). Fondi e TFR sono considerati interamente
/// oltre 12 mesi. Insieme a [`CURRENT_LIABILITIES`] ricopre
/// [`TOTAL_LIABILITIES`] senza sovrapposizioni.
pub const CONSOLIDATED_LIABILITIES: &[&str] = &[
    "67", "68", "B.3", "69", "100", "70", "71", "72", "73", "74", "75", "76", "77", "78", "85.NCL",
    "86.NCL", "87.NCL", "88.NCA",
];

/// C.III Attività finanziarie correnti.
pub const CURRENT_FINANCIAL_ASSETS: &[&str] = &["C3.1", "C3.2", "C3.3", "C3.3B", "46", "47", "48"];

/// C.II Crediti oltre 12 mesi (porzione non corrente dei crediti).
#[allow(dead_code)] // Kept as the named C.II "oltre" group.
pub const NON_CURRENT_RECEIVABLES: &[&str] = &[
    "39.NCA", "40.NCA", "41.NCA", "42.NCA", "C2.5.NCA", "43.NCA", "44.NCA", "45.NCA",
];

/// Totale attivo: immobilizzazioni nette + attivo circolante + crediti oltre
/// 12 mesi + ratei attivi.
pub const TOTAL_ASSETS: &[&str] = &[
    "A.NRICH", "1", "2", "3", "4", "5", "6", "7", "11", "12", "13", "14", "15", "26", "27", "28",
    "B3.1D", "29", "B3.2.NCA", "30", "B3.4", "39.NCA", "40.NCA", "41.NCA", "42.NCA", "C2.5.NCA",
    "43.NCA", "44.NCA", "45.NCA", "51.NCA", "A.RICH", "B3.2", "31", "32", "33", "34", "35", "39",
    "40", "41", "42", "C2.5", "43", "44", "45", "C3.1", "C3.2", "C3.3", "C3.3B", "46", "47", "48",
    "49", "50", "51",
];

/// Debiti finanziari a medio/lungo termine (oltre 12 mesi): numeratore del
/// KPI 13.
///
/// Esclude di proposito acconti da clienti (75) e debiti verso fornitori (76),
/// che non sono debito finanziario a lungo termine (scelta documentata in
/// docs/kpi/definitions.md, reversibile). Le fonti stabili del KPI 16 usano
/// invece [`CONSOLIDATED_LIABILITIES`].
pub const LONG_TERM_DEBT: &[&str] = &["70", "71", "72", "73", "74", "77", "78"];

/// Debiti tributari (D.12), entro e oltre 12 mesi.
pub const TAX_PAYABLES: &[&str] = &["85", "85.NCL"];

/// Debiti verso istituti di previdenza e sicurezza sociale.
pub const SOCIAL_SECURITY_PAYABLES: &[&str] = &["86", "86.NCL"];

/// Trattamento di fine rapporto.
#[allow(dead_code)] // Named group (class C); part of CONSOLIDATED_LIABILITIES.
pub const TFR: &[&str] = &["100"];

/// Asset positions in the order of the input form (art. 2424 layout). Same
/// set as [`TOTAL_ASSETS`]: a field that no KPI reads cannot exist.
pub const ASSETS_FORM_ORDER: &[&str] = &[
    "A.RICH", "A.NRICH", "1", "2", "3", "4", "5", "6", "7", "11", "12", "13", "14", "15", "26",
    "27", "28", "B3.1D", "29", "B3.2", "B3.2.NCA", "30", "B3.4", "31", "32", "33", "34", "35",
    "39", "39.NCA", "40", "40.NCA", "41", "41.NCA", "42", "42.NCA", "C2.5", "C2.5.NCA", "43",
    "43.NCA", "44", "44.NCA", "45", "45.NCA", "C3.1", "C3.2", "C3.3", "C3.3B", "46", "47", "48",
    "49", "50", "51", "51.NCA",
];

/// Equity and liability positions in the order of the input form. Same set
/// as [`TOTAL_EQUITY`] + [`TOTAL_LIABILITIES`].
pub const EQUITY_LIABILITIES_FORM_ORDER: &[&str] = &[
    "52", "53", "54", "55", "56", "57", "58", "59", "64", "65", "66", "67", "68", "B.3", "69",
    "100", "70.CL", "70", "71.CL", "71", "72.CL", "72", "73", "74", "75", "76", "77", "78", "79",
    "80", "81", "82", "83", "84", "85", "85.NCL", "86", "86.NCL", "87", "87.NCL", "88", "88.NCA",
];

/// Converts a `&[&str]` slice into owned `String`s (for requirement maps).
pub fn owned(positions: &[&str]) -> Vec<String> {
    positions.iter().map(|p| (*p).to_string()).collect()
}
