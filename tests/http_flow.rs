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
async fn the_error_message_in_the_query_string_is_escaped() {
    let (status, _, body) = get("/?error=%3Cscript%3Ealert(1)%3C%2Fscript%3E").await;

    assert_eq!(status, StatusCode::OK);
    assert!(!body.contains("<script>alert(1)"));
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

#[tokio::test]
#[ignore = "defect: the input page shows every balance-sheet position, not only the ones the selected KPIs need (the balance check uses all of them)"]
async fn input_page_shows_only_the_fields_the_selected_kpis_need() {
    let (_, _, body) = get("/input?kpis=cash_ratio").await;

    // Cash ratio = C.IV / current liabilities: intangible assets are not needed.
    assert!(body.contains("name=\"pos_49\""));
    assert!(!body.contains("name=\"pos_1\""));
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
            format!("{value:.2}")
        } else {
            format!("{value:.4}")
        };
        assert!(body.contains(&shown), "KPI {number} ({key}): {shown}");
    }
    // Total assets = total equity and liabilities = 4,170,000.
    assert!(!body.contains("Non equilibrato"));
    assert_eq!(count(&body, "4170000.00"), 2);
    assert!(!body.contains(">n.d.<"));
    assert!(!body.contains(">n.s.<"));
    // Formula text of each KPI is shown; table headers are scoped.
    assert!(body.contains("Attività Correnti / Passività Correnti"));
    assert!(body.contains("<th scope=\"col\""));
    assert_eq!(count(&body, "<th scope=\"row\""), 19);
    assert_eq!(count(&body, "<dt>Formula</dt>"), 19);
}

#[tokio::test]
async fn results_never_show_the_unsourced_rules_of_thumb() {
    let case = golden_case("a_ordinario_sano");
    let keys = kpi_keys();
    let selected: Vec<&str> = keys.iter().map(|(_, key)| key.as_str()).collect();

    let (_, _, results) = post_form(
        "/calculate",
        calculate_body(&selected, &golden_fields(&case)),
    )
    .await;
    let (_, _, selection) = get("/").await;
    let (_, _, input) = get("/input?kpis=current_ratio,quick_ratio").await;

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

    assert!(!status.is_server_error());
    assert!(!body.contains("<script>alert(1)"));
    assert!(body.contains("Valore non valido"));
}

#[tokio::test]
async fn empty_field_counts_as_zero() {
    let fields = pairs(&[("pos_49", ""), ("pos_50", "   "), ("pos_79", "200")]);
    let (status, _, body) = post_form("/calculate", calculate_body(&["cash_ratio"], &fields)).await;

    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("Risultati KPI"));
    assert!(body.contains("0.0000"));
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
    assert!(body.contains("0.3333"));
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
    assert!(body.contains("1.2618"));
    assert!(body.contains("Attenzione"));
    assert!(body.contains("Patrimonio netto negativo."));
}

#[tokio::test]
async fn unbalanced_balance_sheet_is_flagged() {
    let fields = pairs(&[("pos_49", "100"), ("pos_79", "40")]);
    let (status, _, body) = post_form("/calculate", calculate_body(&["cash_ratio"], &fields)).await;

    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("Non equilibrato"));
    assert!(body.contains("100.00"));
    assert!(body.contains("40.00"));
    assert!(body.contains("2.5000"));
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
        let (status, _, _) = post_form(uri, body.clone()).await;
        assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE, "{uri}");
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
    let (status, _, _) = send(request).await;

    assert_eq!(status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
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
    assert!(input.contains("id=\"hint-importi\""));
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
    assert!(body.contains("Non equilibrato"));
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
        assert!(!body.contains("<script src"), "{page}");
        assert!(!body.contains("bootstrap.bundle"), "{page}");
    }
    let (status, _, _) = get("/static/vendor/bootstrap-5.3.3/bootstrap.bundle.min.js").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
