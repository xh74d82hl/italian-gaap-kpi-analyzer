//! The aggregates named in the printed formulas ("Attivo fisso", "Passività
//! correnti"...), each with the items of art. 2424 c.c. it is made of.
//!
//! The formula of each KPI is in `kpi_config` (`formula_display`); the results
//! page prints it on the card and, once per page, the definitions of the
//! aggregates it names. A user must be able to recompute the figure from these
//! texts alone, so the tests below do exactly that: they read the printed text,
//! add up the items it names and compare the result with the calculator.
//!
//! Grammar the tests can read: `sum` or `sum / sum`; a sum is a list of terms
//! joined by ` + ` and ` − `, in parentheses when it is part of a ratio; a term
//! is the name of an aggregate or an item of the balance sheet.

/// An aggregate as printed on the results page.
#[derive(Debug, Clone, Copy)]
pub struct Aggregate {
    pub name: &'static str,
    /// The items, with their art. 2424 codes.
    pub definition: &'static str,
    /// What the codes alone do not say. May be empty.
    pub note: &'static str,
}

pub const AGGREGATES: &[Aggregate] = &[
    Aggregate {
        name: "Totale attivo",
        definition: "A crediti verso soci + B immobilizzazioni + C attivo circolante + D ratei e risconti attivi",
        note: "",
    },
    Aggregate {
        name: "Attivo corrente",
        definition: "C.I rimanenze + C.II crediti entro 12 mesi + C.III attività finanziarie non immobilizzate + C.IV disponibilità liquide + B.III.2 crediti immobilizzati entro 12 mesi + A crediti verso soci già richiamati + D ratei e risconti attivi entro 12 mesi",
        note: "",
    },
    Aggregate {
        name: "Attivo fisso",
        definition: "B.I immobilizzazioni immateriali + B.II immobilizzazioni materiali + B.III immobilizzazioni finanziarie − B.III.2 crediti immobilizzati entro 12 mesi + C.II crediti oltre 12 mesi + A crediti verso soci non ancora richiamati + D ratei e risconti attivi oltre 12 mesi",
        note: "È il totale attivo meno l'attivo corrente.",
    },
    Aggregate {
        name: "Patrimonio netto",
        definition: "A.I-A.IX capitale, riserve, utili e perdite − A.X riserva negativa per azioni proprie",
        note: "Le perdite riducono il totale; la riserva A.X è sempre sottratta, con qualunque segno sia stata scritta. Il fondo di dotazione degli enti non societari è sommato al capitale.",
    },
    Aggregate {
        name: "Mezzi di terzi",
        definition: "B fondi per rischi e oneri + C TFR + D debiti + E ratei e risconti passivi",
        note: "",
    },
    Aggregate {
        name: "Passività correnti",
        definition: "D debiti entro 12 mesi + E ratei e risconti passivi entro 12 mesi",
        note: "",
    },
    Aggregate {
        name: "Passività consolidate",
        definition: "B fondi per rischi e oneri + C TFR + D debiti oltre 12 mesi + E ratei e risconti passivi oltre 12 mesi",
        note: "Fondi e TFR sono considerati interamente oltre 12 mesi.",
    },
    Aggregate {
        name: "Debiti finanziari oltre 12 mesi",
        definition: "Quote oltre 12 mesi di D.1 obbligazioni + D.2 obbligazioni convertibili + D.3 debiti verso soci per finanziamenti + D.4 debiti verso banche + D.5 debiti verso altri finanziatori + D.8 debiti rappresentati da titoli di credito + D.9-D.11-bis debiti verso imprese del gruppo",
        note: "Restano fuori acconti (D.6), fornitori (D.7), debiti tributari, previdenziali e altri debiti (D.12-D.14).",
    },
];

/// The aggregates named in at least one of the formulas, in the order above.
pub fn aggregates_named_in<'a>(formulas: impl Iterator<Item = &'a str>) -> Vec<Aggregate> {
    let formulas: Vec<&str> = formulas.collect();
    AGGREGATES
        .iter()
        .filter(|aggregate| {
            formulas
                .iter()
                .any(|formula| formula.contains(aggregate.name))
        })
        .copied()
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use super::super::balance_sheet_config::get_position_names;
    use super::super::calculator::calculate_selected_kpis;
    use super::super::kpi_config::get_available_kpis;
    use super::super::kpi_requirements_logic::get_kpi_requirements;
    use super::super::positions;
    use super::*;

    /// Items as printed → fields of the form. Written by hand from the labels
    /// of the form, NOT from the groups of `positions.rs`: those are what the
    /// calculator uses, and this table is here to check it.
    const ITEMS: &[(&str, &str)] = &[
        ("A crediti verso soci", "A.RICH A.NRICH"),
        ("A crediti verso soci già richiamati", "A.RICH"),
        ("A crediti verso soci non ancora richiamati", "A.NRICH"),
        ("B immobilizzazioni", "1 2 3 4 5 6 7 11 12 13 14 15 26 27 28 B3.1D 29 B3.2 B3.2.NCA 30 B3.4"),
        ("B.I immobilizzazioni immateriali", "1 2 3 4 5 6 7"),
        ("B.II immobilizzazioni materiali", "11 12 13 14 15"),
        ("B.III immobilizzazioni finanziarie", "26 27 28 B3.1D 29 B3.2 B3.2.NCA 30 B3.4"),
        ("B.III.2 crediti immobilizzati entro 12 mesi", "B3.2"),
        ("C attivo circolante", "31 32 33 34 35 39 39.NCA 40 40.NCA 41 41.NCA 42 42.NCA C2.5 C2.5.NCA 43 43.NCA 44 44.NCA 45 45.NCA C3.1 C3.2 C3.3 C3.3B 46 47 48 49 50"),
        ("C.I rimanenze", "31 32 33 34 35"),
        ("C.II crediti entro 12 mesi", "39 40 41 42 C2.5 43 44 45"),
        ("C.II crediti oltre 12 mesi", "39.NCA 40.NCA 41.NCA 42.NCA C2.5.NCA 43.NCA 44.NCA 45.NCA"),
        ("C.II.5-ter imposte anticipate entro 12 mesi", "44"),
        ("C.III attività finanziarie non immobilizzate", "C3.1 C3.2 C3.3 C3.3B 46 47 48"),
        ("C.IV disponibilità liquide", "49 50"),
        ("D ratei e risconti attivi", "51 51.NCA"),
        ("D ratei e risconti attivi entro 12 mesi", "51"),
        ("D ratei e risconti attivi oltre 12 mesi", "51.NCA"),
        ("A.I-A.IX capitale, riserve, utili e perdite", "52 53 54 55 56 57 58 59 64 65"),
        ("A.X riserva negativa per azioni proprie", "66"),
        ("B fondi per rischi e oneri", "67 68 B.3 69"),
        ("C TFR", "100"),
        ("D debiti", "70 70.CL 71 71.CL 72 72.CL 73 74 75 76 77 78 79 80 81 82 83 84 85 85.NCL 86 86.NCL 87 87.NCL"),
        ("D debiti entro 12 mesi", "70.CL 71.CL 72.CL 79 80 81 82 83 84 85 86 87"),
        ("D debiti oltre 12 mesi", "70 71 72 73 74 75 76 77 78 85.NCL 86.NCL 87.NCL"),
        ("D.1 obbligazioni oltre 12 mesi", "70"),
        ("D.2 obbligazioni convertibili oltre 12 mesi", "71"),
        ("D.3 debiti verso soci per finanziamenti oltre 12 mesi", "72"),
        ("D.4 debiti verso banche oltre 12 mesi", "73"),
        ("D.5 debiti verso altri finanziatori oltre 12 mesi", "74"),
        ("D.8 debiti rappresentati da titoli di credito oltre 12 mesi", "77"),
        ("D.9-D.11-bis debiti verso imprese del gruppo oltre 12 mesi", "78"),
        ("D.12 debiti tributari", "85 85.NCL"),
        ("D.13 debiti previdenziali", "86 86.NCL"),
        ("E ratei e risconti passivi", "88 88.NCA"),
        ("E ratei e risconti passivi entro 12 mesi", "88"),
        ("E ratei e risconti passivi oltre 12 mesi", "88.NCA"),
    ];

    /// Position → how many times it is added (+1) or subtracted (-1).
    type Weights = BTreeMap<&'static str, i32>;

    /// Reads a printed sum. Panics on any term that is neither a defined
    /// aggregate nor an item: a formula cannot name something unexplained.
    fn read_sum(text: &str) -> Weights {
        let text = text
            .strip_prefix('(')
            .and_then(|rest| rest.strip_suffix(')'))
            .unwrap_or(text);
        let (text, suffix) = match text.strip_prefix("Quote oltre 12 mesi di ") {
            Some(rest) => (rest, " oltre 12 mesi"),
            None => (text, ""),
        };
        let mut weights = Weights::new();
        for (index, part) in text.split(" + ").enumerate() {
            for (nested, term) in part.split(" − ").enumerate() {
                let sign = if nested == 0 { 1 } else { -1 };
                assert!(index > 0 || nested > 0 || !term.is_empty());
                let term = format!("{term}{suffix}");
                let aggregate = AGGREGATES.iter().find(|aggregate| aggregate.name == term);
                let inner: Weights = match aggregate {
                    Some(aggregate) => read_sum(aggregate.definition),
                    None => ITEMS
                        .iter()
                        .find(|(item, _)| *item == term)
                        .unwrap_or_else(|| panic!("printed but not defined: {term:?}"))
                        .1
                        .split(' ')
                        .map(|position| (position, 1))
                        .collect(),
                };
                for (position, weight) in inner {
                    *weights.entry(position).or_default() += sign * weight;
                }
            }
        }
        weights.retain(|_, weight| *weight != 0);
        weights
    }

    /// Numerator and, for a ratio, denominator of a printed formula.
    fn read_formula(text: &str) -> (Weights, Option<Weights>) {
        match text.split_once(" / ") {
            Some((numerator, denominator)) => (read_sum(numerator), Some(read_sum(denominator))),
            None => (read_sum(text), None),
        }
    }

    fn compute(formula: &(Weights, Option<Weights>), data: &BTreeMap<String, f64>) -> f64 {
        let sum = |weights: &Weights| -> f64 {
            weights
                .iter()
                .map(|(position, weight)| f64::from(*weight) * data[*position])
                .sum()
        };
        match &formula.1 {
            Some(denominator) => sum(&formula.0) / sum(denominator),
            None => sum(&formula.0),
        }
    }

    fn all_positions() -> Vec<&'static str> {
        positions::ASSETS_FORM_ORDER
            .iter()
            .chain(positions::EQUITY_LIABILITIES_FORM_ORDER)
            .copied()
            .collect()
    }

    /// The text on the page and the calculator are the same formula: same
    /// value on a sheet with every field filled in, same value again after
    /// changing one field at a time; a field the text names moves the result,
    /// any other field does not; and the fields tagged as needed are those.
    #[test]
    fn every_printed_formula_gives_the_calculated_value() {
        let sheet: BTreeMap<String, f64> = all_positions()
            .iter()
            .enumerate()
            .map(|(index, position)| ((*position).to_string(), 1000.0 + 37.0 * index as f64))
            .collect();
        let requirements = get_kpi_requirements();
        let kpis = get_available_kpis();
        assert_eq!(kpis.len(), 19);

        for (key, details) in &kpis {
            let text = &details.tooltip_info.formula_display;
            let formula = read_formula(text);
            let engine = |data: &BTreeMap<String, f64>| {
                calculate_selected_kpis(data, std::slice::from_ref(key))[key]
                    .value
                    .unwrap_or_else(|| panic!("{key}: no value"))
            };
            let same = |left: f64, right: f64| (left - right).abs() <= 1e-9 * left.abs().max(1.0);

            let before = engine(&sheet);
            assert!(same(before, compute(&formula, &sheet)), "{key}: {text}");

            let mut moving = BTreeSet::new();
            for position in all_positions() {
                let mut changed = sheet.clone();
                // Small enough to keep equity positive when 66 grows.
                *changed.get_mut(position).unwrap() += 5_000.0;
                let after = engine(&changed);
                assert!(
                    same(after, compute(&formula, &changed)),
                    "{key}: the printed formula is wrong on position {position}: {text}"
                );
                if !same(before, after) {
                    moving.insert(position.to_string());
                }
            }
            let named: BTreeSet<String> = formula
                .0
                .keys()
                .chain(formula.1.iter().flat_map(|weights| weights.keys()))
                .map(|position| (*position).to_string())
                .collect();
            assert_eq!(moving, named, "{key}: {text}");
            let needed: BTreeSet<String> = requirements[key].iter().cloned().collect();
            assert_eq!(needed, named, "{key}: {text}");
        }
    }

    /// The hand-written table agrees with the labels the user reads in the form.
    #[test]
    fn items_match_the_labels_of_the_form() {
        let names = get_position_names();
        let mut covered = BTreeSet::new();
        for (item, fields) in ITEMS {
            for position in fields.split(' ') {
                let label = &names[position];
                covered.insert(position);
                if item.ends_with("oltre 12 mesi") {
                    assert!(
                        label.contains("oltre") || label.contains("non correnti"),
                        "{item}: {label}"
                    );
                }
                if item.ends_with("entro 12 mesi") {
                    assert!(
                        !label.contains("oltre") && !label.contains("non correnti"),
                        "{item}: {label}"
                    );
                }
            }
        }
        assert_eq!(covered, all_positions().into_iter().collect());
    }

    #[test]
    fn only_the_aggregates_named_by_the_formulas_are_listed() {
        let names = |formulas: &[&str]| -> Vec<&str> {
            aggregates_named_in(formulas.iter().copied())
                .iter()
                .map(|aggregate| aggregate.name)
                .collect()
        };
        assert_eq!(
            names(&["C.IV disponibilità liquide / Passività correnti"]),
            ["Passività correnti"]
        );
        assert_eq!(
            names(&[
                "Patrimonio netto / Attivo fisso",
                "Attivo fisso / Totale attivo"
            ]),
            ["Totale attivo", "Attivo fisso", "Patrimonio netto"]
        );
        assert!(names(&[]).is_empty());
    }
}
