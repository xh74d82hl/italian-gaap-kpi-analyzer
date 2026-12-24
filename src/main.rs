mod app_logic;

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use askama::Template;
use axum::{
    extract::{Query, RawForm},
    http::header,
    response::{Html, IntoResponse, Redirect},
    routing::get,
    Router,
};

use app_logic::{
    balance_sheet_config::get_position_names,
    calculator::{calculate_selected_kpis, format_kpi_value, input_notes, validate_balance_sheet},
    kpi_config::get_available_kpis,
    kpi_requirements_logic::get_kpi_requirements,
    positions,
    validators::{unknown_position_fields, validate_financial_data},
};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const BIND_ADDRESS: &str = "127.0.0.1:5001";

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
    assets: Vec<PositionInput>,
    liabilities_equity: Vec<PositionInput>,
    selected_kpis: Vec<String>,
    error_count: usize,
    error: String,
}

struct PositionInput {
    pos: String,
    name: String,
    value: String,
    error: String,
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
}

struct KpiResultDisplay {
    name: String,
    value: String,
    status: String,
    message: String,
    is_ratio: bool,
    description: String,
    /// Non-blocking warning shown under a computed value.
    warning: String,
}

#[derive(Template)]
#[template(path = "error.html")]
struct ErrorTemplate {
    version: &'static str,
    message: String,
}

#[tokio::main]
async fn main() {
    let state = Arc::new(app_logic::constants::AppState::new());

    let app = Router::new()
        .route("/", get(index))
        .route("/input", get(input_page).post(process_kpi_selection))
        .route("/calculate", get(results_redirect).post(calculate_kpis))
        .route("/static/css/custom.css", get(custom_css))
        .with_state(state);

    let listener = match tokio::net::TcpListener::bind(BIND_ADDRESS).await {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!(
                "Impossibile avviare il server su http://{BIND_ADDRESS}: {error}\n\
                 La porta 5001 potrebbe essere già in uso. Chiudi l'istanza precedente e riprova."
            );
            std::process::exit(1);
        }
    };

    println!("Server running on http://{BIND_ADDRESS}");
    if let Err(error) = axum::serve(listener, app).await {
        eprintln!("Errore del server: {error}");
        std::process::exit(1);
    }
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

async fn calculate_kpis(RawForm(body): RawForm) -> Html<String> {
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
        // Re-render the form with the submitted values and inline errors.
        return Html(
            build_input_template(&selected_kpis, &form, &errors)
                .render()
                .unwrap(),
        );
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

        display_results.push(KpiResultDisplay {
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
            warning: result.details.clone().unwrap_or_default(),
        });
    }

    let edit_query = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("kpis", &selected_kpis.join(","))
        .finish();

    let template = ResultsTemplate {
        version: VERSION,
        results: display_results,
        balance_check_valid: balance.valid,
        balance_assets: format!("{:.2}", balance.assets),
        balance_liabilities_equity: format!("{:.2}", balance.liabilities_equity),
        input_notes: input_notes(&validated_data),
        edit_url: format!("/input?{edit_query}"),
    };

    Html(template.render().unwrap())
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

    let mut assets = Vec::new();
    let mut liabilities_equity = Vec::new();

    let make_item = |pos: &str| -> Option<PositionInput> {
        let name = position_names.get(pos)?;
        let field_name = format!("pos_{pos}");
        Some(PositionInput {
            pos: pos.to_string(),
            name: name.clone(),
            value: values.get(&field_name).cloned().unwrap_or_default(),
            error: errors.get(&field_name).cloned().unwrap_or_default(),
        })
    };

    // The form order (and which side a position is on) lives in `positions`.
    for pos in positions::ASSETS_FORM_ORDER {
        if let Some(item) = make_item(pos) {
            assets.push(item);
        }
    }
    for pos in positions::EQUITY_LIABILITIES_FORM_ORDER {
        if let Some(item) = make_item(pos) {
            liabilities_equity.push(item);
        }
    }

    let error_count = assets
        .iter()
        .chain(liabilities_equity.iter())
        .filter(|item| !item.error.is_empty())
        .count();

    InputTemplate {
        version: VERSION,
        assets,
        liabilities_equity,
        selected_kpis: selected_kpis.to_vec(),
        error_count,
        error: if error_count > 0 {
            "Alcuni valori non sono numeri validi. Correggi i campi evidenziati.".to_string()
        } else {
            String::new()
        },
    }
}

fn render_error(message: &str) -> Html<String> {
    let template = ErrorTemplate {
        version: VERSION,
        message: message.to_string(),
    };
    Html(template.render().unwrap())
}

fn redirect_with_error(base: &str, message: &str) -> Redirect {
    let query = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("error", message)
        .finish();
    Redirect::to(&format!("{base}?{query}"))
}
