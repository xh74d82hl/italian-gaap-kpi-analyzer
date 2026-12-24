mod app_logic;
pub mod interpretations;

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use askama::Template;
use axum::{
    body::Bytes,
    extract::{rejection::RawFormRejection, Query, RawForm},
    http::{header, HeaderValue, StatusCode},
    middleware,
    response::{Html, IntoResponse, Redirect, Response},
    routing::get,
    Router,
};

use app_logic::{
    amounts::format_amount_it,
    balance_sheet_config::get_position_names,
    calculator::{
        calculate_selected_kpis, format_kpi_value, input_notes, validate_balance_sheet,
        STATUS_NOT_AVAILABLE, STATUS_OK,
    },
    formulas::{aggregates_named_in, Aggregate},
    kpi_config::{get_available_kpis, CNDCEC_2019_NOTE},
    kpi_requirements_logic::get_kpi_requirements,
    positions,
    validators::{thousands_reading_notes, unknown_position_fields, validate_financial_data},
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
    /// Amounts typed so far, carried as hidden fields when the user comes back
    /// from the input or the results page. Empty on an ordinary visit.
    typed_values: Vec<(String, String)>,
}

struct KpiCategory {
    name: String,
    kpis: Vec<KpiItem>,
}

struct KpiItem {
    key: String,
    name: String,
    description: String,
    checked: bool,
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
    /// "ok", "off", "empty" (no amount other than zero) or "unknown" (a total is
    /// not a finite number).
    balance_state: &'static str,
    balance_difference: String,
    /// Definitions of the aggregates named by the formulas on this page.
    aggregates: Vec<Aggregate>,
    /// Amounts where a single dot was read as a thousands separator (W2).
    thousands_notes: Vec<ThousandsNote>,
    /// For "Modifica dati" and "Cambia selezione KPI": the KPIs and the
    /// amounts as typed.
    selected_kpis: Vec<String>,
    typed_values: Vec<(String, String)>,
    balance_assets: String,
    balance_liabilities_equity: String,
    /// Notes on how the input was read (sign normalised, negative amounts).
    input_notes: Vec<String>,
    /// Date of the calculation (dd/mm/yyyy), for the printed report.
    date: String,
    /// Sources cited by the KPIs shown, listed once at the end of the page.
    source_list: Vec<SourceDisplay>,
    /// True when at least one card shows a sector note.
    has_sector_notes: bool,
}

/// "scritto «1.234», letto come 1.234,00 euro".
struct ThousandsNote {
    pos: String,
    label: String,
    typed: String,
    read: String,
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
        .route("/edit", get(results_redirect).post(edit_data))
        .route("/select", get(results_redirect).post(change_selection))
        .route("/static/css/custom.css", get(custom_css))
        .route("/static/js/app.js", get(app_js))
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
        .layer(middleware::map_response(security_headers))
        .with_state(state)
}

async fn index(Query(query): Query<BTreeMap<String, String>>) -> Html<String> {
    let error = query
        .get("error")
        .map(|code| selection_error_text(code))
        .unwrap_or_default();
    Html(
        build_selection_template(&[], &BTreeMap::new(), error)
            .render()
            .unwrap(),
    )
}

/// The selection page: the KPIs in `ticked` are already chosen and the amounts
/// in `form` travel with the page as hidden fields.
fn build_selection_template(
    ticked: &[String],
    form: &BTreeMap<String, String>,
    error: &str,
) -> SelectKpiTemplate {
    let available_kpis = get_available_kpis();
    let mut categories: BTreeMap<String, Vec<KpiItem>> = BTreeMap::new();

    for (key, details) in available_kpis {
        categories
            .entry(details.category_display.clone())
            .or_default()
            .push(KpiItem {
                checked: ticked.contains(&key),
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

    SelectKpiTemplate {
        version: VERSION,
        categories: ordered,
        error: error.to_string(),
        typed_values: typed_values(form),
    }
}

/// The amounts actually typed, as typed, for the hidden fields of a page.
fn typed_values(form: &BTreeMap<String, String>) -> Vec<(String, String)> {
    form.iter()
        .filter(|(_, value)| !value.trim().is_empty())
        .map(|(field, value)| (field.clone(), value.clone()))
        .collect()
}

async fn input_page(
    Query(query): Query<BTreeMap<String, String>>,
) -> Result<Html<String>, Redirect> {
    let selected_kpis = parse_selected_kpis(query.get("kpis"));

    if selected_kpis.is_empty() {
        return Err(redirect_with_error("/", ERROR_NO_KPI_INPUT));
    }

    Ok(Html(
        build_input_template(&selected_kpis, &BTreeMap::new(), &BTreeMap::new())
            .render()
            .unwrap(),
    ))
}

/// The choice made on the selection page. On an ordinary visit it redirects to
/// the input page with the KPI keys in the query string. When amounts travel
/// with the form ("Cambia selezione KPI") the page is rendered directly:
/// amounts are confidential and never go into a URL.
async fn process_kpi_selection(form: Result<RawForm, RawFormRejection>) -> Response {
    let (submission, repeated) = match form_body(form) {
        Ok(body) => parse_submission(&body),
        Err(response) => return response,
    };
    let Submission {
        selected_kpis,
        form,
    } = submission;

    if !form.is_empty() {
        if let Err(response) = check_positions(&form, &repeated) {
            return response;
        }
        if selected_kpis.is_empty() {
            let page = build_selection_template(&[], &form, selection_error_text(ERROR_NO_KPI));
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                Html(page.render().unwrap()),
            )
                .into_response();
        }
        let page = build_input_template(&selected_kpis, &form, &BTreeMap::new());
        return Html(page.render().unwrap()).into_response();
    }

    if selected_kpis.is_empty() {
        return redirect_with_error("/", ERROR_NO_KPI).into_response();
    }

    let query = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("kpis", &selected_kpis.join(","))
        .finish();

    Redirect::to(&format!("/input?{query}")).into_response()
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

/// Page script, compiled in like the stylesheet. No inline script anywhere.
async fn app_js() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
        include_str!("../static/js/app.js"),
    )
}

async fn not_found() -> Response {
    render_error_page(StatusCode::NOT_FOUND, "Pagina non trovata.")
}

/// Only the app's own files: styles, script, fonts and the images Bootstrap's
/// stylesheet embeds as `data:` URIs. No inline script or style is allowed.
pub const CONTENT_SECURITY_POLICY: &str = "default-src 'self'; img-src 'self' data:; \
     object-src 'none'; base-uri 'self'; form-action 'self'; frame-ancestors 'self'";

/// Defensive headers on every response; pages (and redirects) are never cached
/// because they carry confidential figures.
async fn security_headers(mut response: Response) -> Response {
    let headers = response.headers_mut();
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(CONTENT_SECURITY_POLICY),
    );
    let is_static_asset = headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| !value.starts_with("text/html") && !value.starts_with("text/plain"));
    if !is_static_asset {
        headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }
    response
}

/// Body of a form request, or the Italian error page for a body that is too
/// large (413), not a form (415) or unreadable (400).
#[allow(clippy::result_large_err)]
fn form_body(form: Result<RawForm, RawFormRejection>) -> Result<Bytes, Response> {
    match form {
        Ok(RawForm(body)) => Ok(body),
        Err(rejection) => {
            let status = rejection.status();
            let message = match status {
                StatusCode::PAYLOAD_TOO_LARGE => {
                    "I dati inviati sono troppo grandi. Torna al modulo e controlla gli importi inseriti."
                }
                StatusCode::UNSUPPORTED_MEDIA_TYPE => {
                    "Formato della richiesta non supportato. Usa i moduli dell'applicazione."
                }
                _ => "Richiesta non leggibile. Torna al modulo e riprova.",
            };
            Err(render_error_page(status, message))
        }
    }
}

/// What a submitted form contains: the selected KPIs and the `pos_*` fields
/// as typed.
struct Submission {
    selected_kpis: Vec<String>,
    form: BTreeMap<String, String>,
}

/// Reads the repeated `kpi_keys[]` fields (unknown keys are dropped) and the
/// `pos_*` values. Also returns the `pos_*` fields sent more than once.
fn parse_submission(body: &[u8]) -> (Submission, Vec<String>) {
    let available_kpis = get_available_kpis();

    let mut form: BTreeMap<String, String> = BTreeMap::new();
    let mut selected_kpis: Vec<String> = Vec::new();
    let mut repeated: Vec<String> = Vec::new();

    for (key, value) in url::form_urlencoded::parse(body) {
        let value = value.into_owned();
        if key == "kpi_keys[]" || key == "kpi_keys" {
            if available_kpis.contains_key(&value) {
                selected_kpis.push(value);
            }
        } else if key.starts_with("pos_") {
            let key = key.into_owned();
            if form.insert(key.clone(), value).is_some() && !repeated.contains(&key) {
                repeated.push(key);
            }
        }
    }

    let mut seen = HashSet::new();
    selected_kpis.retain(|key| seen.insert(key.clone()));

    let submission = Submission {
        selected_kpis,
        form,
    };
    (submission, repeated)
}

/// A submission that must carry at least one valid KPI and only known
/// positions, each sent once; anything else gets the error page.
#[allow(clippy::result_large_err)]
fn read_submission(form: Result<RawForm, RawFormRejection>) -> Result<Submission, Response> {
    let (submission, repeated) = parse_submission(&form_body(form)?);

    if submission.selected_kpis.is_empty() {
        return Err(render_error(
            "Nessun KPI selezionato. Torna alla selezione dei KPI.",
        ));
    }
    check_positions(&submission.form, &repeated)?;

    Ok(submission)
}

/// Refuses `pos_*` fields sent twice or that are not positions of the form.
#[allow(clippy::result_large_err)]
fn check_positions(form: &BTreeMap<String, String>, repeated: &[String]) -> Result<(), Response> {
    // A position sent twice is ambiguous: refuse instead of keeping the last.
    if !repeated.is_empty() {
        return Err(render_error(&format!(
            "Campi ripetuti: {}. Ogni voce va inviata una sola volta: torna al modulo e reinserisci i dati.",
            repeated.join(", ")
        )));
    }

    // Fields that are not positions of the form are rejected (finding F5/F17).
    let unknown_fields = unknown_position_fields(form, &get_position_names());
    if !unknown_fields.is_empty() {
        return Err(render_error(&format!(
            "Campi non riconosciuti: {}. Torna al modulo e reinserisci i dati.",
            unknown_fields.join(", ")
        )));
    }

    Ok(())
}

/// "Modifica dati" on the results page: shows the input form again with the
/// amounts as they were typed. A real form post, so it works without
/// JavaScript and does not depend on the browser restoring the page.
async fn edit_data(form: Result<RawForm, RawFormRejection>) -> Response {
    let Submission {
        selected_kpis,
        form,
    } = match read_submission(form) {
        Ok(submission) => submission,
        Err(response) => return response,
    };

    Html(
        build_input_template(&selected_kpis, &form, &BTreeMap::new())
            .render()
            .unwrap(),
    )
    .into_response()
}

/// "Cambia selezione KPI" on the results page and "Indietro" on the input
/// page: the selection page with the current KPIs ticked, carrying the amounts
/// as typed. Amounts are not validated here, so a mistyped one survives too.
async fn change_selection(form: Result<RawForm, RawFormRejection>) -> Response {
    let Submission {
        selected_kpis,
        form,
    } = match read_submission(form) {
        Ok(submission) => submission,
        Err(response) => return response,
    };

    Html(
        build_selection_template(&selected_kpis, &form, "")
            .render()
            .unwrap(),
    )
    .into_response()
}

const NOT_FINITE_MESSAGE: &str =
    "Valore non determinabile: gli importi inseriti sono troppo grandi per il calcolo.";

/// Status, value and message of a KPI as shown. A value that is not a finite
/// number is never shown as computed: it becomes "n.d." with a message.
fn kpi_display_state(
    value: Option<f64>,
    status: &str,
    message: &str,
    is_ratio: bool,
) -> (String, String, String) {
    match value {
        Some(value) if status == STATUS_OK && value.is_finite() => (
            status.to_string(),
            format_kpi_value(value, is_ratio),
            message.to_string(),
        ),
        _ if status == STATUS_OK => (
            STATUS_NOT_AVAILABLE.to_string(),
            String::new(),
            NOT_FINITE_MESSAGE.to_string(),
        ),
        _ => (
            status.to_string(),
            String::new(),
            if message.is_empty() {
                "Valore non calcolabile.".to_string()
            } else {
                message.to_string()
            },
        ),
    }
}

/// An amount of the balance line in Italian notation (4.170.000,00); never
/// "inf" or "NaN": a value that is not finite reads "n.d.".
fn balance_amount(value: f64) -> String {
    format_amount_it(value)
}

async fn calculate_kpis(form: Result<RawForm, RawFormRejection>) -> Response {
    let available_kpis = get_available_kpis();
    let kpi_requirements = get_kpi_requirements();

    let Submission {
        selected_kpis,
        form,
    } = match read_submission(form) {
        Ok(submission) => submission,
        Err(response) => return response,
    };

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

        let (status, value_str, message) = kpi_display_state(
            result.value,
            &result.status,
            &result.message,
            kpi_details.is_ratio,
        );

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
            status,
            message,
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

    // "empty" when there is nothing to check, "ok", "off" (with the difference)
    // or "unknown" when a total is not a finite number: the page never prints
    // "inf" or "NaN".
    let balance_difference = balance.assets - balance.liabilities_equity;
    let balance_state = if validated_data.values().all(|value| *value == 0.0) {
        "empty"
    } else if !balance_difference.is_finite() {
        "unknown"
    } else if balance.valid {
        "ok"
    } else {
        "off"
    };

    // Amounts typed with a single dot that was read as a thousands separator
    // (1.234 -> 1234): one line above the results and the full list after the
    // summary, in the order of the form so that it can be checked against the
    // balance sheet. A position the form does not list would go last, never lost.
    let position_names = get_position_names();
    let form_index = |pos: &str| {
        positions::ASSETS_FORM_ORDER
            .iter()
            .chain(positions::EQUITY_LIABILITIES_FORM_ORDER)
            .position(|listed| *listed == pos)
            .unwrap_or(usize::MAX)
    };
    let mut thousands_readings = thousands_reading_notes(&form, &positions_to_validate);
    thousands_readings.sort_by_key(|(pos, _, _)| form_index(pos));
    let thousands_notes: Vec<ThousandsNote> = thousands_readings
        .into_iter()
        .map(|(pos, typed, value)| ThousandsNote {
            label: position_names.get(&pos).cloned().unwrap_or_default(),
            pos,
            typed,
            read: format_amount_it(value),
        })
        .collect();

    let aggregates =
        aggregates_named_in(display_results.iter().map(|result| result.formula.as_str()));

    let template = ResultsTemplate {
        version: VERSION,
        aggregates,
        results: display_results,
        thousands_notes,
        balance_state,
        balance_difference: balance_amount(balance_difference.abs()),
        balance_assets: balance_amount(balance.assets),
        balance_liabilities_equity: balance_amount(balance.liabilities_equity),
        typed_values: typed_values(&form),
        selected_kpis: selected_kpis.clone(),
        input_notes: input_notes(&validated_data),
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
    render_error_page(StatusCode::BAD_REQUEST, message)
}

fn render_error_page(status: StatusCode, message: &str) -> Response {
    let template = ErrorTemplate {
        version: VERSION,
        message: message.to_string(),
    };
    (status, Html(template.render().unwrap())).into_response()
}

/// Error codes of the selection page. The query string carries a code, never
/// a sentence: free text is not echoed.
const ERROR_NO_KPI: &str = "no_kpi";
const ERROR_NO_KPI_INPUT: &str = "no_kpi_input";

fn selection_error_text(code: &str) -> &'static str {
    match code {
        ERROR_NO_KPI => "Seleziona almeno un KPI.",
        ERROR_NO_KPI_INPUT => "Seleziona almeno un KPI prima di inserire i dati.",
        _ => "Operazione non riuscita.",
    }
}

fn redirect_with_error(base: &str, code: &str) -> Redirect {
    let query = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("error", code)
        .finish();
    Redirect::to(&format!("{base}?{query}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_that_is_not_finite_is_never_shown_as_computed() {
        for value in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
            let (status, shown, message) = kpi_display_state(Some(value), STATUS_OK, "", true);
            assert_eq!(status, STATUS_NOT_AVAILABLE);
            assert!(shown.is_empty());
            assert_eq!(message, NOT_FINITE_MESSAGE);
        }
        let (status, shown, message) = kpi_display_state(None, STATUS_OK, "", true);
        assert_eq!(status, STATUS_NOT_AVAILABLE);
        assert!(shown.is_empty() && !message.is_empty());

        let (status, shown, _) = kpi_display_state(Some(2.5), STATUS_OK, "", true);
        assert_eq!((status.as_str(), shown.as_str()), (STATUS_OK, "2,5000"));
        let (status, _, message) = kpi_display_state(None, "not_meaningful", "PN negativo", true);
        assert_eq!(
            (status.as_str(), message.as_str()),
            ("not_meaningful", "PN negativo")
        );
    }

    #[test]
    fn balance_amounts_never_print_inf_or_nan() {
        assert_eq!(balance_amount(f64::INFINITY), "n.d.");
        assert_eq!(balance_amount(f64::NAN), "n.d.");
        assert_eq!(balance_amount(60.0), "60,00");
        assert_eq!(balance_amount(4_170_000.0), "4.170.000,00");
    }

    #[test]
    fn selection_errors_are_fixed_sentences() {
        assert_eq!(selection_error_text("no_kpi"), "Seleziona almeno un KPI.");
        assert_eq!(selection_error_text("<script>"), "Operazione non riuscita.");
    }
}
