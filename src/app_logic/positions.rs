//! Canonical position groups used by the KPI calculator and the form logic.
//!
//! The numeric ids follow the layout of the original Python implementation;
//! positions added later for art. 2424 c.c. lines that had no field use
//! string ids (`A.RICH`, `B3.2`, `85.NCL`, ...). Keeping every aggregate here
//! makes the calculator, the balance check and the KPI requirements share one
//! source of truth.
//!
//! Financial reclassification (see `docs/kpi/definitions.md`):
//! every asset position is in exactly one of [`CURRENT_ASSETS`] or
//! [`FIXED_ASSETS`]; every liability position is in exactly one of
//! [`CURRENT_LIABILITIES`] or [`CONSOLIDATED_LIABILITIES`]; equity is
//! [`TOTAL_EQUITY`]. The invariant tests in `golden_tests.rs` enforce it.

/// Attivo corrente (AC): C.I, C.II entro 12 mesi, C.III, C.IV, D (ratei e
/// risconti attivi), crediti immobilizzati (B.III.2) entro 12 mesi e crediti
/// verso soci già richiamati.
pub const CURRENT_ASSETS: &[&str] = &[
    "31", "32", "33", "34", "35", "39", "40", "41", "42", "C2.5", "43", "44", "45", "C3.1", "C3.2",
    "C3.3", "C3.3B", "46", "47", "48", "49", "50", "51", "B3.2", "A.RICH",
];

/// Numeratore del Quick Ratio, parte crediti: C.II entro 12 mesi senza imposte
/// anticipate (44), crediti immobilizzati entro 12 mesi e crediti verso soci
/// già richiamati. Ratei e risconti attivi (51) restano fuori per scelta
/// documentata.
pub const LIQUID_ASSETS: &[&str] = &["39", "40", "41", "42", "C2.5", "43", "45", "B3.2", "A.RICH"];

/// C.IV Disponibilità liquide.
pub const CASH: &[&str] = &["49", "50"];

/// Passività correnti (PC): debiti entro 12 mesi (classe D) + ratei e risconti
/// passivi (E).
pub const CURRENT_LIABILITIES: &[&str] = &[
    "70.CL", "71.CL", "72.CL", "79", "80", "81", "82", "83", "84", "85", "86", "87", "88",
];

/// B) Fondi per rischi e oneri (incluso B.3 strumenti derivati passivi).
pub const PROVISIONS: &[&str] = &["67", "68", "B.3", "69"];

/// Trattamento di fine rapporto (C).
pub const TFR: &[&str] = &["100"];

/// Debiti (classe D) esigibili oltre 12 mesi: tutte le voci, inclusi acconti
/// (75), fornitori (76) e le quote oltre 12 mesi di D.12, D.13, D.14.
pub const LONG_TERM_DEBT: &[&str] = &[
    "70", "71", "72", "73", "74", "75", "76", "77", "78", "85.NCL", "86.NCL", "87.NCL",
];

/// Passività consolidate (PCons): fondi + TFR + debiti oltre 12 mesi.
pub const CONSOLIDATED_LIABILITIES: &[&str] = &[
    "67", "68", "B.3", "69", "100", "70", "71", "72", "73", "74", "75", "76", "77", "78", "85.NCL",
    "86.NCL", "87.NCL",
];

/// Mezzi di terzi (B + C + D + E) = passività correnti + passività consolidate.
pub const TOTAL_LIABILITIES: &[&str] = &[
    "67", "68", "B.3", "69", "100", "70", "71", "72", "73", "74", "75", "76", "77", "78", "85.NCL",
    "86.NCL", "87.NCL", "70.CL", "71.CL", "72.CL", "79", "80", "81", "82", "83", "84", "85", "86",
    "87", "88",
];

/// Debiti (D) + ratei e risconti passivi (E): numeratore dei KPI 18 e 19.
/// Fondi (B) e TFR (C) esclusi.
pub const DEBTS_AND_ACCRUALS: &[&str] = &[
    "70", "71", "72", "73", "74", "75", "76", "77", "78", "85.NCL", "86.NCL", "87.NCL", "70.CL",
    "71.CL", "72.CL", "79", "80", "81", "82", "83", "84", "85", "86", "87", "88",
];

/// Voci di patrimonio netto sommate con il segno digitato (A.I–A.IX; 59 è
/// A.VII, riserva per operazioni di copertura dei flussi finanziari attesi).
pub const EQUITY_SIGNED: &[&str] = &["52", "53", "54", "55", "56", "57", "58", "59", "64", "65"];

/// A.X Riserva negativa per azioni proprie in portafoglio: sempre sottratta in
/// valore assoluto, qualunque sia il segno digitato.
pub const TREASURY_SHARES_RESERVE: &str = "66";

/// Patrimonio netto (tutte le posizioni; per il calcolo usare
/// `calculator::total_equity`, che applica il segno di A.X).
pub const TOTAL_EQUITY: &[&str] = &[
    "52", "53", "54", "55", "56", "57", "58", "59", "64", "65", "66",
];

/// B.I Immobilizzazioni immateriali.
pub const INTANGIBLE_ASSETS: &[&str] = &["1", "2", "3", "4", "5", "6", "7"];

/// B.II Immobilizzazioni materiali.
#[allow(dead_code)] // Kept for completeness alongside the other balance-sheet groups.
pub const TANGIBLE_ASSETS: &[&str] = &["11", "12", "13", "14", "15"];

/// B.III Immobilizzazioni finanziarie (totale di schema, inclusi i crediti
/// immobilizzati entro e oltre 12 mesi).
pub const FINANCIAL_FIXED_ASSETS: &[&str] = &[
    "26", "27", "28", "B3.1D", "29", "B3.2", "B3.2.NCA", "30", "B3.4",
];

/// C.III Attività finanziarie che non costituiscono immobilizzazioni.
pub const CURRENT_FINANCIAL_ASSETS: &[&str] = &["C3.1", "C3.2", "C3.3", "C3.3B", "46", "47", "48"];

/// C.II Crediti oltre 12 mesi (porzione non corrente dei crediti).
pub const NON_CURRENT_RECEIVABLES: &[&str] = &[
    "39.NCA", "40.NCA", "41.NCA", "42.NCA", "C2.5.NCA", "43.NCA", "44.NCA", "45.NCA",
];

/// Attivo fisso (AF): B.I + B.II + B.III senza i crediti immobilizzati entro
/// 12 mesi + crediti C.II oltre 12 mesi + crediti verso soci non richiamati.
/// Numeratore del KPI 7, denominatore dei KPI 9 e 16.
pub const FIXED_ASSETS: &[&str] = &[
    "1", "2", "3", "4", "5", "6", "7", "11", "12", "13", "14", "15", "26", "27", "28", "B3.1D",
    "29", "B3.2.NCA", "30", "B3.4", "39.NCA", "40.NCA", "41.NCA", "42.NCA", "C2.5.NCA", "43.NCA",
    "44.NCA", "45.NCA", "A.NRICH",
];

/// Totale attivo = attivo corrente + attivo fisso (stesso ordine del modulo).
pub const TOTAL_ASSETS: &[&str] = &[
    "A.RICH", "A.NRICH", "1", "2", "3", "4", "5", "6", "7", "11", "12", "13", "14", "15", "26",
    "27", "28", "B3.1D", "29", "B3.2", "B3.2.NCA", "30", "B3.4", "31", "32", "33", "34", "35",
    "39", "39.NCA", "40", "40.NCA", "41", "41.NCA", "42", "42.NCA", "C2.5", "C2.5.NCA", "43",
    "43.NCA", "44", "44.NCA", "45", "45.NCA", "C3.1", "C3.2", "C3.3", "C3.3B", "46", "47", "48",
    "49", "50", "51",
];

/// Passivo e netto nell'ordine del modulo: patrimonio netto, fondi, TFR,
/// debiti, ratei e risconti passivi.
pub const EQUITY_AND_LIABILITIES_FORM_ORDER: &[&str] = &[
    "52", "53", "54", "55", "56", "57", "58", "59", "64", "65", "66", "67", "68", "B.3", "69",
    "100", "70.CL", "70", "71.CL", "71", "72.CL", "72", "80", "73", "81", "74", "82", "75", "79",
    "76", "83", "77", "84", "78", "85", "85.NCL", "86", "86.NCL", "87", "87.NCL", "88",
];

/// Debiti tributari (D.12), entro e oltre 12 mesi.
pub const TAX_PAYABLES: &[&str] = &["85", "85.NCL"];

/// Debiti verso istituti di previdenza e sicurezza sociale (D.13), entro e
/// oltre 12 mesi.
pub const SOCIAL_SECURITY_PAYABLES: &[&str] = &["86", "86.NCL"];

/// Converts a `&[&str]` slice into owned `String`s (for requirement maps).
pub fn owned(positions: &[&str]) -> Vec<String> {
    positions.iter().map(|p| (*p).to_string()).collect()
}
