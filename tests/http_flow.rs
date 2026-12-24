//! HTTP flow tests: select KPIs -> input -> results, driven in-process through
//! the router with `tower::ServiceExt::oneshot` (no socket, no port 5001).
//!
//! The balance sheets come from `tests/golden/cases.json` (invented companies,
//! values worked out independently of the code) and are mapped to form fields
//! with `tests/golden/mapping.json`.

use axum::body::Body;
use axum::http::{header, HeaderMap, Request, StatusCode};
use http_body_util::BodyExt;
use italian_gaap_kpi_analyzer::build_router;
use serde_json::Value;
use tower::ServiceExt;

const FORM: &str = "application/x-www-form-urlencoded";

async fn send(request: Request<Body>) -> (StatusCode, HeaderMap, String) {
    let response = build_router().oneshot(request).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        headers,
        String::from_utf8_lossy(&bytes).into_owned(),
    )
}

async fn get(uri: &str) -> (StatusCode, HeaderMap, String) {
    send(Request::get(uri).body(Body::empty()).unwrap()).await
}

async fn post_form(uri: &str, body: impl Into<Body>) -> (StatusCode, HeaderMap, String) {
    send(
        Request::post(uri)
            .header(header::CONTENT_TYPE, FORM)
            .body(body.into())
            .unwrap(),
    )
    .await
}

fn encode(pairs: &[(String, String)]) -> String {
    url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(pairs)
        .finish()
}

fn pairs(entries: &[(&str, &str)]) -> Vec<(String, String)> {
    entries
        .iter()
        .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
        .collect()
}

fn location(headers: &HeaderMap) -> String {
    headers
        .get(header::LOCATION)
        .map(|value| value.to_str().unwrap().to_string())
        .unwrap_or_default()
}

fn golden(file: &str) -> Value {
    let path = format!("{}/tests/golden/{file}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn golden_case(id: &str) -> Value {
    golden("cases.json")["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["id"] == id)
        .unwrap_or_else(|| panic!("golden case {id} not found"))
        .clone()
}

/// KPI number ("1".."19") -> key used by the form, from mapping.json.
fn kpi_keys() -> Vec<(String, String)> {
    let mapping = golden("mapping.json");
    let mut keys: Vec<(String, String)> = mapping["kpi_number_to_code_key"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(number, key)| (number.clone(), key.as_str().unwrap().to_string()))
        .collect();
    keys.sort_by_key(|(number, _)| number.parse::<u32>().unwrap());
    keys
}

/// Form fields of a golden case, following the `load_into` / `amount_rule`
/// entries of mapping.json. `null` inputs are left out.
fn golden_fields(case: &Value) -> Vec<(String, String)> {
    let mapping = golden("mapping.json");
    let inputs = case["inputs"].as_object().unwrap();
    let amount = |code: &str| inputs.get(code).and_then(Value::as_f64);

    let b_iii_entro = amount("Att.B.III.entro").unwrap_or(0.0);
    let d_12 = amount("Pas.D.12").unwrap_or(0.0);
    let d_13 = amount("Pas.D.13").unwrap_or(0.0);
    let d_entro = amount("Pas.D.entro").unwrap_or(0.0);
    assert!(
        d_12 + d_13 <= d_entro,
        "this helper only handles D.12 + D.13 within D.entro"
    );

    let mut fields = Vec::new();
    for (code, line) in mapping["lines"].as_object().unwrap() {
        let Some(value) = amount(code) else { continue };
        let value = match code.as_str() {
            "Att.B.III" => value - b_iii_entro,
            "Pas.D.entro" => value - d_12 - d_13,
            _ => value,
        };
        let position = line["load_into"].as_str().unwrap();
        fields.push((format!("pos_{position}"), format!("{value}")));
    }
    fields
}

fn calculate_body(kpis: &[&str], fields: &[(String, String)]) -> String {
    let mut all: Vec<(String, String)> = kpis
        .iter()
        .map(|key| ("kpi_keys[]".to_string(), (*key).to_string()))
        .collect();
    all.extend_from_slice(fields);
    encode(&all)
}

/// Italian notation, written here independently of the engine formatter:
/// 4170000 with 2 decimals -> "4.170.000,00"; 2.5 with 4 -> "2,5000".
fn italian(value: f64, decimals: usize) -> String {
    let plain = format!("{:.*}", decimals, value.abs());
    let (integer, fraction) = plain.split_once('.').unwrap_or((plain.as_str(), ""));
    let mut grouped = String::new();
    for (index, digit) in integer.chars().enumerate() {
        if index > 0 && (integer.len() - index) % 3 == 0 {
            grouped.push('.');
        }
        grouped.push(digit);
    }
    let sign = if value < 0.0 { "-" } else { "" };
    if decimals == 0 {
        format!("{sign}{grouped}")
    } else {
        format!("{sign}{grouped},{fraction}")
    }
}

fn count(haystack: &str, needle: &str) -> usize {
    haystack.matches(needle).count()
}

// ---------------------------------------------------------------- selection

#[tokio::test]
async fn index_renders_and_lists_all_19_kpis() {
    let (status, _, body) = get("/").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(count(&body, "class=\"form-check-input\""), 19);
    let keys = kpi_keys();
    assert_eq!(keys.len(), 19);
    for (_, key) in keys {
        assert!(body.contains(&format!("value=\"{key}\"")), "missing {key}");
    }
    assert!(body.contains("Indice di Liquidità Corrente"));
    assert!(body.contains("lang=\"it\""));
}

#[tokio::test]
async fn selecting_several_kpis_redirects_to_the_input_page() {
    let (status, headers, _) =
        post_form("/input", "kpi_keys=current_ratio&kpi_keys=cash_ratio").await;

    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(location(&headers), "/input?kpis=current_ratio%2Ccash_ratio");
}

#[tokio::test]
async fn selecting_no_kpi_goes_back_to_the_selection_with_a_message() {
    let (status, headers, _) = post_form("/input", "").await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    let target = location(&headers);
    assert!(target.starts_with("/?error="), "{target}");

    let (status, _, body) = get(&target).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("Seleziona almeno un KPI"));
    assert_eq!(count(&body, "class=\"form-check-input\""), 19);
}

#[tokio::test]
async fn unknown_kpi_keys_are_dropped_from_the_selection() {
    let (_, headers, _) = post_form("/input", "kpi_keys=does_not_exist").await;
    assert!(location(&headers).starts_with("/?error="));

    let (status, headers, _) =
        post_form("/input", "kpi_keys=does_not_exist&kpi_keys=debt_ratio").await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(location(&headers), "/input?kpis=debt_ratio");
}

#[tokio::test]
async fn the_error_in_the_query_string_is_a_code_and_free_text_is_never_echoed() {
    // W8: `?error=` carries a code mapped to a fixed sentence.
    let (status, _, body) = get("/?error=no_kpi_input").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("Seleziona almeno un KPI prima di inserire i dati."));

    for uri in [
        "/?error=%3Cscript%3Ealert(1)%3C%2Fscript%3E",
        "/?error=Il+tuo+conto+%C3%A8+bloccato",
        "/?error=",
    ] {
        let (status, _, body) = get(uri).await;
        assert_eq!(status, StatusCode::OK, "{uri}");
        assert!(body.contains("<h1"), "{uri}");
        assert!(body.contains("role=\"alert\""), "{uri}");
        assert!(body.contains("Operazione non riuscita."), "{uri}");
        for echoed in ["alert(1)", "script&gt;", "conto", "bloccato"] {
            assert!(!body.contains(echoed), "{uri}: {echoed}");
        }
        assert_eq!(count(&body, "class=\"form-check-input\""), 19, "{uri}");
    }

    // No parameter, no message.
    let (_, _, body) = get("/").await;
    assert!(!body.contains("id=\"errore-selezione\""));
}

// -------------------------------------------------------------------- input

#[tokio::test]
async fn input_page_carries_the_selected_kpis_and_labels_every_field() {
    let (status, _, body) = get("/input?kpis=current_ratio,cash_ratio").await;

    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("name=\"kpi_keys[]\" value=\"current_ratio\""));
    assert!(body.contains("name=\"kpi_keys[]\" value=\"cash_ratio\""));
    assert!(!body.contains("value=\"debt_ratio\""));
    assert!(body.contains("name=\"pos_49\""));
    assert!(body.contains("name=\"pos_79\""));
    assert!(body.contains("inputmode=\"decimal\""));
}

// Decision (commit 023ab3b, review finding W4): the input page shows EVERY
// balance-sheet position, whatever the selection, and tags the ones the
// selected KPIs use ("Serve ai KPI scelti"). Reason: the balance check needs
// the whole balance sheet; with only the needed fields it would report "non
// quadra" for every partial selection. The owner can reverse it by filtering
// the positions with `get_kpi_requirements()` in `build_input_template`
// (src/lib.rs) and dropping the balance check for partial selections; this
// test and `input_page_tags_the_fields_the_selected_kpis_use` then change.
#[tokio::test]
async fn input_page_shows_every_position_whatever_the_selection() {
    let (status, _, one) = get("/input?kpis=cash_ratio").await;
    assert_eq!(status, StatusCode::OK);
    let (_, _, many) = get("/input?kpis=current_ratio,debt_ratio,tangible_net_worth").await;

    // 55 positions on the asset side and 42 on the other, always.
    assert_eq!(count(&one, "inputmode=\"decimal\""), 97);
    assert_eq!(count(&many, "inputmode=\"decimal\""), 97);
    // Cash ratio does not use intangible assets or equity: still shown.
    assert!(one.contains("name=\"pos_1\""));
    assert!(one.contains("name=\"pos_52\""));
}

#[tokio::test]
async fn input_page_without_a_selection_goes_back_to_the_selection() {
    for uri in ["/input", "/input?kpis=", "/input?kpis=does_not_exist"] {
        let (status, headers, _) = get(uri).await;
        assert_eq!(status, StatusCode::SEE_OTHER, "{uri}");
        assert!(location(&headers).starts_with("/?error="), "{uri}");
    }
}

// ---------------------------------------------------------------- calculate

#[tokio::test]
async fn valid_balance_sheet_shows_every_kpi_with_the_golden_values() {
    let case = golden_case("a_ordinario_sano");
    let keys = kpi_keys();
    let selected: Vec<&str> = keys.iter().map(|(_, key)| key.as_str()).collect();

    let (status, _, body) = post_form(
        "/calculate",
        calculate_body(&selected, &golden_fields(&case)),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("Risultati KPI"));
    for name in [
        "Indice di Liquidità Corrente",
        "Capitale Circolante Netto (Working Capital)",
        "Patrimonio Netto Tangibile",
        "Incidenza delle Attività Immateriali",
    ] {
        assert!(body.contains(name), "missing KPI name {name}");
    }
    for (number, key) in &keys {
        // KPI 2: the code keeps ratei e risconti attivi out of the numerator by
        // documented decision (F9), so the golden alternative is the reference.
        let expected = &case["expected"][number];
        let value = if number == "2" {
            expected["alternatives"]["senza ratei e risconti attivi (D) al numeratore"].as_f64()
        } else {
            expected["value"].as_f64()
        }
        .unwrap();
        // KPI 6 and 11 are amounts in euro, the others pure ratios.
        let shown = if number == "6" || number == "11" {
            italian(value, 2)
        } else {
            italian(value, 4)
        };
        assert!(body.contains(&shown), "KPI {number} ({key}): {shown}");
    }
    // Total assets = total equity and liabilities = 4,170,000.
    assert!(body.contains("Il bilancio quadra."));
    assert!(!body.contains("non quadra"));
    assert_eq!(italian(4_170_000.0, 2), "4.170.000,00");
    assert_eq!(count(&body, "4.170.000,00"), 2);
    assert!(body.contains(">620.000,00<") && body.contains(">1,4697<"));
    assert!(!body.contains("4170000.00") && !body.contains("1.4697"));
    assert!(!body.contains(">n.d.<"));
    assert!(!body.contains(">n.s.<"));
    // Formula text of each KPI is shown; table headers are scoped.
    assert!(body.contains("Attivo corrente / Passività correnti"));
    assert!(body.contains("<th scope=\"col\""));
    assert_eq!(count(&body, "<th scope=\"row\""), 19);
    assert_eq!(count(&body, "<dt>Formula</dt>"), 19);
}

#[tokio::test]
async fn results_never_show_the_unsourced_rules_of_thumb() {
    let case = golden_case("a_ordinario_sano");
    let keys = kpi_keys();
    let selected: Vec<&str> = keys.iter().map(|(_, key)| key.as_str()).collect();

    let (status, _, results) = post_form(
        "/calculate",
        calculate_body(&selected, &golden_fields(&case)),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(results.contains("Risultati KPI"));
    assert_eq!(count(&results, "<article"), 19);
    let (_, _, selection) = get("/").await;
    assert_eq!(count(&selection, "class=\"form-check-input\""), 19);
    let (_, _, input) = get("/input?kpis=current_ratio,quick_ratio").await;
    assert!(input.contains("name=\"pos_49\""));

    for body in [&results, &selection, &input] {
        for text in [
            "Varia per settore",
            "Soglia critica",
            "manifatturiero",
            "(conservativo)",
            "rule_of_thumb",
        ] {
            assert!(!body.contains(text), "unsourced text rendered: {text}");
        }
    }
}

#[tokio::test]
async fn non_numeric_value_is_reported_and_the_typed_values_are_kept() {
    let fields = pairs(&[("pos_49", "abc"), ("pos_79", "1500,50")]);
    let (status, _, body) = post_form("/calculate", calculate_body(&["cash_ratio"], &fields)).await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(!body.contains("Risultati KPI"));
    assert!(body.contains("Valore non valido"));
    assert!(body.contains("value=\"abc\""));
    // Error summary at the top, linked to the field, and the message next to
    // the field, tied to it with aria-describedby.
    assert!(body.contains("role=\"alert\""));
    assert!(body.contains("1 valore da correggere"));
    assert!(body.contains("href=\"#pos-49\""));
    assert!(body.contains("id=\"err-pos-49\""));
    assert!(body.contains("aria-describedby=\"err-pos-49 hint-importi\""));
    assert_eq!(count(&body, "aria-invalid=\"true\""), 1);
    assert!(body.contains("Calcola KPI"));
    assert!(body.contains("value=\"1500,50\""));
    assert!(body.contains("name=\"kpi_keys[]\" value=\"cash_ratio\""));
}

#[tokio::test]
async fn typed_values_are_escaped_when_the_form_is_shown_again() {
    let fields = pairs(&[("pos_49", "\"><script>alert(1)</script>")]);
    let (status, _, body) = post_form("/calculate", calculate_body(&["cash_ratio"], &fields)).await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(!body.contains("<script>alert(1)"));
    assert!(body.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
}

#[tokio::test]
async fn empty_field_counts_as_zero() {
    let fields = pairs(&[("pos_49", ""), ("pos_50", "   "), ("pos_79", "200")]);
    let (status, _, body) = post_form("/calculate", calculate_body(&["cash_ratio"], &fields)).await;

    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("Risultati KPI"));
    assert!(body.contains(">0,0000<"));
}

#[tokio::test]
async fn zero_denominator_shows_nd() {
    let case = golden_case("c_denominatori_zero");
    let selected = ["current_ratio", "quick_ratio", "cash_ratio", "debt_ratio"];

    let (status, _, body) = post_form(
        "/calculate",
        calculate_body(&selected, &golden_fields(&case)),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert!(count(&body, ">n.d.<") >= 3);
    assert!(body.contains("Non determinabile"));
    assert!(body.contains(">0,3333<"));
    assert!(!body.contains("inf"));
    assert!(!body.contains("NaN"));
}

#[tokio::test]
async fn negative_equity_shows_ns_and_the_warning() {
    let case = golden_case("b_crisi_pn_negativo");
    let selected = ["debt_to_equity", "equity_multiplier", "debt_ratio"];

    let (status, _, body) = post_form(
        "/calculate",
        calculate_body(&selected, &golden_fields(&case)),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert!(count(&body, ">n.s.<") >= 2);
    assert!(body.contains("Non significativo"));
    assert!(body.contains("Patrimonio netto negativo o nullo"));
    // KPI 5 is still computed (1.2618) and carries the warning as text.
    assert!(body.contains(">1,2618<"));
    assert!(body.contains("Attenzione"));
    assert!(body.contains("Patrimonio netto negativo."));
}

#[tokio::test]
async fn unbalanced_balance_sheet_is_flagged() {
    let fields = pairs(&[("pos_49", "100"), ("pos_79", "40")]);
    let (status, _, body) = post_form("/calculate", calculate_body(&["cash_ratio"], &fields)).await;

    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("il bilancio non quadra (differenza: 60,00)"));
    assert!(!body.contains("Il bilancio quadra."));
    assert!(body.contains("Totale attivo: 100,00"));
    assert!(body.contains("totale passivo e patrimonio netto: 40,00"));
    assert!(body.contains(">2,5000<"));
}

#[tokio::test]
async fn unknown_position_field_is_rejected() {
    let fields = pairs(&[("pos_49", "100"), ("pos_999", "5")]);
    let (status, _, body) = post_form("/calculate", calculate_body(&["cash_ratio"], &fields)).await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(!body.contains("Risultati KPI"));
    assert!(body.contains("pos_999"));
}

#[tokio::test]
async fn calculate_without_a_valid_kpi_is_rejected() {
    for body in ["pos_49=100", "kpi_keys%5B%5D=does_not_exist&pos_49=100"] {
        let (status, _, page) = post_form("/calculate", body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(page.contains("Nessun KPI selezionato"));
    }
}

#[tokio::test]
async fn get_on_calculate_goes_back_to_the_selection() {
    let (status, headers, _) = get("/calculate").await;

    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(location(&headers), "/");
}

// ------------------------------------------------------------ router, static

#[tokio::test]
async fn unknown_route_is_404() {
    let (status, _, body) = get("/does-not-exist").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(body.contains("Pagina non trovata"));

    let (status, _, _) = get("/static/css/../../Cargo.toml").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn stylesheet_is_served() {
    let (status, headers, body) = get("/static/css/custom.css").await;

    assert_eq!(status, StatusCode::OK);
    let content_type = headers[header::CONTENT_TYPE].to_str().unwrap();
    assert!(content_type.starts_with("text/css"), "{content_type}");
    assert!(body.contains('{'));
}

#[tokio::test]
async fn oversized_body_is_refused_without_a_panic() {
    let mut body = String::from("kpi_keys%5B%5D=cash_ratio&pos_49=");
    body.push_str(&"9".repeat(3 * 1024 * 1024));

    for uri in ["/calculate", "/input"] {
        let (status, _, page) = post_form(uri, body.clone()).await;
        assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE, "{uri}");
        assert!(page.contains("<html lang=\"it\">"), "{uri}");
        assert!(page.contains("I dati inviati sono troppo grandi"), "{uri}");
    }
}

#[tokio::test]
async fn malformed_bodies_do_not_panic() {
    let bodies: Vec<Vec<u8>> = vec![
        b"%ZZ%&&==&pos_=&=1&kpi_keys[]".to_vec(),
        vec![0xff, 0xfe, 0x00, b'=', 0xc3, 0x28],
        b"kpi_keys%5B%5D=cash_ratio&pos_49=1e999&pos_50=NaN&pos_79=-inf".to_vec(),
        b"kpi_keys%5B%5D=cash_ratio&pos_49=%FF%FE".to_vec(),
    ];

    for body in bodies {
        for uri in ["/calculate", "/input"] {
            let (status, _, page) = post_form(uri, body.clone()).await;
            assert!(!status.is_server_error(), "{uri}: {status}");
            assert!(!page.contains("Risultati KPI"), "{uri}");
        }
    }
}

#[tokio::test]
async fn non_form_content_type_is_refused() {
    let request = Request::post("/calculate")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from("{\"pos_49\": 1}"))
        .unwrap();
    let (status, _, page) = send(request).await;

    assert_eq!(status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
    assert!(page.contains("<html lang=\"it\">"));
    assert!(page.contains("Formato della richiesta non supportato"));
    assert!(page.contains("Torna alla selezione dei KPI"));
}

// ------------------------------------------------- accessibility, offline use

async fn the_three_pages() -> Vec<(&'static str, String)> {
    let case = golden_case("b_crisi_pn_negativo");
    let keys = kpi_keys();
    let selected: Vec<&str> = keys.iter().map(|(_, key)| key.as_str()).collect();

    let (_, _, select) = get("/").await;
    let (_, _, input) = get("/input?kpis=current_ratio,debt_ratio").await;
    let (_, _, results) = post_form(
        "/calculate",
        calculate_body(&selected, &golden_fields(&case)),
    )
    .await;
    vec![("select", select), ("input", input), ("results", results)]
}

#[tokio::test]
async fn every_page_has_language_one_h1_landmarks_and_a_skip_link() {
    for (page, body) in the_three_pages().await {
        assert!(body.contains("<html lang=\"it\">"), "{page}");
        assert_eq!(count(&body, "<h1"), 1, "{page}");
        assert_eq!(count(&body, "<main"), 1, "{page}");
        assert!(body.contains("<header") && body.contains("<nav"), "{page}");
        assert!(body.contains("<footer"), "{page}");
        assert!(body.contains("href=\"#contenuto\""), "{page}");
        assert!(body.contains("id=\"contenuto\""), "{page}");
    }
}

#[tokio::test]
async fn no_page_loads_anything_from_another_host() {
    for (page, body) in the_three_pages().await {
        assert!(body.contains("<main") && body.contains("<h1"), "{page}");
        assert!(body.contains("/static/css/custom.css"), "{page}");
        // No request for /favicon.ico either (it would log a 404).
        assert!(
            body.contains("<link rel=\"icon\" href=\"data:,\">"),
            "{page}"
        );
        for text in ["http://", "https://", "src=\"//", "href=\"//", "jsdelivr"] {
            assert!(!body.contains(text), "{page}: {text}");
        }
    }
}

#[tokio::test]
async fn vendored_assets_are_served_by_the_app() {
    for (uri, content_type) in [
        (
            "/static/vendor/bootstrap-5.3.3/bootstrap.min.css",
            "text/css",
        ),
        (
            "/static/vendor/bootstrap-icons-1.11.3/bootstrap-icons.min.css",
            "text/css",
        ),
        (
            "/static/vendor/bootstrap-icons-1.11.3/fonts/bootstrap-icons.woff2",
            "font/woff2",
        ),
        (
            "/static/vendor/bootstrap-icons-1.11.3/fonts/bootstrap-icons.woff",
            "font/woff",
        ),
    ] {
        let response = build_router()
            .oneshot(Request::get(uri).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK, "{uri}");
        let served = response.headers()[header::CONTENT_TYPE].to_str().unwrap();
        assert!(served.starts_with(content_type), "{uri}: {served}");
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        assert!(bytes.len() > 10_000, "{uri}");
    }
}

#[tokio::test]
async fn every_input_has_a_label_and_sits_in_a_fieldset() {
    let (_, _, input) = get("/input?kpis=current_ratio").await;
    let fields = count(&input, "inputmode=\"decimal\"");
    assert!(fields > 90, "{fields}");
    assert_eq!(
        count(&input, "<label class=\"form-label\" for=\"pos-"),
        fields
    );
    assert_eq!(count(&input, "aria-describedby=\"hint-importi\""), fields);
    // W7: the hint read with each field is the short one.
    assert!(input.contains(
        "<p id=\"hint-importi\" class=\"visually-hidden\">Importo in euro, es. 1234,56 oppure 1.234,56</p>"
    ));
    assert_eq!(count(&input, "<fieldset"), count(&input, "<legend"));
    for legend in [
        "B.I) Immobilizzazioni immateriali",
        "C.II) Crediti",
        "C.IV) Disponibilità liquide",
        "A) Patrimonio netto",
        "D) Debiti",
    ] {
        assert!(
            input.contains(&format!("<legend>{legend}</legend>")),
            "{legend}"
        );
    }

    let (_, _, select) = get("/").await;
    assert_eq!(
        count(&select, "<label class=\"form-check-label\" for=\"kpi-"),
        19
    );
    assert_eq!(count(&select, "<fieldset"), count(&select, "<legend"));
    assert!(count(&select, "<fieldset") >= 2);
}

#[tokio::test]
async fn states_are_text_not_colour_alone() {
    let fields = pairs(&[("pos_49", "100"), ("pos_79", "40"), ("pos_31", "-5")]);
    let (_, _, body) = post_form("/calculate", calculate_body(&["cash_ratio"], &fields)).await;

    assert!(body.contains("Attenzione:"));
    assert!(body.contains("il bilancio non quadra"));
    assert!(body.contains("<strong>Nota:</strong>"));
    assert!(body.contains("Data di elaborazione:"));
}

#[tokio::test]
async fn input_page_tags_the_fields_the_selected_kpis_use() {
    let (_, _, body) = get("/input?kpis=cash_ratio").await;
    let label = |pos: &str| {
        let start = body.find(&format!("for=\"pos-{pos}\"")).unwrap();
        let end = start + body[start..].find("</label>").unwrap();
        body[start..end].to_string()
    };

    // Cash ratio = C.IV (49, 50) / current liabilities: 2 + 13 positions.
    assert!(label("49").contains("Serve ai KPI scelti"));
    assert!(label("79").contains("Serve ai KPI scelti"));
    assert!(!label("1").contains("Serve ai KPI scelti"));
    assert!(!label("52").contains("Serve ai KPI scelti"));
    assert_eq!(count(&body, "class=\"required-tag\""), 15);
}

// ------------------------------------------------ sourced interpretation texts

const HISTORICAL_TITLE: &str =
    "Riferimento storico (prassi professionale, non è una soglia di legge)";

async fn results_for(case_id: &str, selected: &[&str]) -> String {
    let case = golden_case(case_id);
    let (status, _, body) = post_form(
        "/calculate",
        calculate_body(selected, &golden_fields(&case)),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    body
}

#[tokio::test]
async fn every_kpi_shown_has_a_come_leggerlo_section_with_sources() {
    let keys = kpi_keys();
    let all: Vec<&str> = keys.iter().map(|(_, key)| key.as_str()).collect();

    // Computed values, n.s. and n.d. alike: the section is always there.
    for case in [
        "a_ordinario_sano",
        "b_crisi_pn_negativo",
        "c_denominatori_zero",
    ] {
        let body = results_for(case, &all).await;
        assert_eq!(count(&body, ">Come leggerlo</h4>"), 19, "{case}");
        assert_eq!(count(&body, "<strong>Fonti:</strong>"), 19, "{case}");
        assert_eq!(
            count(&body, "<strong>Dipende dal settore:</strong>"),
            19,
            "{case}"
        );
        assert!(body.contains("docs/kpi/interpretation.md"), "{case}");
    }

    let two = results_for("a_ordinario_sano", &["cash_ratio", "debt_ratio"]).await;
    assert_eq!(count(&two, ">Come leggerlo</h4>"), 2);
    assert_eq!(count(&two, HISTORICAL_TITLE), 0);
}

#[tokio::test]
async fn historical_reference_block_only_for_the_three_kpis_with_a_threshold() {
    let keys = kpi_keys();
    let all: Vec<&str> = keys.iter().map(|(_, key)| key.as_str()).collect();
    let body = results_for("a_ordinario_sano", &all).await;
    assert_eq!(count(&body, HISTORICAL_TITLE), 3);

    let with_threshold = [
        "current_ratio",
        "tax_social_debt_on_assets_ratio",
        "debt_to_equity_excl_tfr",
    ];
    for (_, key) in &keys {
        let body = results_for("a_ordinario_sano", &[key.as_str()]).await;
        let expected = usize::from(with_threshold.contains(&key.as_str()));
        assert_eq!(count(&body, HISTORICAL_TITLE), expected, "{key}");
        assert_eq!(count(&body, "class=\"kpi-historical\""), expected, "{key}");
        assert_eq!(count(&body, ">Come leggerlo</h4>"), 1, "{key}");
    }
}

#[tokio::test]
async fn interpretation_stays_out_of_the_summary_table_and_the_other_pages() {
    let body = results_for("a_ordinario_sano", &["current_ratio"]).await;
    let table_start = body.find("<table").unwrap();
    let table_end = body.find("</table>").unwrap();
    let table = &body[table_start..table_end];
    assert!(!table.contains("Come leggerlo"));
    assert!(!table.contains("Riferimento storico"));
    assert!(body[table_end..].contains("Come leggerlo"));

    let (_, _, select) = get("/").await;
    let (_, _, input) = get("/input?kpis=current_ratio").await;
    for page in [&select, &input] {
        assert!(!page.contains("Come leggerlo"));
        assert!(!page.contains("Riferimento storico"));
        assert!(!page.contains("93,7%"));
    }
}

#[tokio::test]
async fn interpretation_texts_are_html_escaped() {
    let body = results_for("a_ordinario_sano", &["current_ratio"]).await;

    // Guillemets and percent signs pass through as they are...
    assert!(body.contains("«oltre»"));
    assert!(body.contains("93,7%"));
    // ...apostrophes are escaped, never copied raw into the markup.
    assert!(body.contains("indica che l&#x27;attivo a breve copre"));
    assert!(!body.contains("indica che l'attivo a breve copre"));
    // References are plain text: no URL of a source reaches the page.
    assert!(body.contains("CNDCEC"));
    assert!(!body.contains("http"));
    assert!(!body.contains("normattiva.it"));
}

// ------------------------------------------- source list, sector notes, no js

/// Ids found after `prefix` in the page, e.g. `href="#fonte-` -> ["S1", "S5"].
fn ids_after(body: &str, prefix: &str) -> std::collections::BTreeSet<String> {
    body.split(prefix)
        .skip(1)
        .map(|rest| rest.split('"').next().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn every_source_marker_resolves_and_no_listed_source_is_unreferenced() {
    let keys = kpi_keys();
    let all: Vec<&str> = keys.iter().map(|(_, key)| key.as_str()).collect();
    let selections: Vec<Vec<&str>> = vec![
        all.clone(),
        vec!["tangible_net_worth"],
        vec!["current_ratio"],
        vec!["cash_ratio", "debt_to_equity"],
    ];

    for selected in selections {
        let body = results_for("a_ordinario_sano", &selected).await;
        let markers = ids_after(&body, "href=\"#fonte-");
        let entries = ids_after(&body, "<li id=\"fonte-");

        assert!(!markers.is_empty(), "{selected:?}");
        assert_eq!(markers, entries, "{selected:?}");
        assert_eq!(
            count(&body, "<li id=\"fonte-"),
            entries.len(),
            "{selected:?}"
        );
        assert_eq!(count(&body, "Fonti dei testi interpretativi"), 1);
        assert_eq!(count(&body, "(consultata il "), entries.len());
        assert!(body.contains("docs/kpi/interpretation.md"));
        assert!(!body.contains("http"));
    }

    // Art. 2428 c.c. alone for the tangible net worth; all five for the 19 KPIs.
    let one = results_for("a_ordinario_sano", &["tangible_net_worth"]).await;
    let entries: Vec<String> = ids_after(&one, "<li id=\"fonte-").into_iter().collect();
    assert_eq!(entries, vec!["S2"]);
    let full = results_for("a_ordinario_sano", &all).await;
    assert_eq!(ids_after(&full, "<li id=\"fonte-").len(), 5);
    // The long references are printed once, in the list, not on every card.
    assert_eq!(count(&full, "Gli indici dell&#x27;allerta"), 1);
}

#[tokio::test]
async fn source_list_is_only_on_the_results_page() {
    let (_, _, select) = get("/").await;
    let (_, _, input) = get("/input?kpis=current_ratio").await;
    for page in [&select, &input] {
        assert!(!page.contains("Fonti dei testi interpretativi"));
        assert!(!page.contains("fonte-"));
        assert!(!page.contains("docs/kpi/interpretation.md"));
    }
}

#[tokio::test]
async fn sector_notes_drop_the_reasoning_prefix_and_the_page_says_it_once() {
    let keys = kpi_keys();
    let all: Vec<&str> = keys.iter().map(|(_, key)| key.as_str()).collect();
    let body = results_for("a_ordinario_sano", &all).await;
    let sentence = "Le note sul settore sono ragionamento dell'autore, non dati: \
                    i valori di riferimento vanno cercati nei bilanci di imprese comparabili.";

    assert!(!body.contains("Ragionamento, non dato"));
    assert_eq!(count(&body, sentence), 1);
    assert!(body.find(sentence).unwrap() < body.find("<article").unwrap());
    assert!(body.contains("<strong>Dipende dal settore:</strong> chi incassa subito"));
    // The two notes that rest on the CNDCEC table keep their own opening.
    assert_eq!(
        count(
            &body,
            "<strong>Dipende dal settore:</strong> Dato della fonte:"
        ),
        2
    );
}

#[tokio::test]
async fn no_page_loads_the_bootstrap_javascript() {
    for (page, body) in the_three_pages().await {
        assert_eq!(count(&body, "<script"), 1, "{page}");
        assert!(
            body.contains("<script src=\"/static/js/app.js\"></script>"),
            "{page}"
        );
        assert!(!body.contains("bootstrap.bundle"), "{page}");
    }
    let (status, _, _) = get("/static/vendor/bootstrap-5.3.3/bootstrap.bundle.min.js").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

// ------------------------------------------------------------- review fixes

/// Hidden fields of the "Modifica dati" form of a results page, as a body.
fn edit_form_body(results: &str) -> String {
    let start = results.find("id=\"edit-data-form\"").expect("edit form");
    let end = start + results[start..].find("</form>").unwrap();
    let form = &results[start..end];
    let mut fields = Vec::new();
    for chunk in form.split("<input type=\"hidden\" name=\"").skip(1) {
        let name = chunk.split('"').next().unwrap();
        let value = chunk
            .split("value=\"")
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap();
        fields.push((name.to_string(), value.to_string()));
    }
    encode(&fields)
}

// W1: "Modifica dati" is a real form post that brings the typed amounts back.
#[tokio::test]
async fn modifica_dati_brings_back_the_amounts_as_typed() {
    let fields = pairs(&[
        ("pos_49", "1500,50"),
        ("pos_31", "499.5"),
        ("pos_79", " 800 "),
        ("pos_59", "1200"),
        ("pos_32", "1.234,56"),
        // A typed zero is not an empty field: KPI 10 tells them apart.
        ("pos_85", "0"),
        ("pos_50", ""),
    ]);
    let selected = ["current_ratio", "cash_ratio"];
    let (status, _, results) = post_form("/calculate", calculate_body(&selected, &fields)).await;
    assert_eq!(status, StatusCode::OK);
    assert!(results.contains("<form action=\"/edit\" method=\"post\""));
    assert!(!results.contains("history.back"));
    assert!(!results.contains("onclick"));

    let (status, _, form) = post_form("/edit", edit_form_body(&results)).await;
    assert_eq!(status, StatusCode::OK);
    assert!(form.contains("Inserisci i dati di bilancio"));
    for (pos, typed) in [
        ("49", "1500,50"),
        ("31", "499.5"),
        ("79", " 800 "),
        ("59", "1200"),
        ("32", "1.234,56"),
        ("85", "0"),
    ] {
        let field = format!("id=\"pos-{pos}\" name=\"pos_{pos}\" value=\"{typed}\"");
        assert!(form.contains(&field), "{field}");
    }
    assert!(form.contains("id=\"pos-50\" name=\"pos_50\" value=\"\""));
    assert!(form.contains("name=\"kpi_keys[]\" value=\"current_ratio\""));
    assert!(form.contains("name=\"kpi_keys[]\" value=\"cash_ratio\""));
    assert_eq!(count(&form, "name=\"kpi_keys[]\""), 2);
    // No error is shown on the way back, and the fields keep autocomplete off.
    assert_eq!(count(&form, "aria-invalid"), 0);
    assert!(!form.contains("da correggere"));
    assert_eq!(count(&form, "autocomplete=\"off\""), 97);
}

#[tokio::test]
async fn edit_route_rejects_what_calculate_rejects() {
    for (body, text) in [
        ("pos_49=100", "Nessun KPI selezionato"),
        (
            "kpi_keys%5B%5D=does_not_exist&pos_49=100",
            "Nessun KPI selezionato",
        ),
        ("kpi_keys%5B%5D=cash_ratio&pos_999=5", "pos_999"),
        (
            "kpi_keys%5B%5D=cash_ratio&pos_49=1&pos_49=2",
            "Campi ripetuti: pos_49",
        ),
    ] {
        let (status, _, page) = post_form("/edit", body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        assert!(page.contains(text), "{body}");
        assert!(!page.contains("Inserisci i dati di bilancio"), "{body}");
    }
    let (status, headers, _) = get("/edit").await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(location(&headers), "/");
}

// W11: a position sent twice is refused, not "last wins".
#[tokio::test]
async fn repeated_position_field_is_rejected() {
    let body = "kpi_keys%5B%5D=cash_ratio&pos_49=100&pos_79=100&pos_49=300";
    let (status, _, page) = post_form("/calculate", body).await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(page.contains("Campi ripetuti: pos_49"));
    assert!(!page.contains("Risultati KPI"));
    assert!(!page.contains("3,0000"));
}

// W9: defensive headers on every response.
#[tokio::test]
async fn every_response_carries_the_defensive_headers() {
    let csp = "default-src 'self'; img-src 'self' data:; object-src 'none'; \
               base-uri 'self'; form-action 'self'; frame-ancestors 'self'";
    let html = [
        get("/").await,
        get("/input?kpis=cash_ratio").await,
        post_form("/calculate", "kpi_keys%5B%5D=cash_ratio&pos_49=1&pos_79=2").await,
        post_form("/calculate", "kpi_keys%5B%5D=cash_ratio&pos_49=abc").await,
        post_form("/edit", "kpi_keys%5B%5D=cash_ratio&pos_49=1").await,
        post_form("/calculate", "pos_49=1").await,
        get("/does-not-exist").await,
        get("/input").await,
        post_form("/input", "kpi_keys=cash_ratio").await,
    ];
    let assets = [
        get("/static/css/custom.css").await,
        get("/static/js/app.js").await,
        get("/static/vendor/bootstrap-5.3.3/bootstrap.min.css").await,
    ];

    for (status, headers, _) in html.iter().chain(assets.iter()) {
        assert_eq!(headers["x-content-type-options"], "nosniff", "{status}");
        assert_eq!(headers["referrer-policy"], "no-referrer", "{status}");
        assert_eq!(headers["content-security-policy"], csp, "{status}");
    }
    for (status, headers, _) in &html {
        assert_eq!(headers["cache-control"], "no-store", "{status}");
    }
    assert!(!csp.contains("unsafe"));
}

#[tokio::test]
async fn pages_have_no_inline_script_handler_or_style() {
    let (_, _, errors) = post_form("/calculate", "kpi_keys%5B%5D=cash_ratio&pos_49=abc").await;
    let (_, _, not_found) = get("/does-not-exist").await;
    let mut pages = the_three_pages().await;
    pages.push(("input with errors", errors));
    pages.push(("error page", not_found));

    for (page, body) in pages {
        assert!(body.contains("<main"), "{page}");
        assert_eq!(count(&body, "<script"), 1, "{page}");
        assert!(
            body.contains("<script src=\"/static/js/app.js\"></script>"),
            "{page}"
        );
        for text in [
            "onclick",
            "onload",
            "onsubmit",
            " style=",
            "<style",
            "javascript:",
        ] {
            assert!(!body.contains(text), "{page}: {text}");
        }
    }
    let (status, headers, script) = get("/static/js/app.js").await;
    assert_eq!(status, StatusCode::OK);
    let content_type = headers[header::CONTENT_TYPE].to_str().unwrap();
    assert!(
        content_type.starts_with("text/javascript"),
        "{content_type}"
    );
    assert!(script.contains("select-all") && script.contains("window.print"));
}

// W3: a total that is not a finite number never reaches the page as "inf".
#[tokio::test]
async fn overflowing_amounts_never_show_inf_or_a_blank_computed_value() {
    let fields = pairs(&[("pos_49", "1e308"), ("pos_48", "1e308"), ("pos_79", "1")]);
    let (status, _, body) =
        post_form("/calculate", calculate_body(&["current_ratio"], &fields)).await;

    // The engine refuses exponent notation and amounts of 1e15 or more, so
    // the request stops at the form; the web-layer guard for non-finite
    // values is covered by the unit tests in src/lib.rs.
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body.contains("notazione esponenziale"));
    assert!(body.contains("value=\"1e308\""));
    assert!(body.contains("<main"));
    for text in [
        ">inf<",
        ": inf",
        "inf;",
        "NaN",
        "<td class=\"text-end kpi-number\"></td>",
    ] {
        assert!(!body.contains(text), "{text}");
    }
}

// W13: one product name and sentence case.
#[tokio::test]
async fn one_product_name_and_sentence_case_everywhere() {
    let name = "italian-gaap-kpi-analyzer";
    for (page, body) in the_three_pages().await {
        assert!(body.contains(&format!("{name}</title>")), "{page}");
        let brand = format!("<a class=\"navbar-brand\" href=\"/\">{name}</a>");
        assert!(body.contains(&brand), "{page}");
        for old in [
            "KPI CEE Analyzer",
            "Analisi KPI - CEE",
            "Analisi Bilancio",
            "Modifica Dati",
            "Nuova Analisi",
            "i Dati di bilancio",
        ] {
            assert!(!body.contains(old), "{page}: {old}");
        }
    }
    let (_, _, input) = get("/input?kpis=cash_ratio").await;
    assert!(input.contains("<h1>Inserisci i dati di bilancio</h1>"));
    let results = results_for("a_ordinario_sano", &["cash_ratio"]).await;
    assert!(results.contains(">Modifica dati</button>"));
    assert!(results.contains(">Nuova analisi</a>"));
}

// L6: one cent apart is not "quadra", whatever the binary representation.
#[tokio::test]
async fn totals_one_cent_apart_do_not_balance() {
    for (assets, sources) in [("100,02", "100,01"), ("100,01", "100,00")] {
        let fields = pairs(&[("pos_49", assets), ("pos_79", sources)]);
        let (status, _, body) =
            post_form("/calculate", calculate_body(&["cash_ratio"], &fields)).await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("il bilancio non quadra (differenza: 0,01)"));
        assert!(!body.contains("Il bilancio quadra."), "{assets} {sources}");
    }
}

// E1: the aggregates of the formulas are defined on the page, once, and only
// those the formulas name. That the texts match the calculator is tested in
// src/app_logic/formulas.rs.
#[tokio::test]
async fn formulas_come_with_the_definition_of_the_aggregates_they_name() {
    let page = results_for(
        "a_ordinario_sano",
        &["fixed_asset_coverage_ratio", "cash_ratio"],
    )
    .await;
    assert!(page.contains("<dd>Patrimonio netto / Attivo fisso</dd>"));
    assert!(page.contains("<dd>C.IV disponibilità liquide / Passività correnti</dd>"));

    let terms = page.split("id=\"voci-formule\"").nth(1).unwrap();
    let terms = terms.split("</dl>").next().unwrap();
    for name in ["Attivo fisso", "Patrimonio netto", "Passività correnti"] {
        assert_eq!(count(terms, &format!("<dt>{name}</dt>")), 1, "{name}");
    }
    assert_eq!(count(terms, "<dt>"), 3);
    assert!(terms.contains("− B.III.2 crediti immobilizzati entro 12 mesi"));

    let page = results_for("a_ordinario_sano", &["tangible_net_worth"]).await;
    assert_eq!(count(&page, "<dt>Patrimonio netto</dt>"), 1);
    assert_eq!(count(&page, "id=\"voci-formule\""), 1);
}

// E3: nothing typed is not a balance sheet that balances.
#[tokio::test]
async fn an_empty_form_does_not_say_that_the_balance_sheet_balances() {
    for fields in [
        vec![],
        vec![("pos_49", ""), ("pos_79", " ")],
        vec![("pos_49", "0")],
    ] {
        let body = calculate_body(&["cash_ratio"], &pairs(&fields));
        let (status, _, page) = post_form("/calculate", body).await;
        assert_eq!(status, StatusCode::OK);
        assert!(
            page.contains("Nessun importo diverso da zero."),
            "{fields:?}"
        );
        assert!(!page.contains("Il bilancio quadra."), "{fields:?}");
        assert!(!page.contains("alert-success"), "{fields:?}");
        assert!(page.contains("Le passività correnti sono pari a zero"));
    }
    // One side only is a difference, not an empty form.
    let body = calculate_body(&["cash_ratio"], &pairs(&[("pos_49", "5")]));
    let (_, _, page) = post_form("/calculate", body).await;
    assert!(page.contains("il bilancio non quadra (differenza: 5,00)"));
}

// E7: a button that needs JavaScript is hidden until the script shows it.
// E4: the actions are at the top of the results too, tied to the same form.
#[tokio::test]
async fn buttons_work_without_javascript_or_are_hidden() {
    let results = results_for("a_ordinario_sano", &["cash_ratio"]).await;
    let (_, _, select) = get("/").await;
    let mut scripted = 0;
    for page in [&results, &select] {
        for button in page.split("<button type=\"button\"").skip(1) {
            let tag = button.split('>').next().unwrap();
            assert!(tag.ends_with(" hidden"), "{tag}");
            scripted += 1;
        }
    }
    assert_eq!(scripted, 4);
    assert!(results.contains("comando di stampa del browser"));
    let (_, _, script) = get("/static/js/app.js").await;
    assert_eq!(count(&script, ".hidden = false"), 3);

    let top = results.split("id=\"titolo-riepilogo\"").next().unwrap();
    assert!(top.contains("<button type=\"submit\" form=\"edit-data-form\""));
    assert!(top.contains("form=\"edit-data-form\" formaction=\"/select\""));
    assert_eq!(count(&results, "id=\"edit-data-form\""), 1);
}

// ------------------------------------------- italian notation (W2, W5)

fn dot_request(typed: &str) -> String {
    let fields = pairs(&[("pos_49", typed), ("pos_79", "1000")]);
    calculate_body(&["current_ratio"], &fields)
}

// W2: a single dot followed by three digits is read as thousands and reported.
#[tokio::test]
async fn single_dot_is_read_as_thousands_and_the_results_page_says_so() {
    let (status, _, body) = post_form("/calculate", dot_request("1.234")).await;

    assert_eq!(status, StatusCode::OK);
    // 1234 / 1000, not 1.234 / 1000.
    assert!(body.contains(">1,2340<"));
    assert!(!body.contains(">0,0012<"));
    assert!(body.contains("Totale attivo: 1.234,00"));
    assert!(body.contains("id=\"avviso-migliaia\""));
    assert!(body.contains("Un importo con un solo punto è stato letto come migliaia:"));
    assert!(body.contains("href=\"#importi-migliaia\""));
    assert!(body.contains(
        "Voce 49 – Depositi bancari e postali: scritto «1.234», letto come 1.234,00 euro."
    ));
    assert!(body.contains("va riscritto nel modulo con la virgola"));
}

#[tokio::test]
async fn italian_decimal_with_thousands_dot_is_accepted_without_a_notice() {
    let (status, _, body) = post_form("/calculate", dot_request("1.234,56")).await;

    assert_eq!(status, StatusCode::OK);
    assert!(body.contains(">1,2346<"));
    assert!(body.contains("Totale attivo: 1.234,56"));
    assert!(!body.contains("avviso-migliaia"));
    assert!(!body.contains("importi-migliaia"));
    assert!(!body.contains("separatore delle migliaia"));

    // Several notes: one line per amount; a decimal point is not listed.
    let fields = pairs(&[
        ("pos_49", "12.345"),
        ("pos_50", "0.50"),
        ("pos_31", "150.000"),
        ("pos_79", "1.000.000"),
    ]);
    let (status, _, body) =
        post_form("/calculate", calculate_body(&["current_ratio"], &fields)).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("2 importi con un solo punto sono stati letti come migliaia:"));
    assert!(body.contains("scritto «12.345», letto come 12.345,00 euro."));
    assert!(body.contains("scritto «150.000», letto come 150.000,00 euro."));
    assert!(!body.contains("scritto «0.50»"));
    assert!(!body.contains("scritto «1.000.000»"));
    assert!(body.contains("Totale attivo: 162.345,50"));
}

// L4, L5, L9: one line above the results, the whole list after the summary.
#[tokio::test]
async fn thousands_notice_is_one_line_and_the_list_is_complete_and_in_form_order() {
    // The cash ratio reads none of 7, 11 and 52: they must be listed all the same.
    let fields = pairs(&[
        ("pos_100", "30.000"),
        ("pos_79", "1.500"),
        ("pos_7", "2.000"),
        ("pos_49", "12.345"),
        ("pos_52", "80.000"),
        ("pos_11", "1.234"),
        ("pos_31", "900"),
    ]);
    let (status, _, body) = post_form("/calculate", calculate_body(&["cash_ratio"], &fields)).await;
    assert_eq!(status, StatusCode::OK);

    let notice = body.split("id=\"avviso-migliaia\"").nth(1).unwrap();
    let notice = notice.split("</p>").next().unwrap();
    assert!(notice.starts_with(" role=\"status\""));
    assert!(notice.contains("6 importi con un solo punto sono stati letti come migliaia:"));
    assert!(notice.contains("href=\"#importi-migliaia\""));
    assert!(!notice.contains("Voce"));

    // Notice, summary table, list, details: in this order on the page.
    let at = |text: &str| body.find(text).unwrap_or_else(|| panic!("missing {text}"));
    let list_start = at("id=\"importi-migliaia\"");
    assert!(at("id=\"avviso-migliaia\"") < at("id=\"titolo-riepilogo\""));
    assert!(at("</table>") < list_start);
    assert!(list_start < at("id=\"titolo-dettaglio\""));

    // Every amount, in the order of the input form.
    let list = body[list_start..].split("</section>").next().unwrap();
    let listed: Vec<&str> = list
        .split("<li>Voce ")
        .skip(1)
        .map(|line| line.split(" – ").next().unwrap())
        .collect();
    let (_, _, input) = get("/input?kpis=cash_ratio").await;
    let mut in_form_order = vec!["100", "79", "7", "49", "52", "11"];
    in_form_order.sort_by_key(|pos| input.find(&format!("id=\"pos-{pos}\"")).unwrap());
    assert_eq!(listed, in_form_order);

    // On paper there are no buttons to press.
    assert!(!list.contains("Modifica dati"));
    assert!(!notice.contains("Modifica dati"));
}

#[tokio::test]
async fn english_notation_and_out_of_scale_amounts_are_refused_with_the_reason() {
    let (status, _, body) = post_form("/calculate", dot_request("1,234,567")).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body.contains("Valore non valido: più di una virgola"));
    assert!(body.contains("value=\"1,234,567\""));
    assert!(body.contains("href=\"#pos-49\""));
    assert!(!body.contains("Risultati KPI"));

    for (typed, reason) in [
        ("1e308", "notazione esponenziale"),
        ("1,234.56", "notazione anglosassone"),
        ("(1.234)", "usare il segno meno davanti al numero (es. -1234,56)"),
        (
            "\u{2212}1.234",
            "usare il segno meno davanti al numero (es. -1234,56)",
        ),
        ("1.234 euro", "contiene lettere"),
        ("0.500", "più di due decimali"),
        ("1234.567", "più di due decimali"),
        ("1.234,567", "più di due decimali"),
        (
            "1,234",
            "«1,234» è ambiguo. Per le migliaia scrivere 1234 oppure 1.234; per un decimale usare al massimo due cifre (es. 1,23).",
        ),
        ("99999999999999999999", "importo fuori scala"),
    ] {
        let (status, _, body) = post_form("/calculate", dot_request(typed)).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{typed}");
        assert!(body.contains(reason), "{typed}");
        assert!(body.contains(&format!("value=\"{typed}\"")), "{typed}");
    }
}

// Late review, L1: a whole balance sheet in English notation used to "balance"
// one thousand times too small, without a word.
#[tokio::test]
async fn a_balance_sheet_typed_in_english_notation_is_refused_field_by_field() {
    let fields = pairs(&[
        ("pos_49", "150,000"),
        ("pos_11", "50,000"),
        ("pos_79", "120,000"),
        ("pos_52", "80,000"),
    ]);
    let kpis = ["working_capital", "tangible_net_worth", "current_ratio"];
    let (status, _, body) = post_form("/calculate", calculate_body(&kpis, &fields)).await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(!body.contains("Il bilancio quadra."));
    assert_eq!(count(&body, "aria-invalid=\"true\""), 4);
    assert!(body.contains("«150,000» è ambiguo. Per le migliaia scrivere 150000 oppure 150.000"));
    for (_, typed) in &fields {
        assert!(body.contains(&format!("value=\"{typed}\"")), "{typed}");
    }
}

#[tokio::test]
async fn input_hint_explains_the_italian_notation() {
    let (_, _, body) = get("/input?kpis=cash_ratio").await;
    assert!(body.contains(
        "i decimali, al massimo due, si scrivono con la virgola; i punti delle migliaia sono accettati (es. 1234,56 oppure 1.234,56)"
    ));
    assert!(!body.contains("senza separatore delle migliaia"));
}

// ------------------------------------------------- "Cambia selezione KPI"

/// Hidden `pos_*` fields of a page, HTML entities left as they are.
fn hidden_amounts(page: &str) -> Vec<(String, String)> {
    page.split("<input type=\"hidden\" name=\"")
        .skip(1)
        .map(|chunk| {
            let name = chunk.split('"').next().unwrap();
            let value = chunk.split("value=\"").nth(1).unwrap();
            (
                name.to_string(),
                value.split('"').next().unwrap().to_string(),
            )
        })
        .filter(|(name, _)| name.starts_with("pos_"))
        .collect()
}

fn ticked_kpis(page: &str) -> Vec<String> {
    page.split("<input class=\"form-check-input\"")
        .skip(1)
        .map(|chunk| chunk.split('>').next().unwrap())
        .filter(|tag| tag.ends_with(" checked"))
        .map(|tag| tag.split("value=\"").nth(1).unwrap())
        .map(|rest| rest.split('"').next().unwrap().to_string())
        .collect()
}

/// The selection form as the browser would send it: `kpis` ticked, plus the
/// hidden amounts the page carries.
fn selection_body(page: &str, kpis: &[&str]) -> String {
    let mut fields: Vec<(String, String)> = kpis
        .iter()
        .map(|key| ("kpi_keys".to_string(), (*key).to_string()))
        .collect();
    fields.extend(hidden_amounts(page));
    encode(&fields)
}

#[tokio::test]
async fn cambia_selezione_carries_the_amounts_to_a_new_selection_and_back_to_results() {
    let typed = [
        ("pos_31", "499.5"),
        ("pos_49", "1.234,56"),
        ("pos_79", " 800 "),
    ];
    let mut fields = pairs(&typed);
    fields.push(("pos_50".to_string(), String::new()));
    let (status, headers, results) = post_form(
        "/calculate",
        calculate_body(&["current_ratio", "cash_ratio"], &fields),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(location(&headers), "");
    assert!(results.contains("formaction=\"/select\""));
    assert!(results.contains(">Cambia selezione KPI</button>"));
    // No link of the results page leads to an empty input form any more.
    assert!(!results.contains("/input?"));

    // Selection page: current KPIs ticked, amounts hidden, as typed.
    let (status, headers, select) = post_form("/select", edit_form_body(&results)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(location(&headers), "");
    assert!(select.contains("Seleziona i KPI da calcolare"));
    assert_eq!(ticked_kpis(&select), vec!["cash_ratio", "current_ratio"]);
    assert_eq!(hidden_amounts(&select), pairs(&typed));
    assert!(select.contains("gli importi già inseriti sono conservati"));
    assert!(!select.contains("id=\"errore-selezione\""));

    // New selection: the input page is filled in, without a redirect.
    let body = selection_body(&select, &["debt_ratio"]);
    let (status, headers, input) = post_form("/input", body).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(location(&headers), "");
    assert!(input.contains("Inserisci i dati di bilancio"));
    for (name, value) in typed {
        let field = format!("name=\"{name}\" value=\"{value}\"");
        assert!(input.contains(&field), "{field}");
    }
    assert!(input.contains("name=\"kpi_keys[]\" value=\"debt_ratio\""));
    assert_eq!(count(&input, "name=\"kpi_keys[]\""), 1);
    assert_eq!(count(&input, "aria-invalid"), 0);

    // And on to the results: 800 / (499.5 + 1234.56) = 0.4613...
    let (status, _, again) = post_form(
        "/calculate",
        calculate_body(&["debt_ratio"], &pairs(&typed)),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(again.contains(&format!(">{}<", italian(800.0 / 1734.06, 4))));
}

#[tokio::test]
async fn changing_the_selection_without_any_kpi_keeps_the_amounts() {
    let typed = pairs(&[("pos_49", "1.234,56"), ("pos_79", "800")]);
    for kpis in [vec![], vec![("kpi_keys", "does_not_exist")]] {
        let mut fields = pairs(&kpis);
        fields.extend(typed.clone());
        let (status, headers, page) = post_form("/input", encode(&fields)).await;

        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(location(&headers), "");
        assert!(page.contains("id=\"errore-selezione\""));
        assert!(page.contains("Seleziona almeno un KPI."));
        assert_eq!(hidden_amounts(&page), typed);
        assert!(ticked_kpis(&page).is_empty());

        // The amounts are still there after choosing a KPI on that page.
        let body = selection_body(&page, &["cash_ratio"]);
        let (status, _, input) = post_form("/input", body).await;
        assert_eq!(status, StatusCode::OK);
        assert!(input.contains("name=\"pos_49\" value=\"1.234,56\""));
        assert!(input.contains("name=\"pos_79\" value=\"800\""));
    }
}

#[tokio::test]
async fn no_amount_ever_reaches_a_location_header() {
    let amount = "98765,43";
    let requests = [
        ("/input", "kpi_keys=cash_ratio&pos_49=98765%2C43"),
        ("/input", "pos_49=98765%2C43"),
        ("/input", "kpi_keys=cash_ratio&pos_49=98765%2C43&pos_999=1"),
        ("/select", "kpi_keys%5B%5D=cash_ratio&pos_49=98765%2C43"),
        ("/select", "pos_49=98765%2C43"),
        ("/edit", "kpi_keys%5B%5D=cash_ratio&pos_49=98765%2C43"),
        ("/calculate", "kpi_keys%5B%5D=cash_ratio&pos_49=98765%2C43"),
        (
            "/calculate",
            "kpi_keys%5B%5D=cash_ratio&pos_49=98765%2C43&pos_79=x",
        ),
    ];
    for (uri, body) in requests {
        let (status, headers, page) = post_form(uri, body).await;
        assert!(!status.is_redirection(), "{uri} {body}: {status}");
        assert_eq!(location(&headers), "", "{uri} {body}");
        // Nor a link of the page.
        for link in ["href=\"", "action=\""] {
            for target in page.split(link).skip(1) {
                let target = target.split('"').next().unwrap();
                assert!(!target.contains("98765"), "{uri} {body}: {target}");
            }
        }
        if status == StatusCode::OK && uri != "/calculate" {
            assert!(
                page.contains(&format!("value=\"{amount}\"")),
                "{uri} {body}"
            );
        }
    }
}

#[tokio::test]
async fn select_route_and_carried_amounts_are_checked_like_the_other_routes() {
    for (uri, body, text) in [
        ("/select", "pos_49=100", "Nessun KPI selezionato"),
        (
            "/select",
            "kpi_keys%5B%5D=does_not_exist&pos_49=100",
            "Nessun KPI selezionato",
        ),
        ("/select", "kpi_keys%5B%5D=cash_ratio&pos_999=5", "pos_999"),
        (
            "/select",
            "kpi_keys%5B%5D=cash_ratio&pos_49=1&pos_49=2",
            "Campi ripetuti: pos_49",
        ),
        ("/input", "kpi_keys=cash_ratio&pos_999=5", "pos_999"),
        (
            "/input",
            "kpi_keys=cash_ratio&pos_49=1&pos_49=2",
            "Campi ripetuti: pos_49",
        ),
    ] {
        let (status, _, page) = post_form(uri, body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{uri} {body}");
        assert!(page.contains(text), "{uri} {body}");
        assert!(!page.contains("form-check-input"), "{uri} {body}");
    }

    let (status, headers, _) = get("/select").await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(location(&headers), "/");

    // Carried amounts are escaped like every other typed value.
    let fields = pairs(&[
        ("kpi_keys[]", "cash_ratio"),
        ("pos_49", "\"><script>x</script>"),
    ]);
    let (status, _, page) = post_form("/select", encode(&fields)).await;
    assert_eq!(status, StatusCode::OK);
    assert!(!page.contains("<script>x"));
    assert!(page.contains("&lt;script&gt;x"));
}

#[tokio::test]
async fn an_ordinary_first_visit_has_no_ticks_and_no_carried_amounts() {
    let (status, _, page) = get("/").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(count(&page, "class=\"form-check-input\""), 19);
    assert!(ticked_kpis(&page).is_empty());
    assert_eq!(count(&page, "type=\"hidden\""), 0);
    assert!(!page.contains("importi-conservati"));
}

#[tokio::test]
async fn indietro_on_the_input_page_keeps_ticks_and_amounts_even_invalid_ones() {
    let typed = pairs(&[
        ("pos_31", "12o.000"),
        ("pos_49", "1.234"),
        ("pos_79", "800"),
    ]);
    let kpis = ["current_ratio", "cash_ratio"];

    // Same buttons on the empty form and on the form that comes back with errors.
    let (_, _, empty) = get("/input?kpis=current_ratio,cash_ratio").await;
    let (status, _, with_errors) = post_form("/calculate", calculate_body(&kpis, &typed)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    for page in [&empty, &with_errors] {
        let form = page.split("id=\"input-data-form\"").nth(1).unwrap();
        let form = form.split("</form>").next().unwrap();
        let buttons: Vec<&str> = form
            .split("<button type=\"submit\"")
            .skip(1)
            .map(|chunk| chunk.split("</button>").next().unwrap())
            .collect();
        // Enter in a field presses the first submit button: the calculation.
        assert_eq!(buttons.len(), 2);
        assert!(buttons[0].contains("Calcola KPI"));
        assert!(!buttons[0].contains("formaction"));
        assert!(buttons[1].contains("formaction=\"/select\""));
        assert!(buttons[1].ends_with(">Indietro"));
        assert!(!form.contains("href=\"/\""));
    }

    // The browser sends every field of the form, the empty ones too.
    let mut fields = typed.clone();
    fields.push(("pos_50".to_string(), String::new()));
    let (status, headers, select) = post_form("/select", calculate_body(&kpis, &fields)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(location(&headers), "");
    assert_eq!(ticked_kpis(&select), vec!["cash_ratio", "current_ratio"]);
    assert_eq!(hidden_amounts(&select), typed);

    // Back on the input page the mistyped amount is there, to be corrected.
    let (status, _, input) = post_form("/input", selection_body(&select, &["cash_ratio"])).await;
    assert_eq!(status, StatusCode::OK);
    for (name, value) in &typed {
        let field = format!("name=\"{name}\" value=\"{value}\"");
        assert!(input.contains(&field), "{field}");
    }

    // Nothing typed yet: the ticks stay and the ordinary redirect applies.
    let (status, _, select) = post_form("/select", calculate_body(&["cash_ratio"], &[])).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(ticked_kpis(&select), vec!["cash_ratio"]);
    assert!(!select.contains("importi-conservati"));
    let (status, headers, _) = post_form("/input", selection_body(&select, &["cash_ratio"])).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(location(&headers), "/input?kpis=cash_ratio");
}
