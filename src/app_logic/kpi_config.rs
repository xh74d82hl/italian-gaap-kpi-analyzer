use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KpiTooltipInfo {
    pub full_explanation: String,
    /// Printed on the results page. Every term must be an aggregate of
    /// `formulas::AGGREGATES` or a balance-sheet item: the tests of that module
    /// recompute the KPI from this text and compare it with the calculator.
    pub formula_display: String,
    /// UNSOURCED rule-of-thumb range, sector-dependent (finding F12). It has no
    /// EU/"CEE" origin. Must not be rendered as a rule or threshold.
    pub rule_of_thumb_unsourced: String,
    /// UNSOURCED interpretation text (finding F12): not to be rendered as it is.
    pub interpretation_notes: String,
    pub required_inputs_display: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KpiDetails {
    pub name_display: String,
    pub description_short: String,
    pub is_ratio: bool,
    pub category_display: String,
    /// True when the KPI is one of the indices of the CNDCEC document of
    /// 20/10/2019. Historical reference only: see [`CNDCEC_2019_NOTE`].
    pub cndcec_2019_index: bool,
    pub tooltip_info: KpiTooltipInfo,
}

/// Text to show next to a KPI flagged `cndcec_2019_index`. Never call it a
/// legal obligation: the alert system it belonged to never entered into force
/// and was replaced (sources: `docs/kpi/interpretation.md`, S1 and S4).
pub const CNDCEC_2019_NOTE: &str = "Indice del documento CNDCEC 20/10/2019 (sistema di allerta mai entrato in vigore, sostituito dal D.Lgs. 83/2022): riferimento storico, non obbligo di legge.";

pub fn get_available_kpis() -> BTreeMap<String, KpiDetails> {
    let mut kpis = BTreeMap::new();

    kpis.insert("current_ratio".to_string(), KpiDetails {
        name_display: "Indice di Liquidità Corrente".to_string(),
        description_short: "Misura la capacità di coprire le passività correnti con l'attivo corrente.".to_string(),
        is_ratio: true,
        category_display: "Indici di Liquidità".to_string(),
        cndcec_2019_index: false,
        tooltip_info: KpiTooltipInfo {
            full_explanation: "Il Current Ratio confronta le attività che possono essere convertite in cassa entro un anno con le passività che devono essere pagate entro un anno. È un indicatore chiave della solvibilità a breve termine di un'azienda.".to_string(),
            formula_display: "Attivo corrente / Passività correnti".to_string(),
            rule_of_thumb_unsourced: "1.2 - 2.0 (manifatturiero), 0.8 - 1.5 (servizi). Varia per settore.".to_string(),
            interpretation_notes: "Un valore > 1 indica che l'azienda ha più attività correnti che passività correnti. Un valore troppo alto potrebbe indicare un uso inefficiente degli asset.".to_string(),
            required_inputs_display: "Attività Correnti (Rimanenze, Crediti, Titoli, Liquidità), Passività Correnti (Debiti a breve termine)".to_string(),
        },
    });

    kpis.insert("quick_ratio".to_string(), KpiDetails {
        name_display: "Indice di Liquidità Immediata (Acid Test)".to_string(),
        description_short: "Misura la capacità di coprire le passività correnti con crediti a breve, attività finanziarie correnti e liquidità, senza contare sulle rimanenze.".to_string(),
        is_ratio: true,
        category_display: "Indici di Liquidità".to_string(),
        cndcec_2019_index: false,
        tooltip_info: KpiTooltipInfo {
            full_explanation: "Simile al Current Ratio, ma il numeratore comprende solo crediti esigibili entro 12 mesi (senza imposte anticipate), attività finanziarie non immobilizzate e disponibilità liquide. Restano fuori le rimanenze, i ratei e risconti attivi e le imposte anticipate, che non si trasformano in incassi. Fornisce una misura più stringente della liquidità.".to_string(),
            formula_display: "(Attivo corrente − C.I rimanenze − C.II.5-ter imposte anticipate entro 12 mesi − D ratei e risconti attivi entro 12 mesi) / Passività correnti".to_string(),
            rule_of_thumb_unsourced: "0.8 - 1.2. Soglia critica < 0.5 indica alto rischio.".to_string(),
            interpretation_notes: "Un valore > 0.5-1.0 è generalmente considerato sano. Indica la capacità di far fronte agli obblighi a breve senza vendere le scorte.".to_string(),
            required_inputs_display: "Crediti, Titoli, Liquidità, Passività Correnti".to_string(),
        },
    });

    kpis.insert("cash_ratio".to_string(), KpiDetails {
        name_display: "Indice di Liquidità di Cassa (Cash Ratio)".to_string(),
        description_short: "Misura la capacità di coprire le passività correnti con le sole disponibilità liquide.".to_string(),
        is_ratio: true,
        category_display: "Indici di Liquidità".to_string(),
        cndcec_2019_index: false,
        tooltip_info: KpiTooltipInfo {
            full_explanation: "Il Cash Ratio considera solo il denaro immediatamente disponibile (cassa e depositi bancari) per coprire le passività a breve. È l'indicatore più conservativo di liquidità.".to_string(),
            formula_display: "C.IV disponibilità liquide / Passività correnti".to_string(),
            rule_of_thumb_unsourced: "0.2 - 0.5. Valori > 1 potrebbero indicare capitale inutilizzato.".to_string(),
            interpretation_notes: "Un valore troppo basso indica rischio di illiquidità. Un valore troppo alto potrebbe indicare inefficiente gestione della cassa.".to_string(),
            required_inputs_display: "Disponibilità Liquide, Depositi Bancari, Passività Correnti".to_string(),
        },
    });

    kpis.insert("debt_to_equity".to_string(), KpiDetails {
        name_display: "Indice di Indebitamento Complessivo (Mezzi di terzi / Patrimonio netto)".to_string(),
        description_short: "Misura il rapporto tra mezzi di terzi (fondi, TFR, debiti, ratei e risconti passivi) e patrimonio netto.".to_string(),
        is_ratio: true,
        category_display: "Indici di Indebitamento".to_string(),
        cndcec_2019_index: false,
        tooltip_info: KpiTooltipInfo {
            full_explanation: "Il Debt to Equity Ratio misura quanto l'azienda si finanzia attraverso il debito rispetto al patrimonio netto. Un valore alto indica maggiore dipendenza dal debito.".to_string(),
            formula_display: "Mezzi di terzi / Patrimonio netto".to_string(),
            rule_of_thumb_unsourced: "< 1.0 (conservativo), < 2.0 (accettabile). Varia per settore.".to_string(),
            interpretation_notes: "Valore > 2 indica alto rischio finanziario. Valore < 1 indica struttura finanziaria solida.".to_string(),
            required_inputs_display: "Fondi, TFR, Debiti (entro e oltre 12 mesi), Ratei e risconti passivi, Patrimonio Netto".to_string(),
        },
    });

    kpis.insert("debt_ratio".to_string(), KpiDetails {
        name_display: "Indice di Indebitamento sul Totale Attivo (Debt Ratio)".to_string(),
        description_short: "Misura la quota dell'attivo finanziata da mezzi di terzi (fondi, TFR, debiti, ratei e risconti passivi).".to_string(),
        is_ratio: true,
        category_display: "Indici di Indebitamento".to_string(),
        cndcec_2019_index: false,
        tooltip_info: KpiTooltipInfo {
            full_explanation: "Il Debt Ratio indica quale percentuale delle attività totali è finanziata da debiti. Mostra il livello di leva finanziaria dell'azienda.".to_string(),
            formula_display: "Mezzi di terzi / Totale attivo".to_string(),
            rule_of_thumb_unsourced: "< 0.5 (conservativo), < 0.7 (accettabile).".to_string(),
            interpretation_notes: "Valore > 0.7 indica alta leva finanziaria e maggior rischio. Investitori preferiscono valori bassi.".to_string(),
            required_inputs_display: "Fondi, TFR, Debiti, Ratei e risconti passivi, Totale Attivo".to_string(),
        },
    });

    kpis.insert("working_capital".to_string(), KpiDetails {
        name_display: "Capitale Circolante Netto (Working Capital)".to_string(),
        description_short: "Misura la differenza tra attivo corrente e passività correnti.".to_string(),
        is_ratio: false,
        category_display: "Indici di Liquidità".to_string(),
        cndcec_2019_index: false,
        tooltip_info: KpiTooltipInfo {
            full_explanation: "Il Capitale Circolante Netto rappresenta la liquidità che l'azienda ha a disposizione per finanziare le operazioni quotidiane. È la differenza tra attività a breve e passività a breve.".to_string(),
            formula_display: "Attivo corrente − Passività correnti".to_string(),
            rule_of_thumb_unsourced: "Positivo e stabile. Valore ottimale dipende dal ciclo operativo.".to_string(),
            interpretation_notes: "Valore positivo indica liquidità sufficiente. Valore negativo può indicare dipendenza dal credito a breve termine.".to_string(),
            required_inputs_display: "Attività Correnti, Passività Correnti".to_string(),
        },
    });

    // Asset Rigidity Index
    kpis.insert("asset_rigidity_index".to_string(), KpiDetails {
        name_display: "Indice di Rigidità degli Attivi".to_string(),
        description_short: "Misura la quota di attivo fisso sul totale attivo.".to_string(),
        is_ratio: true,
        category_display: "Indici di Struttura".to_string(),
        cndcec_2019_index: false,
        tooltip_info: KpiTooltipInfo {
            full_explanation: "L'Indice di Rigidità misura quanto del totale attivo è immobilizzato in attività non correnti (lungo termine). Un valore alto indica minore flessibilità.".to_string(),
            formula_display: "Attivo fisso / Totale attivo".to_string(),
            rule_of_thumb_unsourced: "0.3 - 0.6 dipende dal settore.".to_string(),
            interpretation_notes: "Valore > 0.7 indica alta rigidità. Settori manifatturieri tendono ad avere valori più alti.".to_string(),
            required_inputs_display: "Attività Non Correnti, Attività Totali".to_string(),
        },
    });

    // Asset Elasticity Index
    kpis.insert("asset_elasticity_index".to_string(), KpiDetails {
        name_display: "Indice di Elasticità degli Attivi".to_string(),
        description_short: "Misura la quota di attivo corrente sul totale attivo.".to_string(),
        is_ratio: true,
        category_display: "Indici di Struttura".to_string(),
        cndcec_2019_index: false,
        tooltip_info: KpiTooltipInfo {
            full_explanation: "L'Indice di Elasticità misura quanto del totale attivo è in attività correnti (liquidità a breve). Un valore alto indica maggiore flessibilità.".to_string(),
            formula_display: "Attivo corrente / Totale attivo".to_string(),
            rule_of_thumb_unsourced: "0.4 - 0.7 dipende dal settore.".to_string(),
            interpretation_notes: "Valore > 0.8 indica possibile inefficienza nell'uso degli asset. Valore < 0.3 indica alta rigidità.".to_string(),
            required_inputs_display: "Attività Correnti, Attività Totali".to_string(),
        },
    });

    // Fixed Asset Coverage Ratio
    kpis.insert("fixed_asset_coverage_ratio".to_string(), KpiDetails {
        name_display: "Indice di Copertura degli Immobilizzi".to_string(),
        description_short: "Misura quanta parte dell'attivo fisso è coperta dal patrimonio netto.".to_string(),
        is_ratio: true,
        category_display: "Indici di Copertura".to_string(),
        cndcec_2019_index: false,
        tooltip_info: KpiTooltipInfo {
            full_explanation: "L'Indice di Copertura degli Immobilizzi misura quanto degli immobilizzi è coperto dal patrimonio netto. Un valore < 1 indica dipendenza da debiti per finanziare gli asset fissi.".to_string(),
            formula_display: "Patrimonio netto / Attivo fisso".to_string(),
            rule_of_thumb_unsourced: "> 0.5 (solido), > 1.0 (eccellente).".to_string(),
            interpretation_notes: "Valore < 0.5 indica rischio. Valore > 2.0 può indicare capitale inutilizzato.".to_string(),
            required_inputs_display: "Patrimonio Netto, Attività Non Correnti".to_string(),
        },
    });

    // Tax/Social Debt on Assets Ratio
    kpis.insert("tax_social_debt_on_assets_ratio".to_string(), KpiDetails {
        name_display: "Indice Debiti Tributari/Previdenziali su Attivo".to_string(),
        description_short: "Rapporto tra debiti tributari e previdenziali, entro e oltre 12 mesi, e totale attivo.".to_string(),
        is_ratio: true,
        category_display: "Indici di Indebitamento".to_string(),
        cndcec_2019_index: true,
        tooltip_info: KpiTooltipInfo {
            full_explanation: "Misura quale percentuale del totale attivo è assorbita da debiti verso l'erario e gli enti previdenziali. Un valore elevato può segnalare tensione finanziaria o difficoltà nel far fronte agli obblighi correnti.".to_string(),
            formula_display: "(D.12 debiti tributari + D.13 debiti previdenziali) / Totale attivo".to_string(),
            rule_of_thumb_unsourced: "Non esiste un range ottimale fisso; monitorare nel tempo e confrontare con le medie settoriali.".to_string(),
            interpretation_notes: "Valori in crescita o molto alti richiedono attenzione. Utile per il risk assessment.".to_string(),
            required_inputs_display: "Debiti Tributari (pos. 85), Debiti Previdenziali (pos. 86), Attività Totali".to_string(),
        },
    });

    // Tangible Net Worth
    kpis.insert("tangible_net_worth".to_string(), KpiDetails {
        name_display: "Patrimonio Netto Tangibile".to_string(),
        description_short: "Patrimonio netto meno le immobilizzazioni immateriali.".to_string(),
        is_ratio: false,
        category_display: "Indici di Patrimonio".to_string(),
        cndcec_2019_index: false,
        tooltip_info: KpiTooltipInfo {
            full_explanation: "Il Patrimonio Netto Tangibile rappresenta il valore reale del patrimonio netto escludendo le attività immateriali (avviamento, brevetti, etc.).".to_string(),
            formula_display: "Patrimonio netto − B.I immobilizzazioni immateriali".to_string(),
            rule_of_thumb_unsourced: "Positivo e stabile.".to_string(),
            interpretation_notes: "Valore negativo indica che le attività immateriali superano il patrimonio netto. Critico per valutazioni M&A.".to_string(),
            required_inputs_display: "Patrimonio Netto, Attività Immateriali".to_string(),
        },
    });

    // Equity Multiplier
    kpis.insert("equity_multiplier".to_string(), KpiDetails {
        name_display: "Moltiplicatore del Capitale Proprio (Leva finanziaria, Totale attivo / PN)".to_string(),
        description_short: "Rapporto tra totale attivo e patrimonio netto.".to_string(),
        is_ratio: true,
        category_display: "Indici di Leva Finanziaria".to_string(),
        cndcec_2019_index: false,
        tooltip_info: KpiTooltipInfo {
            full_explanation: "Il Moltiplicatore del Capitale Proprio misura quanta leva finanziaria viene utilizzata. Indica quante attività sono finanziate da ogni euro di patrimonio netto.".to_string(),
            formula_display: "Totale attivo / Patrimonio netto".to_string(),
            rule_of_thumb_unsourced: "1.5 - 3.0 (accettabile).".to_string(),
            interpretation_notes: "Valore > 4 indica alta leva finanziaria e rischio. Valore = 1 indica nessun debito.".to_string(),
            required_inputs_display: "Attività Totali, Patrimonio Netto".to_string(),
        },
    });

    // Long-term Debt to Equity
    kpis.insert("long_term_debt_to_equity".to_string(), KpiDetails {
        name_display: "Debiti Finanziari oltre 12 mesi su Patrimonio Netto".to_string(),
        description_short: "Rapporto tra debiti finanziari oltre 12 mesi e patrimonio netto.".to_string(),
        is_ratio: true,
        category_display: "Indici di Indebitamento".to_string(),
        cndcec_2019_index: false,
        tooltip_info: KpiTooltipInfo {
            full_explanation: "Misura quanto del patrimonio netto è impegnato per coprire debiti a lungo termine. Separato dai debiti a breve per analisi della struttura finanziaria.".to_string(),
            formula_display: "Debiti finanziari oltre 12 mesi / Patrimonio netto".to_string(),
            rule_of_thumb_unsourced: "< 1.0 (conservativo), < 2.0 (accettabile).".to_string(),
            interpretation_notes: "Valore > 2 indica alta dipendenza da debiti a lungo termine. Importante per valutazione stabilità.".to_string(),
            required_inputs_display: "Debiti a Lungo Termine, Patrimonio Netto".to_string(),
        },
    });

    // Intangible Assets Ratio
    kpis.insert("intangible_assets_ratio".to_string(), KpiDetails {
        name_display: "Incidenza delle Attività Immateriali".to_string(),
        description_short: "Quota di immobilizzazioni immateriali sul totale attivo.".to_string(),
        is_ratio: true,
        category_display: "Indici di Struttura".to_string(),
        cndcec_2019_index: false,
        tooltip_info: KpiTooltipInfo {
            full_explanation: "Misura quanto del totale attivo è rappresentato da attività immateriali (avviamento, brevetti, concessioni). Alto in aziende tech/brand-intensive.".to_string(),
            formula_display: "B.I immobilizzazioni immateriali / Totale attivo".to_string(),
            rule_of_thumb_unsourced: "< 0.2 (manifatturiero), < 0.5 (servizi/tech).".to_string(),
            interpretation_notes: "Valore > 0.5 indica forte dipendenza da asset intangibili. Rischioso se overvalued.".to_string(),
            required_inputs_display: "Attività Immateriali, Attività Totali".to_string(),
        },
    });

    // Financial Assets Ratio
    kpis.insert("financial_assets_ratio".to_string(), KpiDetails {
        name_display: "Incidenza delle Attività Finanziarie".to_string(),
        description_short: "Quota di attività finanziarie (immobilizzate e correnti) sul totale attivo.".to_string(),
        is_ratio: true,
        category_display: "Indici di Struttura".to_string(),
        cndcec_2019_index: false,
        tooltip_info: KpiTooltipInfo {
            full_explanation: "Misura la proporzione del totale attivo investita in attività finanziarie, sia immobilizzate (partecipazioni a lungo termine, titoli) sia correnti (titoli a breve termine).".to_string(),
            formula_display: "(B.III immobilizzazioni finanziarie + C.III attività finanziarie non immobilizzate) / Totale attivo".to_string(),
            rule_of_thumb_unsourced: "Dipende dalla strategia aziendale (holding vs. operativa).".to_string(),
            interpretation_notes: "Un valore elevato può indicare una strategia di investimento o una holding; basso per aziende fortemente operative.".to_string(),
            required_inputs_display: "Immobilizzazioni Finanziarie (26-30), Attività Finanziarie Correnti (46-48), Attività Totali".to_string(),
        },
    });

    // Non-current Assets Coverage
    kpis.insert("non_current_assets_coverage".to_string(), KpiDetails {
        name_display: "Copertura Attività Non Correnti".to_string(),
        description_short: "Patrimonio netto e passività consolidate (fondi e TFR considerati interamente oltre 12 mesi, debiti oltre 12 mesi) che coprono l'attivo fisso.".to_string(),
        is_ratio: true,
        category_display: "Indici di Copertura".to_string(),
        cndcec_2019_index: false,
        tooltip_info: KpiTooltipInfo {
            full_explanation: "Misura quanto delle attività non correnti è coperto da fonti stabili (patrimonio + debiti lungo termine). Indica solidità della struttura.".to_string(),
            formula_display: "(Patrimonio netto + Passività consolidate) / Attivo fisso".to_string(),
            rule_of_thumb_unsourced: "> 1.0 (solido), < 1.0 indica rischio.".to_string(),
            interpretation_notes: "Valore < 1 indica che le attività non correnti non sono pienamente coperte da fonti stabili. Critico per bancabilità.".to_string(),
            required_inputs_display: "Patrimonio Netto, Fondi, TFR, Debiti oltre 12 mesi, Immobilizzazioni, Crediti oltre 12 mesi".to_string(),
        },
    });

    // Net Working Capital Ratio
    kpis.insert("net_working_capital_ratio".to_string(), KpiDetails {
        name_display: "Incidenza del Capitale Circolante Netto".to_string(),
        description_short: "Quota di capitale circolante netto sul totale attivo.".to_string(),
        is_ratio: true,
        category_display: "Indici di Liquidità".to_string(),
        cndcec_2019_index: false,
        tooltip_info: KpiTooltipInfo {
            full_explanation: "Misura quanto del totale attivo è investito in capitale circolante netto. Indica efficienza nell'uso dei capitali a breve.".to_string(),
            formula_display: "(Attivo corrente − Passività correnti) / Totale attivo".to_string(),
            rule_of_thumb_unsourced: "0.1 - 0.3 (ottimale). Dipende dal ciclo operativo.".to_string(),
            interpretation_notes: "Valore > 0.4 indica possibile inefficienza. Valore negativo indica dipendenza da fornitori/banche.".to_string(),
            required_inputs_display: "Capitale Circolante Netto, Attività Totali".to_string(),
        },
    });

    // Debt to Equity Excluding TFR
    kpis.insert("debt_to_equity_excl_tfr".to_string(), KpiDetails {
        name_display: "Indice di Indebitamento (debiti e ratei, escl. fondi e TFR) su Patrimonio Netto".to_string(),
        description_short: "Rapporto tra debiti più ratei e risconti passivi (senza fondi e TFR) e patrimonio netto.".to_string(),
        is_ratio: true,
        category_display: "Indici di Indebitamento".to_string(),
        cndcec_2019_index: false,
        tooltip_info: KpiTooltipInfo {
            full_explanation: "Rapporta al patrimonio netto i debiti (classe D, entro e oltre 12 mesi) e i ratei e risconti passivi (classe E). Fondi per rischi e oneri e TFR sono esclusi. È l'inverso dell'indice di adeguatezza patrimoniale del documento CNDCEC 2019. Con patrimonio netto negativo o nullo l'indice non è significativo (n.s.).".to_string(),
            formula_display: "(D debiti + E ratei e risconti passivi) / Patrimonio netto".to_string(),
            rule_of_thumb_unsourced: "< 1.0 (conservativo), < 2.0 (accettabile).".to_string(),
            interpretation_notes: "Valore > 2 indica alto rischio finanziario. Escludere TFR dà quadro più realistico della leva finanziaria.".to_string(),
            required_inputs_display: "Debiti (classe D), Ratei e risconti passivi, Patrimonio Netto".to_string(),
        },
    });

    // Debt Ratio Excluding TFR
    kpis.insert("debt_ratio_excl_tfr".to_string(), KpiDetails {
        name_display: "Indice di Indebitamento (debiti e ratei, escl. fondi e TFR) su Totale Attivo".to_string(),
        description_short: "Rapporto tra debiti più ratei e risconti passivi (senza fondi e TFR) e totale attivo.".to_string(),
        is_ratio: true,
        category_display: "Indici di Indebitamento".to_string(),
        cndcec_2019_index: false,
        tooltip_info: KpiTooltipInfo {
            full_explanation: "Misura quanto del totale attivo è finanziato da debiti (classe D) e ratei e risconti passivi (classe E). Fondi per rischi e oneri e TFR sono esclusi.".to_string(),
            formula_display: "(D debiti + E ratei e risconti passivi) / Totale attivo".to_string(),
            rule_of_thumb_unsourced: "< 0.5 (conservativo), < 0.7 (accettabile).".to_string(),
            interpretation_notes: "Valore > 0.7 indica alta leva finanziaria. Escludere TFR evita sovrastima dell'indebitamento.".to_string(),
            required_inputs_display: "Debiti (classe D), Ratei e risconti passivi, Totale Attivo".to_string(),
        },
    });

    kpis
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_tax_and_social_security_index_is_flagged_cndcec_2019() {
        let flagged: Vec<String> = get_available_kpis()
            .into_iter()
            .filter(|(_, details)| details.cndcec_2019_index)
            .map(|(key, _)| key)
            .collect();
        assert_eq!(flagged, vec!["tax_social_debt_on_assets_ratio".to_string()]);
        assert!(!CNDCEC_2019_NOTE
            .to_lowercase()
            .contains("legge sulla crisi"));
        // The original art. 13 CCII never entered into force: "abrogato" is wrong.
        assert!(!CNDCEC_2019_NOTE.contains("abrogat"));
    }
}
