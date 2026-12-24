mod app_logic;
pub mod interpretations;

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use askama::Template;
use axum::{
    extract::{Query, RawForm},
    http::{header, StatusCode},
    response::{Html, IntoResponse, Redirect, Response},
    routing::get,
    Router,
};

use app_logic::{
    balance_sheet_config::get_position_names,
    calculator::{calculate_selected_kpis, format_kpi_value, input_notes, validate_balance_sheet},
    kpi_config::{get_available_kpis, CNDCEC_2019_NOTE},
    kpi_requirements_logic::get_kpi_requirements,
    positions,
    validators::{unknown_position_fields, validate_financial_data},
};

const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const BIND_ADDRESS: &str = "127.0.0.1:5001";

pub type AppState = Arc<app_logic::constants::AppState>;

#[derive(Template)]
#[template(path = "select_kpi.html")]
struct SelectKpiTemplate {
    version: &'static str,
    categories: Vec<KpiCategory>,
    error: String,
}

struct KpiCategory {
    name: String,
    kpis: Vec<KpiItem>,
}

struct KpiItem {
    key: String,
    name: String,
    description: String,
}

#[derive(Template)]
#[template(path = "input.html")]
struct InputTemplate {
    version: &'static str,
    assets: Vec<PositionGroup>,
    liabilities_equity: Vec<PositionGroup>,
    selected_kpis: Vec<String>,
    /// One entry per invalid field, in form order: the error summary.
    errors: Vec<FieldError>,
}

/// A group of positions shown in one `fieldset` (art. 2424 c.c. structure).
struct PositionGroup {
    legend: &'static str,
    items: Vec<PositionInput>,
}

struct FieldError {
    pos: String,
    name: String,
    message: String,
}

struct PositionInput {
    pos: String,
    name: String,
    value: String,
    error: String,
    /// True when one of the selected KPIs uses this position.
    required: bool,
}

#[derive(Template)]
#[template(path = "results.html")]
struct ResultsTemplate {
    version: &'static str,
    results: Vec<KpiResultDisplay>,
    balance_check_valid: bool,
    balance_assets: String,
    balance_liabilities_equity: String,
    /// Notes on how the input was read (sign normalised, negative amounts).
    input_notes: Vec<String>,
    edit_url: String,
    /// Date of the calculation (dd/mm/yyyy), for the printed report.
    date: String,
    /// Sources cited by the KPIs shown, listed once at the end of the page.
    source_list: Vec<SourceDisplay>,
    /// True when at least one card shows a sector note.
    has_sector_notes: bool,
}

struct SourceDisplay {
    id: String,
    reference: String,
    /// Date the source was consulted (dd/mm/yyyy).
    consulted: String,
}

struct KpiResultDisplay {
    name: String,
    value: String,
    status: String,
    message: String,
    is_ratio: bool,
    description: String,
    /// Formula text of the KPI.
    formula: String,
    /// Sourced note shown next to the KPI (never the unsourced rules of thumb).
    note: String,
    /// "Come leggerlo": sourced interpretation text. Empty = section left out.
    reading: String,
    /// Shown after "Dipende dal settore:" when the KPI is sector-dependent.
    sector_note: String,
    /// Kind of historical reference ("prassi professionale"); empty = none.
    threshold_nature: String,
    threshold_text: String,
    /// Ids of the sources: markers linked to the list at the end of the page.
    sources: Vec<String>,
    /// Non-blocking warning shown under a computed value.
    warning: String,
}

#[derive(Template)]
#[template(path = "error.html")]
struct ErrorTemplate {
    version: &'static str,
    message: String,
}

/// Builds the application router. `main` only binds a listener and serves it,
/// so the HTTP tests can drive the same router in-process.
pub fn build_router() -> Router {
    let state: AppState = Arc::new(app_logic::constants::AppState::new());

    Router::new()
        .route("/", get(index))
        .route("/input", get(input_page).post(process_kpi_selection))
        .route("/calculate", get(results_redirect).post(calculate_kpis))
        .route("/static/css/custom.css", get(custom_css))
        .route(
            "/static/vendor/bootstrap-5.3.3/bootstrap.min.css",
            get(|| async {
                asset(
                    "text/css; charset=utf-8",
                    include_bytes!("../static/vendor/bootstrap-5.3.3/bootstrap.min.css"),
                )
            }),
        )
        .route(
            "/static/vendor/bootstrap-icons-1.11.3/bootstrap-icons.min.css",
            get(|| async {
                asset(
                    "text/css; charset=utf-8",
                    include_bytes!(
                        "../static/vendor/bootstrap-icons-1.11.3/bootstrap-icons.min.css"
                    ),
                )
            }),
        )
        .route(
            "/static/vendor/bootstrap-icons-1.11.3/fonts/bootstrap-icons.woff2",
            get(|| async {
                asset(
                    "font/woff2",
                    include_bytes!(
                        "../static/vendor/bootstrap-icons-1.11.3/fonts/bootstrap-icons.woff2"
                    ),
                )
            }),
        )
        .route(
            "/static/vendor/bootstrap-icons-1.11.3/fonts/bootstrap-icons.woff",
            get(|| async {
                asset(
                    "font/woff",
                    include_bytes!(
                        "../static/vendor/bootstrap-icons-1.11.3/fonts/bootstrap-icons.woff"
                    ),
                )
            }),
        )
        .fallback(not_found)
        .with_state(state)
}

async fn index(Query(query): Query<BTreeMap<String, String>>) -> Html<String> {
    let available_kpis = get_available_kpis();
    let mut categories: BTreeMap<String, Vec<KpiItem>> = BTreeMap::new();

    for (key, details) in available_kpis {
        categories
            .entry(details.category_display.clone())
            .or_default()
            .push(KpiItem {
                key,
                name: details.name_display,
                description: details.description_short,
            });
    }

    // Keep the categories in a stable, domain-driven order instead of relying on
    // the map's alphabetical order.
    const CATEGORY_ORDER: &[&str] = &[
        "Indici di Liquidità",
        "Indici di Indebitamento",
        "Indici di Struttura",
        "Indici di Copertura",
        "Indici di Patrimonio",
        "Indici di Leva Finanziaria",
    ];

    let mut ordered: Vec<KpiCategory> = categories
        .into_iter()
        .map(|(name, kpis)| KpiCategory { name, kpis })
        .collect();
    ordered.sort_by_key(|category| {
        CATEGORY_ORDER
            .iter()
            .position(|name| *name == category.name)
            .unwrap_or(usize::MAX)
    });

    let template = SelectKpiTemplate {
        version: VERSION,
        categories: ordered,
        error: query.get("error").cloned().unwrap_or_default(),
    };

    Html(template.render().unwrap())
}

async fn input_page(
    Query(query): Query<BTreeMap<String, String>>,
) -> Result<Html<String>, Redirect> {
    let selected_kpis = parse_selected_kpis(query.get("kpis"));

    if selected_kpis.is_empty() {
        return Err(redirect_with_error(
            "/",
            "Seleziona almeno un KPI prima di inserire i dati.",
        ));
    }

    Ok(Html(
        build_input_template(&selected_kpis, &BTreeMap::new(), &BTreeMap::new())
            .render()
            .unwrap(),
    ))
}

async fn process_kpi_selection(RawForm(body): RawForm) -> Redirect {
    let available_kpis = get_available_kpis();

    let mut selected_kpis: Vec<String> = url::form_urlencoded::parse(&body)
        .filter(|(key, _)| key == "kpi_keys")
        .map(|(_, value)| value.into_owned())
        .filter(|key| available_kpis.contains_key(key))
        .collect();

    let mut seen = HashSet::new();
    selected_kpis.retain(|key| seen.insert(key.clone()));

    if selected_kpis.is_empty() {
        return redirect_with_error("/", "Seleziona almeno un KPI.");
    }

    let query = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("kpis", &selected_kpis.join(","))
        .finish();

    Redirect::to(&format!("/input?{query}"))
}

async fn results_redirect() -> Redirect {
    Redirect::to("/")
}

/// The stylesheet is compiled into the binary so a standalone executable works
/// even when it is launched outside the repository (as in the release archive).
async fn custom_css() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
        include_str!("../static/css/custom.css"),
    )
}

/// Vendored third-party assets (Bootstrap, MIT) are compiled into the binary
/// too: the app makes no request to any other host.
fn asset(content_type: &'static str, bytes: &'static [u8]) -> Response {
    ([(header::CONTENT_TYPE, content_type)], bytes).into_response()
}

async fn not_found() -> Response {
    let template = ErrorTemplate {
        version: VERSION,
        message: "Pagina non trovata.".to_string(),
    };
    (StatusCode::NOT_FOUND, Html(template.render().unwrap())).into_response()
}

async fn calculate_kpis(RawForm(body): RawForm) -> Response {
    let available_kpis = get_available_kpis();
    let kpi_requirements = get_kpi_requirements();

    // Extract the repeated kpi_keys[] fields and the pos_* values.
    let mut form: BTreeMap<String, String> = BTreeMap::new();
    let mut selected_kpis: Vec<String> = Vec::new();

    for (key, value) in url::form_urlencoded::parse(&body) {
        let value = value.into_owned();
        if key == "kpi_keys[]" || key == "kpi_keys" {
            if available_kpis.contains_key(&value) {
                selected_kpis.push(value);
            }
        } else if key.starts_with("pos_") {
            form.insert(key.into_owned(), value);
        }
    }

    let mut seen = HashSet::new();
    selected_kpis.retain(|key| seen.insert(key.clone()));

    if selected_kpis.is_empty() {
        return render_error("Nessun KPI selezionato. Torna alla selezione dei KPI.");
    }

    // Positions needed by the selected KPIs...
    let mut positions_to_validate: Vec<String> = Vec::new();
    for kpi_key in &selected_kpis {
        if let Some(requirements) = kpi_requirements.get(kpi_key) {
            for position in requirements {
                if !positions_to_validate.contains(position) {
                    positions_to_validate.push(position.clone());
                }
            }
        }
    }

    // ...plus every other position the user actually filled in, so a typo in a
    // non-required field is reported instead of being silently ignored.
    for field in form.keys() {
        if let Some(position) = field.strip_prefix("pos_") {
            if !positions_to_validate.iter().any(|p| p == position) {
                positions_to_validate.push(position.to_string());
            }
        }
    }

    // Fields that are not positions of the form are rejected (finding F5/F17).
    let unknown_fields = unknown_position_fields(&form, &get_position_names());
    if !unknown_fields.is_empty() {
        return render_error(&format!(
            "Campi non riconosciuti: {}. Torna al modulo e reinserisci i dati.",
            unknown_fields.join(", ")
        ));
    }

    let (validated_data, errors) = validate_financial_data(&form, &positions_to_validate);

    if !errors.is_empty() {
        // Re-render the form with the submitted values, the error summary
        // and the message next to each invalid field.
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Html(
                build_input_template(&selected_kpis, &form, &errors)
                    .render()
                    .unwrap(),
            ),
        )
            .into_response();
    }

    let results = calculate_selected_kpis(&validated_data, &selected_kpis);
    let balance = validate_balance_sheet(&validated_data);

    let mut display_results = Vec::new();
    for key in &selected_kpis {
        let Some(result) = results.get(key) else {
            continue;
        };
        let Some(kpi_details) = available_kpis.get(key) else {
            continue;
        };

        let value_str = result
            .value
            .filter(|value| value.is_finite())
            .map(|value| format_kpi_value(value, kpi_details.is_ratio))
            .unwrap_or_default();

        let reading = interpretations::interpretations()
            .and_then(|all| all.kpis.get(key).map(|entry| (all, entry)));
        let threshold = reading.and_then(|(_, entry)| entry.threshold.as_ref());

        display_results.push(KpiResultDisplay {
            reading: reading.map_or_else(String::new, |(_, entry)| entry.text_it.clone()),
            sector_note: reading
                .and_then(|(_, entry)| entry.sector_note_for_display())
                .unwrap_or_default()
                .to_string(),
            threshold_nature: threshold.map_or_else(String::new, |t| t.nature.clone()),
            threshold_text: threshold.map_or_else(String::new, |t| t.text_it.clone()),
            sources: reading.map_or_else(Vec::new, |(all, _)| all.source_ids(key)),
            name: kpi_details.name_display.clone(),
            value: value_str,
            status: result.status.clone(),
            message: if result.message.is_empty() {
                "Valore non calcolabile.".to_string()
            } else {
                result.message.clone()
            },
            is_ratio: kpi_details.is_ratio,
            description: kpi_details.description_short.clone(),
            formula: kpi_details.tooltip_info.formula_display.clone(),
            note: if kpi_details.cndcec_2019_index {
                CNDCEC_2019_NOTE.to_string()
            } else {
                String::new()
            },
            warning: result.details.clone().unwrap_or_default(),
        });
    }

    let edit_query = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("kpis", &selected_kpis.join(","))
        .finish();

    // Only the sources cited by the KPIs on this page, in id order.
    let cited: HashSet<&str> = display_results
        .iter()
        .flat_map(|result| result.sources.iter().map(String::as_str))
        .collect();
    let source_list: Vec<SourceDisplay> = interpretations::interpretations()
        .map(|all| {
            all.sources
                .iter()
                .filter(|(id, _)| cited.contains(id.as_str()))
                .map(|(id, source)| SourceDisplay {
                    id: id.clone(),
                    reference: source.reference.clone(),
                    consulted: italian_date(&source.consulted),
                })
                .collect()
        })
        .unwrap_or_default();
    let has_sector_notes = display_results
        .iter()
        .any(|result| !result.sector_note.is_empty());

    let template = ResultsTemplate {
        version: VERSION,
        results: display_results,
        balance_check_valid: balance.valid,
        balance_assets: format!("{:.2}", balance.assets),
        balance_liabilities_equity: format!("{:.2}", balance.liabilities_equity),
        input_notes: input_notes(&validated_data),
        edit_url: format!("/input?{edit_query}"),
        date: chrono::Local::now().format("%d/%m/%Y").to_string(),
        source_list,
        has_sector_notes,
    };

    Html(template.render().unwrap()).into_response()
}

/// "2026-12-24" -> "24/12/2026"; anything else is shown as it is.
fn italian_date(iso: &str) -> String {
    let parts: Vec<&str> = iso.split('-').collect();
    match parts.as_slice() {
        [year, month, day] if year.len() == 4 => format!("{day}/{month}/{year}"),
        _ => iso.to_string(),
    }
}

fn parse_selected_kpis(raw: Option<&String>) -> Vec<String> {
    let available_kpis = get_available_kpis();
    let mut seen = HashSet::new();

    raw.map(|value| {
        value
            .split(',')
            .map(str::trim)
            .filter(|key| !key.is_empty() && available_kpis.contains_key(*key))
            .filter(|key| seen.insert((*key).to_string()))
            .map(str::to_string)
            .collect()
    })
    .unwrap_or_default()
}

fn build_input_template(
    selected_kpis: &[String],
    values: &BTreeMap<String, String>,
    errors: &BTreeMap<String, String>,
) -> InputTemplate {
    let position_names = get_position_names();

    // Positions used by the selected KPIs: tagged in the form. The other
    // positions stay, because the balance check needs the whole balance sheet.
    let kpi_requirements = get_kpi_requirements();
    let required: HashSet<&str> = selected_kpis
        .iter()
        .filter_map(|key| kpi_requirements.get(key))
        .flatten()
        .map(String::as_str)
        .collect();

    let make_item = |pos: &str| -> Option<PositionInput> {
        let name = position_names.get(pos)?;
        let field_name = format!("pos_{pos}");
        Some(PositionInput {
            pos: pos.to_string(),
            name: name.clone(),
            value: values.get(&field_name).cloned().unwrap_or_default(),
            error: errors.get(&field_name).cloned().unwrap_or_default(),
            required: required.contains(pos),
        })
    };

    // The form order (and which side a position is on) lives in `positions`;
    // the groups below only decide under which legend a position is shown.
    let group = |order: &[&str], groups: &[(&'static str, &[&str])], fallback: &'static str| {
        let mut result: Vec<PositionGroup> = Vec::new();
        for pos in order {
            let Some(item) = make_item(pos) else { continue };
            let legend = groups
                .iter()
                .find(|(_, members)| members.contains(pos))
                .map_or(fallback, |(legend, _)| *legend);
            match result.last_mut() {
                Some(last) if last.legend == legend => last.items.push(item),
                _ => result.push(PositionGroup {
                    legend,
                    items: vec![item],
                }),
            }
        }
        result
    };

    let assets = group(positions::ASSETS_FORM_ORDER, ASSET_GROUPS, "C.II) Crediti");
    let liabilities_equity = group(
        positions::EQUITY_LIABILITIES_FORM_ORDER,
        EQUITY_LIABILITY_GROUPS,
        "D) Debiti",
    );

    let field_errors = assets
        .iter()
        .chain(liabilities_equity.iter())
        .flat_map(|group| group.items.iter())
        .filter(|item| !item.error.is_empty())
        .map(|item| FieldError {
            pos: item.pos.clone(),
            name: item.name.clone(),
            message: item.error.clone(),
        })
        .collect();

    InputTemplate {
        version: VERSION,
        assets,
        liabilities_equity,
        selected_kpis: selected_kpis.to_vec(),
        errors: field_errors,
    }
}

/// Legends of the asset side, art. 2424 c.c. Positions not listed here are the
/// receivables of class C.II.
const ASSET_GROUPS: &[(&str, &[&str])] = &[
    (
        "A) Crediti verso soci per versamenti ancora dovuti",
        &["A.RICH", "A.NRICH"],
    ),
    (
        "B.I) Immobilizzazioni immateriali",
        positions::INTANGIBLE_ASSETS,
    ),
    (
        "B.II) Immobilizzazioni materiali",
        positions::TANGIBLE_ASSETS,
    ),
    (
        "B.III) Immobilizzazioni finanziarie",
        positions::FINANCIAL_FIXED_ASSETS,
    ),
    ("C.I) Rimanenze", &["31", "32", "33", "34", "35"]),
    (
        "C.III) Attività finanziarie che non costituiscono immobilizzazioni",
        positions::CURRENT_FINANCIAL_ASSETS,
    ),
    ("C.IV) Disponibilità liquide", positions::CASH),
    ("D) Ratei e risconti attivi", &["51", "51.NCA"]),
];

/// Legends of the equity and liabilities side. Positions not listed here are
/// the debts of class D.
const EQUITY_LIABILITY_GROUPS: &[(&str, &[&str])] = &[
    ("A) Patrimonio netto", positions::TOTAL_EQUITY),
    ("B) Fondi per rischi e oneri", positions::PROVISIONS),
    (
        "C) Trattamento di fine rapporto di lavoro subordinato",
        positions::TFR,
    ),
    ("E) Ratei e risconti passivi", &["88", "88.NCA"]),
];

fn render_error(message: &str) -> Response {
    let template = ErrorTemplate {
        version: VERSION,
        message: message.to_string(),
    };
    (StatusCode::BAD_REQUEST, Html(template.render().unwrap())).into_response()
}

fn redirect_with_error(base: &str, message: &str) -> Redirect {
    let query = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("error", message)
        .finish();
    Redirect::to(&format!("{base}?{query}"))
}
