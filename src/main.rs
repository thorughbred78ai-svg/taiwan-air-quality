// 台灣空氣品質 AQI 平台 / Taiwan Air Quality (AQI) Platform
// Creator: HHHuang. License: MIT.
//
// 功能：環境部 MOENV AQI 測站地圖（MapLibre GL JS OSM/NLSC）、AQI 官方分級與健康
//       建議、縣市彙總、本機歷史快照趨勢、CSV 匯出、訂閱規則 demo、
//       氣象署 CWA 紫外線（選配金鑰）、時間序列歷線目錄/查詢/CSV 與指標儀表板
//       （皆源自本機快照與即時彙總，無金鑰/無快照一律 cannot_judge）。
//
// 資料來源（2026-12-26 實測）：
//   環境部 MOENV 環境資料開放平臺 AQX_P_432（空氣品質指標 AQI，每小時）：
//     GET https://data.moenv.gov.tw/api/v2/aqx_p_432?api_key=...&limit=1000&sort=ImportDate desc&format=JSON
//     無 api_key 實測回 HTTP 200 純文字「api_key 不存在。」——必須使用者自備金鑰
//     （至 https://data.moenv.gov.tw 註冊申請），本專案不內建任何金鑰。
//   政府資料開放平臺 dataset 40448「空氣品質指標(AQI)」之 distribution 亦指向
//     同一 MOENV API（需 api_key），無免金鑰即時 AQI 來源。
//   空氣品質監測網 airtw.moenv.gov.tw 無公開免金鑰 JSON（探測 /json/AQI.json
//     回 HTML 錯誤頁），不爬取、不假造。
//   氣象署 CWA O-A0005-001 紫外線指數：無 Authorization 實測 401，
//     需使用者自備 CWA_API_KEY（選配，未設定時誠實標示無法判讀）。
// 金鑰：只讀環境變數 MOENV_API_KEY / CWA_API_KEY（建議放
//       ~/.config/taiwan-open/air-quality.env mode 600 以 systemd
//       EnvironmentFile 載入），不寫入 repo、不記錄、不回傳前端、
//       只送往 MOENV / CWA 官方端點（curl 設定經 stdin，金鑰不進 argv）。
// 誠實邊界：無金鑰/抓取失敗/測站無 AQI 值一律「無法判讀」，絕不標示安全/良好；
//       歷史趨勢為本機快照累積（服務未運行期間無資料），非官方歷史資料庫。
//       非官方工具，正式資訊以環境部空氣品質監測網為準。
// 上游抓取以系統 curl 子程序進行（與同系列專案一致）；AQI 快取 10 分鐘。

#[cfg(feature = "mimalloc")]
service_core::define_global_allocator!();

use axum::{
    extract::{Query, State},
    http::{header, StatusCode},
    response::{Html, IntoResponse, Json, Response},
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

mod ai_feature;
mod ai_status;
#[allow(dead_code)]
mod pmtiles;
const INDEX: &str = include_str!("index.html");
const MOENV_AQI_URL: &str = "https://data.moenv.gov.tw/api/v2/aqx_p_432";
const CWA_UV_URL: &str = "https://opendata.cwa.gov.tw/api/v1/rest/datastore/O-A0005-001";
const APP_UA: &str = "taiwan-air-quality/1.0 (open source; contact via GitHub)";
const CACHE_TTL_SECS: u64 = 600;
const UV_CACHE_TTL_SECS: u64 = 3600;
const HISTORY_CAP: usize = 1000;

fn now_epoch() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

// ---------------------------------------------------------------- AQI grades
/// Official MOENV AQI bands. Unknown (no value) is never "good".
/// (id, zh, en, min, max, color, advice_general_zh, advice_sensitive_zh,
///  advice_general_en, advice_sensitive_en)
const GRADES: &[(&str, &str, &str, i64, i64, &str, &str, &str, &str, &str)] = &[
    ("good", "良好", "Good", 0, 50, "#009865",
     "空氣品質良好，可正常戶外活動。", "空氣品質良好，可正常戶外活動。",
     "Air quality is good; normal outdoor activities.", "Air quality is good; normal outdoor activities."),
    ("moderate", "普通", "Moderate", 51, 100, "#f7d117",
     "空氣品質普通，可正常戶外活動。", "極敏感族群如出現咳嗽或呼吸急促，宜減少戶外活動。",
     "Air quality is moderate; normal outdoor activities.",
     "Very sensitive people with cough or shortness of breath should reduce outdoor exertion."),
    ("usg", "對敏感族群不健康", "Unhealthy for sensitive groups", 101, 150, "#f7941d",
     "一般民眾可正常戶外活動，如有不適宜減少活動。", "敏感族群宜減少戶外活動，必要外出宜配戴口罩。",
     "General public may be active outdoors; reduce activity if unwell.",
     "Sensitive groups should reduce outdoor exertion and wear a mask when going out."),
    ("unhealthy", "對所有族群不健康", "Unhealthy", 151, 200, "#ed1c24",
     "一般民眾宜減少戶外活動，必要外出宜配戴口罩。", "敏感族群應減少戶外活動，必要外出應配戴口罩。",
     "General public should reduce outdoor exertion and wear a mask when going out.",
     "Sensitive groups should reduce outdoor exertion and wear a mask when going out."),
    ("very_unhealthy", "非常不健康", "Very unhealthy", 201, 300, "#8e24aa",
     "一般民眾應避免戶外活動，必要外出應配戴口罩。", "敏感族群應留在室內並減少體力消耗。",
     "General public should avoid outdoor exertion and wear a mask when going out.",
     "Sensitive groups should stay indoors and reduce physical exertion."),
    ("hazardous", "危害", "Hazardous", 301, 500, "#7e0023",
     "一般民眾應避免戶外活動，必要外出應配戴口罩。", "敏感族群應留在室內並減少體力消耗。",
     "General public should avoid outdoor exertion and wear a mask when going out.",
     "Sensitive groups should stay indoors and reduce physical exertion."),
];

fn grade_of(aqi: Option<i64>) -> &'static str {
    match aqi {
        None => "unknown",
        Some(v) if v < 0 => "unknown",
        Some(v) => GRADES.iter().find(|g| v <= g.4).map(|g| g.0).unwrap_or("hazardous"),
    }
}

fn grade_color(grade: &str) -> &'static str {
    GRADES.iter().find(|g| g.0 == grade).map(|g| g.5).unwrap_or("#64748b")
}

// ------------------------------------------------------------------- models
#[derive(Clone, Serialize, Deserialize, Default)]
struct Station {
    site_id: String,
    site_name: String,
    county: String,
    aqi: Option<i64>,
    grade: String,
    pollutant: String,
    status: String,
    pm25: Option<f64>,
    pm10: Option<f64>,
    o3: Option<f64>,
    no2: Option<f64>,
    so2: Option<f64>,
    co: Option<f64>,
    wind_speed: Option<f64>,
    wind_direc: Option<f64>,
    publish_time: String,
    lat: Option<f64>,
    lon: Option<f64>,
}

#[derive(Clone, Serialize, Deserialize, Default)]
struct CountySummary {
    county: String,
    stations: usize,
    stations_with_aqi: usize,
    avg_aqi: Option<f64>,
    max_aqi: Option<i64>,
    worst_station: Option<String>,
    grade: String, // grade of max_aqi; unknown when no data, never "good"
}

#[derive(Clone, Serialize, Deserialize, Default)]
struct Snapshot {
    fetched_at: i64,
    publish_time: String,
    station_count: usize,
    counties: Vec<CountySummary>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Rule {
    id: String,
    county: String,
    threshold: i64,
    created_at: i64,
}

#[derive(Clone, Default)]
struct AqiData {
    status: String, // ok | no_key | upstream_error | unknown
    error: Option<String>,
    fetched_at: Option<i64>,
    publish_time: Option<String>,
    stations: Vec<Station>,
}

struct AppState {
    cache: Mutex<Option<(Instant, AqiData)>>,
    uv_cache: Mutex<Option<(Instant, Value)>>,
    history: Mutex<Vec<Snapshot>>,
    rules: Mutex<Vec<Rule>>,
    last_activity: Mutex<Instant>,
}

fn data_dir() -> std::path::PathBuf {
    std::env::var("AIR_QUALITY_DATA_DIR").map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::PathBuf::from("data"))
}

fn load_json<T: for<'de> Deserialize<'de> + Default>(name: &str) -> T {
    let p = data_dir().join(name);
    std::fs::read_to_string(p).ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_json<T: Serialize>(name: &str, v: &T) {
    let dir = data_dir();
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(s) = serde_json::to_string(v) {
        let tmp = dir.join(format!("{name}.tmp"));
        if std::fs::write(&tmp, s).is_ok() {
            let _ = std::fs::rename(&tmp, dir.join(name));
        }
    }
}

fn csv_escape(s: &str) -> String {
    tw_data_utils::csv_escape(s)
}

fn url_encode(s: &str) -> String {
    tw_data_utils::url_encode(s)
}

fn curl_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Fetch via curl; URL (which may carry the API key) goes through stdin config
/// so the key never appears in argv or logs.
async fn curl_fetch(url: &str, timeout_secs: u64) -> Result<(u16, Vec<u8>), String> {
    let mut cfg = String::new();
    cfg.push_str("silent\nshow-error\ncompressed\n");
    cfg.push_str(&format!("max-time = {timeout_secs}\n"));
    cfg.push_str(&format!("user-agent = \"{}\"\n", curl_escape(APP_UA)));
    cfg.push_str("header = \"Accept: application/json\"\n");
    cfg.push_str("write-out = \"\\n%{http_code}\"\n");
    cfg.push_str(&format!("url = \"{}\"\n", curl_escape(url)));
    let mut child = tokio::process::Command::new("curl")
        .args(["-K", "-"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("curl spawn failed: {e}"))?;
    use tokio::io::AsyncWriteExt;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(cfg.as_bytes()).await;
    }
    let out = child.wait_with_output().await.map_err(|e| format!("curl wait failed: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let (body, code) = match text.rfind('\n') {
        Some(i) => (text[..i].to_string(), text[i + 1..].trim().parse::<u16>().unwrap_or(0)),
        None => (text, 0),
    };
    if code == 0 {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() { "upstream empty response".into() } else { err });
    }
    Ok((code, body.into_bytes()))
}

// ------------------------------------------------------------------ parsing
fn f64_field(v: &Value, key: &str) -> Option<f64> {
    match &v[key] {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse::<f64>().ok(),
        _ => None,
    }
}

fn str_field(v: &Value, key: &str) -> String {
    match &v[key] {
        Value::String(s) => s.trim().to_string(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    }
}

/// Parse MOENV AQX_P_432 payload: {"records":[...]} or a bare array.
/// Field names are lower-case upstream (sitename, county, aqi, pm2.5, ...).
fn parse_stations(v: &Value) -> Vec<Station> {
    let records = if let Some(a) = v.as_array() {
        a.clone()
    } else if let Some(a) = v["records"].as_array() {
        a.clone()
    } else {
        return Vec::new();
    };
    records.iter().map(|r| {
        let aqi = f64_field(r, "aqi").map(|x| x.round() as i64).filter(|x| *x >= 0);
        Station {
            site_id: str_field(r, "siteid"),
            site_name: str_field(r, "sitename"),
            county: str_field(r, "county"),
            grade: grade_of(aqi).to_string(),
            aqi,
            pollutant: str_field(r, "pollutant"),
            status: str_field(r, "status"),
            pm25: f64_field(r, "pm2.5"),
            pm10: f64_field(r, "pm10"),
            o3: f64_field(r, "o3"),
            no2: f64_field(r, "no2"),
            so2: f64_field(r, "so2"),
            co: f64_field(r, "co"),
            wind_speed: f64_field(r, "wind_speed"),
            wind_direc: f64_field(r, "wind_direc"),
            publish_time: str_field(r, "publishtime"),
            lat: f64_field(r, "latitude"),
            lon: f64_field(r, "longitude"),
        }
    }).collect()
}

fn summarize_counties(stations: &[Station]) -> Vec<CountySummary> {
    let mut map: HashMap<String, Vec<&Station>> = HashMap::new();
    for s in stations {
        if !s.county.is_empty() {
            map.entry(s.county.clone()).or_default().push(s);
        }
    }
    let mut out: Vec<CountySummary> = map.into_iter().map(|(county, list)| {
        let with: Vec<&&Station> = list.iter().filter(|s| s.aqi.is_some()).collect();
        let avg = if with.is_empty() { None } else {
            Some(with.iter().map(|s| s.aqi.unwrap() as f64).sum::<f64>() / with.len() as f64)
        };
        let worst = with.iter().max_by_key(|s| s.aqi.unwrap());
        let max_aqi = worst.map(|s| s.aqi.unwrap());
        CountySummary {
            county,
            stations: list.len(),
            stations_with_aqi: with.len(),
            avg_aqi: avg,
            max_aqi,
            worst_station: worst.map(|s| s.site_name.clone()),
            grade: grade_of(max_aqi).to_string(),
        }
    }).collect();
    // Worst first; counties with no data last (unknown is not "best").
    out.sort_by(|a, b| match (a.max_aqi, b.max_aqi) {
        (Some(x), Some(y)) => y.cmp(&x),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => a.county.cmp(&b.county),
    });
    out
}

/// Evaluate a subscription rule against county summaries.
/// No data for the county => "unknown", never "not triggered/safe".
fn rule_state(rule: &Rule, counties: &[CountySummary]) -> &'static str {
    match counties.iter().find(|c| c.county == rule.county) {
        None => "unknown",
        Some(c) => match c.max_aqi {
            None => "unknown",
            Some(m) if m >= rule.threshold => "triggered",
            Some(_) => "not_triggered",
        },
    }
}

/// Recursively collect numeric UVIndex values from a CWA payload.
fn collect_uv(v: &Value, out: &mut Vec<f64>) {
    match v {
        Value::Object(map) => {
            for (k, val) in map {
                if k.eq_ignore_ascii_case("UVIndex") {
                    if let Some(x) = val.as_f64()
                        .or_else(|| val.as_str().and_then(|s| s.trim().parse::<f64>().ok()))
                    {
                        if x >= 0.0 { out.push(x); }
                    }
                } else {
                    collect_uv(val, out);
                }
            }
        }
        Value::Array(a) => a.iter().for_each(|x| collect_uv(x, out)),
        _ => {}
    }
}

// ------------------------------------------------------------------- fetch
async fn fetch_aqi(state: &Arc<AppState>) -> AqiData {
    let key = std::env::var("MOENV_API_KEY").unwrap_or_default();
    if key.trim().is_empty() {
        return AqiData {
            status: "no_key".into(),
            error: Some("MOENV_API_KEY not set".into()),
            ..Default::default()
        };
    }
    let url = format!(
        "{MOENV_AQI_URL}?api_key={}&limit=1000&sort=ImportDate%20desc&format=JSON",
        url_encode(key.trim())
    );
    match curl_fetch(&url, 30).await {
        Ok((status, body)) => {
            if !(200..300).contains(&status) {
                return AqiData {
                    status: "upstream_error".into(),
                    error: Some(format!("http_{status}")),
                    fetched_at: Some(now_epoch()),
                    ..Default::default()
                };
            }
            // MOENV returns HTTP 200 plain text (e.g. api_key 不存在。) on key errors.
            match serde_json::from_slice::<Value>(&body) {
                Ok(v) => {
                    let stations = parse_stations(&v);
                    if stations.is_empty() {
                        return AqiData {
                            status: "upstream_error".into(),
                            error: Some("empty_or_unexpected_payload".into()),
                            fetched_at: Some(now_epoch()),
                            ..Default::default()
                        };
                    }
                    let publish_time = stations.iter()
                        .map(|s| s.publish_time.clone())
                        .filter(|s| !s.is_empty())
                        .max();
                    let data = AqiData {
                        status: "ok".into(),
                        error: None,
                        fetched_at: Some(now_epoch()),
                        publish_time: publish_time.clone(),
                        stations,
                    };
                    // Append a local snapshot when the publish time moves on.
                    let counties = summarize_counties(&data.stations);
                    let mut hist = state.history.lock().unwrap();
                    let is_new = hist.last()
                        .map(|h| Some(&h.publish_time) != publish_time.as_ref())
                        .unwrap_or(true);
                    if is_new {
                        hist.push(Snapshot {
                            fetched_at: now_epoch(),
                            publish_time: publish_time.unwrap_or_default(),
                            station_count: data.stations.len(),
                            counties,
                        });
                        if hist.len() > HISTORY_CAP {
                            let excess = hist.len() - HISTORY_CAP;
                            hist.drain(..excess);
                        }
                        save_json("history.json", &*hist);
                    }
                    data
                }
                Err(_) => AqiData {
                    status: "upstream_error".into(),
                    error: Some("non_json_response_check_api_key".into()),
                    fetched_at: Some(now_epoch()),
                    ..Default::default()
                },
            }
        }
        Err(e) => AqiData {
            status: "upstream_error".into(),
            error: Some(e.chars().take(200).collect()),
            fetched_at: Some(now_epoch()),
            ..Default::default()
        },
    }
}

async fn get_aqi(state: &Arc<AppState>, force: bool) -> AqiData {
    if !force {
        let c = state.cache.lock().unwrap();
        if let Some((t, d)) = &*c {
            if t.elapsed() < Duration::from_secs(CACHE_TTL_SECS) {
                return d.clone();
            }
        }
    }
    let data = fetch_aqi(state).await;
    *state.cache.lock().unwrap() = Some((Instant::now(), data.clone()));
    data
}

fn aqi_json(data: &AqiData) -> Value {
    let counties = summarize_counties(&data.stations);
    let with_aqi: Vec<&Station> = data.stations.iter().filter(|s| s.aqi.is_some()).collect();
    let worst = with_aqi.iter().max_by_key(|s| s.aqi.unwrap());
    json!({
        "status": data.status,
        "judgement": if data.status == "ok" && !with_aqi.is_empty() { "known" } else { "unknown" },
        "has_key": !std::env::var("MOENV_API_KEY").unwrap_or_default().trim().is_empty(),
        "error": data.error,
        "fetched_at": data.fetched_at,
        "publish_time": data.publish_time,
        "station_count": data.stations.len(),
        "stations_with_aqi": with_aqi.len(),
        "worst_station": worst.map(|s| json!({
            "site_name": s.site_name, "county": s.county, "aqi": s.aqi, "grade": s.grade,
        })),
        "counties": counties,
        "stations": data.stations,
        "source_zh": "環境部 MOENV AQX_P_432（需使用者自備 api_key；無免金鑰即時來源，2026-12-26 實測）",
        "source_en": "MOENV AQX_P_432 (user-supplied api_key required; no keyless live source, probed 2026-12-26)",
        "disclaimer_zh": "非官方工具；無金鑰或抓取失敗為「無法判讀」，不代表空氣品質良好或安全，正式資訊以環境部空氣品質監測網為準",
        "disclaimer_en": "Unofficial tool; no key or a failed fetch means unknown, never good or safe. Official MOENV air quality site prevails.",
        "official_site": "https://airtw.moenv.gov.tw",
    })
}

// -------------------------------------------------------------------- APIs
async fn api_aqi(State(state): State<Arc<AppState>>) -> Json<Value> {
    Json(aqi_json(&get_aqi(&state, false).await))
}

async fn api_refresh(State(state): State<Arc<AppState>>) -> Json<Value> {
    Json(aqi_json(&get_aqi(&state, true).await))
}

async fn api_counties(State(state): State<Arc<AppState>>) -> Json<Value> {
    let data = get_aqi(&state, false).await;
    Json(json!({
        "status": data.status,
        "publish_time": data.publish_time,
        "counties": summarize_counties(&data.stations),
    }))
}

async fn api_grades() -> Json<Value> {
    let grades: Vec<Value> = GRADES.iter().map(|g| json!({
        "id": g.0, "name_zh": g.1, "name_en": g.2, "min": g.3, "max": g.4,
        "color": g.5,
        "advice_general_zh": g.6, "advice_sensitive_zh": g.7,
        "advice_general_en": g.8, "advice_sensitive_en": g.9,
    })).collect();
    Json(json!({
        "grades": grades,
        "unknown_zh": "無法判讀：無資料不代表良好或安全",
        "unknown_en": "Unknown: no data never means good or safe",
        "source_zh": "環境部空氣品質指標 AQI 分級與健康建議（摘要，正式內容以環境部公告為準）",
        "source_en": "MOENV AQI bands and health guidance (summary; official MOENV guidance prevails)",
    }))
}

async fn api_history(State(state): State<Arc<AppState>>) -> Json<Value> {
    let hist = state.history.lock().unwrap().clone();
    Json(json!({
        "snapshots": hist.len(),
        "history": hist,
        "note_zh": "歷史趨勢為本機快照累積：僅在服務運行且成功抓取時記錄，服務未運行期間無資料，非官方歷史資料庫",
        "note_en": "History is accumulated local snapshots: recorded only while this service runs and fetches succeed; gaps mean the service was off. Not an official archive.",
    }))
}

#[derive(Deserialize)]
struct ExportQuery {
    #[serde(rename = "type")]
    kind: Option<String>,
}

async fn api_export_csv(
    State(state): State<Arc<AppState>>,
    Query(q): Query<ExportQuery>,
) -> Response {
    if q.kind.as_deref() == Some("history") {
        let hist = state.history.lock().unwrap().clone();
        let mut out = String::from("fetched_at,publish_time,county,stations,stations_with_aqi,avg_aqi,max_aqi,grade,worst_station\n");
        for h in &hist {
            for c in &h.counties {
                out.push_str(&format!("{},{},{},{},{},{},{},{},{}\n",
                    h.fetched_at, csv_escape(&h.publish_time), csv_escape(&c.county),
                    c.stations, c.stations_with_aqi,
                    c.avg_aqi.map(|x| format!("{x:.1}")).unwrap_or_default(),
                    c.max_aqi.map(|x| x.to_string()).unwrap_or_default(),
                    csv_escape(&c.grade),
                    csv_escape(c.worst_station.as_deref().unwrap_or(""))));
            }
        }
        return ([(header::CONTENT_TYPE, "text/csv; charset=utf-8")], out).into_response();
    }
    let data = get_aqi(&state, false).await;
    let mut out = String::from("site_id,site_name,county,aqi,grade,pollutant,status,pm2.5,pm10,o3,no2,so2,co,wind_speed,wind_direc,publish_time,latitude,longitude\n");
    for s in &data.stations {
        let f = |x: Option<f64>| x.map(|v| v.to_string()).unwrap_or_default();
        out.push_str(&format!("{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}\n",
            csv_escape(&s.site_id), csv_escape(&s.site_name), csv_escape(&s.county),
            s.aqi.map(|x| x.to_string()).unwrap_or_default(), csv_escape(&s.grade),
            csv_escape(&s.pollutant), csv_escape(&s.status),
            f(s.pm25), f(s.pm10), f(s.o3), f(s.no2), f(s.so2), f(s.co),
            f(s.wind_speed), f(s.wind_direc), csv_escape(&s.publish_time),
            f(s.lat), f(s.lon)));
    }
    ([(header::CONTENT_TYPE, "text/csv; charset=utf-8")], out).into_response()
}


// ------------------------------------------------- time series + indicators
// Series are derived only from accumulated local snapshots (which exist only
// after successful MOENV fetches with a user-supplied key). With no key or no
// snapshots the judgement is "cannot_judge": never good/safe, never backfilled.
fn series_defs(hist: &[Snapshot]) -> Vec<(String, String, String, String)> {
    let mut defs = vec![
        ("national_avg_aqi".into(), "全國平均 AQI（測站加權）".into(), "National average AQI (station-weighted)".into(), "AQI".into()),
        ("national_max_aqi".into(), "全國最高 AQI".into(), "National maximum AQI".into(), "AQI".into()),
        ("stations_with_aqi".into(), "有 AQI 值測站數".into(), "Stations with an AQI value".into(), "stations".into()),
        ("station_count".into(), "測站總數".into(), "Total stations".into(), "stations".into()),
    ];
    let mut counties: Vec<String> = Vec::new();
    for h in hist {
        for c in &h.counties {
            if !counties.contains(&c.county) { counties.push(c.county.clone()); }
        }
    }
    counties.sort();
    for c in counties {
        defs.push((format!("county_avg_aqi:{c}"), format!("{c} 平均 AQI"), format!("{c} average AQI"), "AQI".into()));
        defs.push((format!("county_max_aqi:{c}"), format!("{c} 最高 AQI"), format!("{c} maximum AQI"), "AQI".into()));
    }
    defs
}

fn series_value(snap: &Snapshot, id: &str) -> Option<f64> {
    match id {
        "national_avg_aqi" => {
            let (mut sum, mut n) = (0.0f64, 0usize);
            for c in &snap.counties {
                if let Some(a) = c.avg_aqi { sum += a * c.stations_with_aqi as f64; n += c.stations_with_aqi; }
            }
            if n == 0 { None } else { Some(sum / n as f64) }
        }
        "national_max_aqi" => snap.counties.iter().filter_map(|c| c.max_aqi).max().map(|x| x as f64),
        "stations_with_aqi" => Some(snap.counties.iter().map(|c| c.stations_with_aqi).sum::<usize>() as f64),
        "station_count" => Some(snap.station_count as f64),
        _ => {
            let (kind, county) = id.split_once(':')?;
            let c = snap.counties.iter().find(|c| c.county == county)?;
            match kind {
                "county_avg_aqi" => c.avg_aqi,
                "county_max_aqi" => c.max_aqi.map(|x| x as f64),
                _ => None,
            }
        }
    }
}

fn series_points(hist: &[Snapshot], id: &str) -> Vec<Value> {
    hist.iter().filter_map(|h| series_value(h, id).map(|v| json!({
        "t": h.fetched_at, "publish_time": h.publish_time, "value": (v * 10.0).round() / 10.0,
    }))).collect()
}

fn ts_note(snapshots: usize) -> (String, String) {
    let has_key = !std::env::var("MOENV_API_KEY").unwrap_or_default().trim().is_empty();
    if snapshots > 0 || has_key {
        ("歷線源自本機快照累積（MOENV AQX_P_432 成功抓取時記錄），非官方歷史資料庫；服務未運行期間無資料、不補值。無快照時無法判讀，不代表空氣品質良好或安全。正式歷史查詢見環境部空氣品質監測網。".into(),
         "Series come from accumulated local snapshots (recorded on successful MOENV AQX_P_432 fetches), not an official archive; gaps mean the service was off and are never backfilled. No snapshots means cannot judge, never good or safe. See the official MOENV air quality site for official history.".into())
    } else {
        ("未設定 MOENV_API_KEY 且無合法免金鑰即時/歷史 AQI 來源（2026-12-26/27 實測），歷線無法判讀，不代表空氣品質良好或安全。請至環境部環境資料開放平臺申請 api_key 後設定環境變數，服務運行並成功抓取後即累積快照歷線；正式資訊見環境部空氣品質監測網。".into(),
         "MOENV_API_KEY is not set and there is no lawful keyless live/history AQI source (probed 2026-12-26/27), so the series cannot be judged; that never means good or safe. Apply for an api_key on the MOENV open data platform and set the env var; snapshots then accumulate while the service runs. Official information: MOENV air quality site.".into())
    }
}

#[derive(Deserialize)]
struct TsQuery {
    series: Option<String>,
    limit: Option<usize>,
}

async fn api_timeseries(State(state): State<Arc<AppState>>, Query(q): Query<TsQuery>) -> Response {
    let hist = state.history.lock().unwrap().clone();
    let defs = series_defs(&hist);
    let (note_zh, note_en) = ts_note(hist.len());
    if let Some(id) = q.series.as_deref().filter(|s| !s.is_empty()) {
        let Some(def) = defs.iter().find(|d| d.0 == id) else {
            return (StatusCode::NOT_FOUND, Json(json!({
                "status": "unknown_series", "judgement": "cannot_judge", "series": id,
                "error": "unknown series id; GET /api/timeseries lists the catalog",
                "note_zh": note_zh, "note_en": note_en,
                "official_site": "https://airtw.moenv.gov.tw",
            }))).into_response();
        };
        let mut points = series_points(&hist, id);
        let limit = q.limit.unwrap_or(1000).clamp(1, 1000);
        if points.len() > limit { points.drain(..points.len() - limit); }
        let known = !points.is_empty();
        return Json(json!({
            "status": if known { "ok" } else { "cannot_judge" },
            "judgement": if known { "known" } else { "cannot_judge" },
            "series": def.0, "name_zh": def.1, "name_en": def.2, "unit": def.3,
            "source_zh": "本機快照（MOENV AQX_P_432）", "source_en": "Local snapshots (MOENV AQX_P_432)",
            "points": points, "note_zh": note_zh, "note_en": note_en,
            "official_site": "https://airtw.moenv.gov.tw",
        })).into_response();
    }
    let catalog: Vec<Value> = defs.iter().map(|d| {
        let pts = series_points(&hist, &d.0);
        json!({
            "id": d.0, "name_zh": d.1, "name_en": d.2, "unit": d.3,
            "points": pts.len(),
            "judgement": if pts.is_empty() { "cannot_judge" } else { "known" },
            "first_publish_time": pts.first().map(|p| p["publish_time"].clone()),
            "last_publish_time": pts.last().map(|p| p["publish_time"].clone()),
            "query": format!("/api/timeseries?series={}", url_encode(&d.0)),
            "csv": format!("/api/timeseries.csv?series={}", url_encode(&d.0)),
        })
    }).collect();
    let any = catalog.iter().any(|c| c["judgement"] == "known");
    Json(json!({
        "status": if any { "ok" } else { "cannot_judge" },
        "judgement": if any { "known" } else { "cannot_judge" },
        "snapshots": hist.len(),
        "has_key": !std::env::var("MOENV_API_KEY").unwrap_or_default().trim().is_empty(),
        "series": catalog, "note_zh": note_zh, "note_en": note_en,
        "official_site": "https://airtw.moenv.gov.tw",
        "official_data_platform": "https://data.moenv.gov.tw",
    })).into_response()
}

async fn api_timeseries_csv(State(state): State<Arc<AppState>>, Query(q): Query<TsQuery>) -> Response {
    let hist = state.history.lock().unwrap().clone();
    let defs = series_defs(&hist);
    let mut out = String::from("series,timestamp_epoch,publish_time,value,unit\n");
    let selected: Vec<_> = match q.series.as_deref().filter(|s| !s.is_empty()) {
        Some(id) => {
            if !defs.iter().any(|d| d.0 == id) {
                return (StatusCode::NOT_FOUND,
                    [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
                    "unknown series id; GET /api/timeseries lists the catalog\n").into_response();
            }
            defs.iter().filter(|d| d.0 == id).collect()
        }
        None => defs.iter().collect(),
    };
    for d in selected {
        let mut pts = series_points(&hist, &d.0);
        let limit = q.limit.unwrap_or(1000).clamp(1, 1000);
        if pts.len() > limit { pts.drain(..pts.len() - limit); }
        for p in pts {
            out.push_str(&format!("{},{},{},{},{}\n",
                csv_escape(&d.0), p["t"], csv_escape(p["publish_time"].as_str().unwrap_or("")),
                p["value"], csv_escape(&d.3)));
        }
    }
    ([(header::CONTENT_TYPE, "text/csv; charset=utf-8")], out).into_response()
}

fn indicator(id: &str, zh: &str, en: &str, value: Option<f64>, unit: &str,
             detail_zh: String, detail_en: String) -> Value {
    json!({
        "id": id, "name_zh": zh, "name_en": en,
        "value": value.map(|v| (v * 10.0).round() / 10.0), "unit": unit,
        "judgement": if value.is_some() { "known" } else { "cannot_judge" },
        "detail_zh": detail_zh, "detail_en": detail_en,
    })
}

fn build_indicators(data: &AqiData, hist: &[Snapshot], now: i64) -> Value {
    let counties = summarize_counties(&data.stations);
    let with: Vec<&Station> = data.stations.iter().filter(|s| s.aqi.is_some()).collect();
    let known = data.status == "ok" && !with.is_empty();
    let cj_zh = "無即時資料（無金鑰或抓取失敗）：無法判讀，不代表良好、安全或官方警戒狀態".to_string();
    let cj_en = "No live data (no key or fetch failed): cannot judge; never good, safe, or an official alert state".to_string();
    let avg_of = |f: &dyn Fn(&Station) -> Option<f64>| -> Option<f64> {
        let vals: Vec<f64> = data.stations.iter().filter_map(|s| f(s)).collect();
        if vals.is_empty() { None } else { Some(vals.iter().sum::<f64>() / vals.len() as f64) }
    };
    let max_of = |f: &dyn Fn(&Station) -> Option<f64>| -> Option<f64> {
        data.stations.iter().filter_map(|s| f(s)).fold(None, |a: Option<f64>, x| Some(a.map_or(x, |y| y.max(x))))
    };
    let mut dist = serde_json::Map::new();
    for g in ["good", "moderate", "usg", "unhealthy", "very_unhealthy", "hazardous", "unknown"] {
        dist.insert(g.into(), json!(data.stations.iter().filter(|s| s.grade == g).count()));
    }
    let mut grade_ind = indicator("grade_distribution", "AQI 分級測站分布", "Stations by AQI band",
        if known { Some(with.len() as f64) } else { None }, "stations",
        if known { "依環境部官方六級分級統計目前測站數；無法判讀測站另計，不併入良好".into() } else { cj_zh.clone() },
        if known { "Current station counts by the official MOENV six bands; unknown stations are counted separately, never as good".into() } else { cj_en.clone() });
    grade_ind["distribution"] = Value::Object(dist);
    let counties_with = counties.iter().filter(|c| c.max_aqi.is_some()).count();
    let freshness = match (known, data.fetched_at) {
        (true, Some(f)) => Some((now - f).max(0) as f64),
        _ => None,
    };
    let last_snap_age = hist.last().map(|h| (now - h.fetched_at).max(0) as f64);
    let indicators = vec![
        indicator("national_avg_aqi", "全國平均 AQI", "National average AQI",
            if known { avg_of(&|s| s.aqi.map(|x| x as f64)) } else { None }, "AQI",
            if known { format!("{} 個有值測站之平均（本機彙總，非官方全國指標）", with.len()) } else { cj_zh.clone() },
            if known { format!("Mean over {} stations with values (local aggregate, not an official national index)", with.len()) } else { cj_en.clone() }),
        indicator("national_max_aqi", "全國最高 AQI", "National maximum AQI",
            if known { with.iter().map(|s| s.aqi.unwrap()).max().map(|x| x as f64) } else { None }, "AQI",
            if known { "目前最高測站 AQI；分級與健康建議見分級表".into() } else { cj_zh.clone() },
            if known { "Highest station AQI now; see the band table for guidance".into() } else { cj_en.clone() }),
        grade_ind,
        indicator("station_completeness_pct", "測站 AQI 完整度", "Station AQI completeness",
            if known && !data.stations.is_empty() { Some(with.len() as f64 * 100.0 / data.stations.len() as f64) } else { None }, "%",
            if known { format!("{}/{} 測站有 AQI 值", with.len(), data.stations.len()) } else { cj_zh.clone() },
            if known { format!("{}/{} stations report an AQI value", with.len(), data.stations.len()) } else { cj_en.clone() }),
        indicator("county_completeness_pct", "縣市資料完整度", "County data completeness",
            if known && !counties.is_empty() { Some(counties_with as f64 * 100.0 / counties.len() as f64) } else { None }, "%",
            if known { format!("{}/{} 縣市至少一站有值", counties_with, counties.len()) } else { cj_zh.clone() },
            if known { format!("{}/{} counties have at least one station with a value", counties_with, counties.len()) } else { cj_en.clone() }),
        indicator("pm25_avg", "PM2.5 平均", "PM2.5 average",
            if known { avg_of(&|s| s.pm25) } else { None }, "µg/m³",
            if known { "有值測站平均（本機彙總）".into() } else { cj_zh.clone() },
            if known { "Mean over stations reporting PM2.5 (local aggregate)".into() } else { cj_en.clone() }),
        indicator("pm25_max", "PM2.5 最高", "PM2.5 maximum",
            if known { max_of(&|s| s.pm25) } else { None }, "µg/m³",
            if known { "目前最高測站 PM2.5".into() } else { cj_zh.clone() },
            if known { "Highest station PM2.5 now".into() } else { cj_en.clone() }),
        indicator("pm10_avg", "PM10 平均", "PM10 average",
            if known { avg_of(&|s| s.pm10) } else { None }, "µg/m³",
            if known { "有值測站平均（本機彙總）".into() } else { cj_zh.clone() },
            if known { "Mean over stations reporting PM10 (local aggregate)".into() } else { cj_en.clone() }),
        indicator("o3_avg", "O3 平均", "O3 average",
            if known { avg_of(&|s| s.o3) } else { None }, "ppb",
            if known { "有值測站平均（本機彙總）".into() } else { cj_zh.clone() },
            if known { "Mean over stations reporting O3 (local aggregate)".into() } else { cj_en.clone() }),
        indicator("data_age_secs", "資料新鮮度（距抓取秒數）", "Data freshness (seconds since fetch)",
            freshness, "s",
            match &data.publish_time { Some(p) if known => format!("上游發布時間 {p}；快取 10 分鐘"), _ => cj_zh.clone() },
            match &data.publish_time { Some(p) if known => format!("Upstream publish time {p}; cached 10 minutes"), _ => cj_en.clone() }),
        indicator("history_snapshots", "本機歷史快照數", "Local history snapshots",
            Some(hist.len() as f64), "snapshots",
            if hist.is_empty() { "尚無快照：歷線無法判讀（需金鑰且服務運行成功抓取後累積），不代表空氣品質良好".into() }
            else { "本機累積快照，非官方歷史資料庫；未運行期間無資料".into() },
            if hist.is_empty() { "No snapshots yet: the time series cannot be judged (needs a key and successful fetches while running); never means good air".into() }
            else { "Locally accumulated snapshots, not an official archive; gaps mean the service was off".into() }),
        indicator("last_snapshot_age_secs", "距最近快照秒數", "Seconds since latest snapshot",
            last_snap_age, "s",
            if hist.is_empty() { "尚無快照，無法判讀".into() } else { "最近一筆本機快照距今秒數".into() },
            if hist.is_empty() { "No snapshot yet; cannot judge".into() } else { "Age of the latest local snapshot".into() }),
    ];
    json!({
        "status": if known { "ok" } else { "cannot_judge" },
        "judgement": if known { "known" } else { "cannot_judge" },
        "data_status": data.status,
        "has_key": !std::env::var("MOENV_API_KEY").unwrap_or_default().trim().is_empty(),
        "publish_time": data.publish_time, "fetched_at": data.fetched_at,
        "station_count": data.stations.len(), "stations_with_aqi": with.len(),
        "snapshots": hist.len(),
        "indicators": indicators,
        "note_zh": "指標為本機彙總（MOENV AQX_P_432 即時值＋本機快照），非官方警戒或官方全國指標；無資料一律無法判讀，不代表良好或安全。正式資訊以環境部空氣品質監測網為準。",
        "note_en": "Indicators are local aggregates (MOENV AQX_P_432 live values plus local snapshots), not official alerts or an official national index; missing data is always cannot-judge, never good or safe. The official MOENV air quality site prevails.",
        "official_site": "https://airtw.moenv.gov.tw",
    })
}

async fn api_indicators(State(state): State<Arc<AppState>>) -> Json<Value> {
    let data = get_aqi(&state, false).await;
    let hist = state.history.lock().unwrap().clone();
    Json(build_indicators(&data, &hist, now_epoch()))
}

async fn api_uv(State(state): State<Arc<AppState>>) -> Json<Value> {
    {
        let c = state.uv_cache.lock().unwrap();
        if let Some((t, v)) = &*c {
            if t.elapsed() < Duration::from_secs(UV_CACHE_TTL_SECS) {
                return Json(v.clone());
            }
        }
    }
    let key = std::env::var("CWA_API_KEY").unwrap_or_default();
    let result = if key.trim().is_empty() {
        json!({
            "status": "no_key", "judgement": "unknown", "has_key": false,
            "max_uv": null, "stations_with_uv": 0,
            "note_zh": "氣象署 CWA 紫外線 O-A0005-001 需使用者自備 CWA_API_KEY（無金鑰實測 401）；未設定時無法判讀，不代表紫外線低",
            "note_en": "CWA UV dataset O-A0005-001 needs a user-supplied CWA_API_KEY (401 without one, probed); unset means unknown, never low UV",
        })
    } else {
        let url = format!("{CWA_UV_URL}?Authorization={}&format=JSON", url_encode(key.trim()));
        match curl_fetch(&url, 30).await {
            Ok((status, body)) if (200..300).contains(&status) => {
                match serde_json::from_slice::<Value>(&body) {
                    Ok(v) => {
                        let mut uvs = Vec::new();
                        collect_uv(&v, &mut uvs);
                        if uvs.is_empty() {
                            json!({
                                "status": "upstream_error", "judgement": "unknown", "has_key": true,
                                "max_uv": null, "stations_with_uv": 0,
                                "note_zh": "CWA 回應中找不到 UVIndex 值，無法判讀",
                                "note_en": "No UVIndex values found in the CWA response; unknown",
                            })
                        } else {
                            let max_uv = uvs.iter().cloned().fold(f64::MIN, f64::max);
                            json!({
                                "status": "ok", "judgement": "known", "has_key": true,
                                "max_uv": max_uv, "stations_with_uv": uvs.len(),
                                "note_zh": "氣象署 CWA O-A0005-001 各站紫外線指數最大值（本機彙總）",
                                "note_en": "Maximum station UV index from CWA O-A0005-001 (locally aggregated)",
                            })
                        }
                    }
                    Err(_) => json!({
                        "status": "upstream_error", "judgement": "unknown", "has_key": true,
                        "max_uv": null, "stations_with_uv": 0,
                        "note_zh": "CWA 回應非 JSON，無法判讀",
                        "note_en": "CWA response was not JSON; unknown",
                    }),
                }
            }
            Ok((status, _)) => json!({
                "status": "upstream_error", "judgement": "unknown", "has_key": true,
                "error": format!("http_{status}"),
                "max_uv": null, "stations_with_uv": 0,
                "note_zh": "CWA 抓取失敗，無法判讀",
                "note_en": "CWA fetch failed; unknown",
            }),
            Err(e) => json!({
                "status": "upstream_error", "judgement": "unknown", "has_key": true,
                "error": e.chars().take(200).collect::<String>(),
                "max_uv": null, "stations_with_uv": 0,
                "note_zh": "CWA 抓取失敗，無法判讀",
                "note_en": "CWA fetch failed; unknown",
            }),
        }
    };
    *state.uv_cache.lock().unwrap() = Some((Instant::now(), result.clone()));
    Json(result)
}

#[derive(Deserialize)]
struct RuleInput {
    county: String,
    threshold: i64,
}

async fn api_rules(State(state): State<Arc<AppState>>) -> Json<Value> {
    let data = get_aqi(&state, false).await;
    let counties = summarize_counties(&data.stations);
    let rules = state.rules.lock().unwrap().clone();
    let list: Vec<Value> = rules.iter().map(|r| json!({
        "id": r.id, "county": r.county, "threshold": r.threshold,
        "created_at": r.created_at, "state": rule_state(r, &counties),
    })).collect();
    Json(json!({
        "rules": list,
        "data_status": data.status,
        "note_zh": "訂閱規則 demo：僅在本機比對縣市最高 AQI 是否達門檻，不實際推播；無資料時狀態為無法判讀。實際推播範例見 telegram/",
        "note_en": "Subscription-rule demo: local threshold check against county max AQI only, no real push; no data means unknown. See telegram/ for a push example.",
    }))
}

async fn api_rules_add(
    State(state): State<Arc<AppState>>,
    Json(input): Json<RuleInput>,
) -> Response {
    let county = input.county.trim().to_string();
    if county.is_empty() || county.chars().count() > 20 || !(1..=500).contains(&input.threshold) {
        return (StatusCode::BAD_REQUEST, Json(json!({
            "error": "county required (<=20 chars); threshold must be 1..=500",
        }))).into_response();
    }
    let rule = Rule {
        id: format!("{}-{}", now_epoch(), county),
        county,
        threshold: input.threshold,
        created_at: now_epoch(),
    };
    {
        let mut rules = state.rules.lock().unwrap();
        rules.push(rule.clone());
        if rules.len() > 100 {
            let excess = rules.len() - 100;
            rules.drain(..excess);
        }
        save_json("subscriptions.json", &*rules);
    }
    Json(json!({ "added": rule })).into_response()
}

#[derive(Deserialize)]
struct RuleDelete {
    id: String,
}

async fn api_rules_delete(
    State(state): State<Arc<AppState>>,
    Json(input): Json<RuleDelete>,
) -> Json<Value> {
    let mut rules = state.rules.lock().unwrap();
    let before = rules.len();
    rules.retain(|r| r.id != input.id);
    let removed = before - rules.len();
    save_json("subscriptions.json", &*rules);
    Json(json!({ "removed": removed }))
}

async fn healthz() -> Json<Value> {
    Json(json!({ "status": "ok", "service": "taiwan-air-quality", "version": env!("CARGO_PKG_VERSION") }))
}

async fn index() -> Html<&'static str> { Html(INDEX) }


// ---- Batch B flagship rollout: local AI gate + evidence + PMTiles info ----
fn ai_gate_b() -> &'static std::sync::atomic::AtomicBool {
    static GATE: std::sync::OnceLock<std::sync::atomic::AtomicBool> = std::sync::OnceLock::new();
    GATE.get_or_init(|| std::sync::atomic::AtomicBool::new(
        std::env::var("AI_ENABLED").map(|v| v.trim() != "0").unwrap_or(true)))
}
fn ai_enabled_b() -> bool { ai_gate_b().load(std::sync::atomic::Ordering::Relaxed) }
async fn ai_status_h() -> axum::Json<serde_json::Value> {
    axum::Json(ai_feature::status(ai_enabled_b(), "127.0.0.1:11434"))
}
async fn ai_start_h() -> axum::Json<serde_json::Value> {
    ai_gate_b().store(true, std::sync::atomic::Ordering::Relaxed);
    axum::Json(ai_feature::status(ai_enabled_b(), "127.0.0.1:11434"))
}
async fn ai_stop_h() -> axum::Json<serde_json::Value> {
    ai_gate_b().store(false, std::sync::atomic::Ordering::Relaxed);
    axum::Json(ai_feature::status(false, "127.0.0.1:11434"))
}
async fn ai_task_h(axum::Json(req): axum::Json<serde_json::Value>) -> axum::Json<serde_json::Value> {
    let enabled = ai_enabled_b();
    axum::Json(tokio::task::spawn_blocking(move || {
        ai_feature::run_task(enabled, &req, "air quality AQI; no MOENV key means cannot_judge, never good", "127.0.0.1:11434")
    }).await.unwrap_or_else(|_| serde_json::json!({"status":"cannot_judge","cannot_judge":true,"reason":"task_panicked"})))
}
async fn evidence_h() -> axum::Json<serde_json::Value> {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs()).unwrap_or(0);
    axum::Json(serde_json::json!({
        "service": "taiwan-air-quality",
        "evidence_status": "partial",
        "provenance_zh": "資料來源清單見 README.md 與 docs/API.md；本服務未儲存逐筆來源紀錄，未記錄者為 cannot_judge，不代表安全/正常/合格",
        "provenance_en": "Sources are listed in README.md and docs/API.md; per-record provenance is not stored by this service and unrecorded provenance is cannot_judge, never safe",
        "per_record_provenance": "cannot_judge",
        "ai_status_endpoint": "/api/ai/status",
        "generated_at_unix": now
    }))
}

async fn pmtiles_info_h() -> axum::Json<serde_json::Value> {
    axum::Json(serde_json::json!({
        "service": "taiwan-air-quality", "status": "cannot_judge", "judgeable": false,
        "format": "PMTiles v3 (MVT, uncompressed)",
        "reason_zh": "PMTiles v3 writer 已納入 src/pmtiles.rs（含單元測試），但本批尚未將本服務 collection 接上封存產生；回 cannot_judge，絕不回空檔或臆測幾何",
        "reason_en": "PMTiles v3 writer is included (src/pmtiles.rs, unit-tested) but no collection of this service is wired to archive generation in this batch; cannot_judge, never an empty or guessed archive",
        "existing_geo_endpoints": [],
        "max_zoom_range": [0, 14],
        "languages": ["zh-TW", "en", "ja", "ko", "fr", "de"],
        "i18n_note": "Homepage main copy only in six languages; untranslated content remains zh-TW/en (partial, labelled in UI)"
    }))
}

#[tokio::main]
async fn main() {
    let history: Vec<Snapshot> = load_json("history.json");
    let rules: Vec<Rule> = load_json("subscriptions.json");
    let state = Arc::new(AppState {
        cache: Mutex::new(None),
        uv_cache: Mutex::new(None),
        history: Mutex::new(history),
        rules: Mutex::new(rules),
        last_activity: Mutex::new(Instant::now()),
    });
    let activity_state = state.clone();
    let app = Router::new()
        .route("/", get(index))
        .route("/api/ai/status", axum::routing::get(ai_status_h))
        .route("/api/ai/start", axum::routing::post(ai_start_h))
        .route("/api/ai/stop", axum::routing::post(ai_stop_h))
        .route("/api/ai/task", axum::routing::post(ai_task_h))
        .route("/api/evidence", axum::routing::get(evidence_h))
        .route("/api/pmtiles", axum::routing::get(pmtiles_info_h))
        .route("/healthz", get(healthz))
        .route("/api/aqi", get(api_aqi))
        .route("/api/refresh", post(api_refresh))
        .route("/api/counties", get(api_counties))
        .route("/api/grades", get(api_grades))
        .route("/api/history", get(api_history))
        .route("/api/timeseries", get(api_timeseries))
        .route("/api/timeseries.csv", get(api_timeseries_csv))
        .route("/api/indicators", get(api_indicators))
        .route("/api/uv", get(api_uv))
        .route("/api/subscriptions", get(api_rules).post(api_rules_add))
        .route("/api/subscriptions/delete", post(api_rules_delete))
        .route("/api/export.csv", get(api_export_csv))
        .layer(axum::middleware::from_fn(move |req: axum::extract::Request, next: axum::middleware::Next| {
            let st = activity_state.clone();
            async move {
                *st.last_activity.lock().unwrap() = Instant::now();
                next.run(req).await
            }
        }))
        .with_state(state.clone());

    // systemd socket activation (fd 3) or direct bind 127.0.0.1:8928
    let addr = service_core::bind_from_env(8928);
    let listener = match service_core::runtime::make_listener(&addr).await {
        Ok(v) => v,
        Err(e) => { eprintln!("error: cannot bind {addr}: {e} (address already in use or invalid; set PORT or BIND_ADDR to a free address)"); std::process::exit(1); }
    };
    eprintln!("taiwan-air-quality listening on {:?}", listener.local_addr());

    let idle_secs: u64 = std::env::var("IDLE_TIMEOUT_SECS").ok()
        .and_then(|s| s.parse().ok()).unwrap_or(600);
    if idle_secs > 0 {
        let st = state.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(10)).await;
                if st.last_activity.lock().unwrap().elapsed() > Duration::from_secs(idle_secs) {
                    eprintln!("idle {idle_secs}s, exiting for socket activation");
                    std::process::exit(0);
                }
            }
        });
    }
    if let Err(e) = axum::serve(listener, app).await { eprintln!("error: server failed: {e}"); std::process::exit(1); }
    let _ = grade_color("unknown");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grade_boundaries_official() {
        assert_eq!(grade_of(Some(0)), "good");
        assert_eq!(grade_of(Some(50)), "good");
        assert_eq!(grade_of(Some(51)), "moderate");
        assert_eq!(grade_of(Some(100)), "moderate");
        assert_eq!(grade_of(Some(101)), "usg");
        assert_eq!(grade_of(Some(150)), "usg");
        assert_eq!(grade_of(Some(151)), "unhealthy");
        assert_eq!(grade_of(Some(200)), "unhealthy");
        assert_eq!(grade_of(Some(201)), "very_unhealthy");
        assert_eq!(grade_of(Some(300)), "very_unhealthy");
        assert_eq!(grade_of(Some(301)), "hazardous");
        assert_eq!(grade_of(Some(500)), "hazardous");
    }

    #[test]
    fn grade_unknown_never_good() {
        assert_eq!(grade_of(None), "unknown");
        assert_eq!(grade_of(Some(-1)), "unknown");
    }

    #[test]
    fn parse_records_and_array_shapes() {
        let v = json!({"records": [{
            "siteid": "1", "sitename": "Test", "county": "Taoyuan",
            "aqi": "42", "pollutant": "", "status": "good",
            "pm2.5": "12", "pm10": "20", "latitude": "24.99", "longitude": "121.30",
            "publishtime": "2026/12/26 14:00"
        }, {
            "siteid": "2", "sitename": "NoData", "county": "Taoyuan",
            "aqi": "", "publishtime": "2026/12/26 14:00"
        }]});
        let st = parse_stations(&v);
        assert_eq!(st.len(), 2);
        assert_eq!(st[0].aqi, Some(42));
        assert_eq!(st[0].grade, "good");
        assert_eq!(st[0].pm25, Some(12.0));
        assert_eq!(st[1].aqi, None);
        assert_eq!(st[1].grade, "unknown");
        let arr = json!([{"sitename": "A", "county": "Taipei", "aqi": 160}]);
        assert_eq!(parse_stations(&arr)[0].grade, "unhealthy");
        assert!(parse_stations(&json!({"nope": 1})).is_empty());
    }

    #[test]
    fn county_summary_worst_first_unknown_last() {
        let mk = |county: &str, name: &str, aqi: Option<i64>| Station {
            county: county.into(), site_name: name.into(), aqi,
            grade: grade_of(aqi).into(), ..Default::default()
        };
        let stations = vec![
            mk("A", "a1", Some(40)), mk("A", "a2", Some(80)),
            mk("B", "b1", Some(160)),
            mk("C", "c1", None),
        ];
        let cs = summarize_counties(&stations);
        assert_eq!(cs[0].county, "B");
        assert_eq!(cs[0].grade, "unhealthy");
        assert_eq!(cs[1].county, "A");
        assert_eq!(cs[1].avg_aqi, Some(60.0));
        assert_eq!(cs[1].worst_station.as_deref(), Some("a2"));
        assert_eq!(cs[2].county, "C");
        assert_eq!(cs[2].grade, "unknown");
        assert_eq!(cs[2].max_aqi, None);
    }

    #[test]
    fn rule_unknown_without_data() {
        let rule = Rule { id: "1".into(), county: "Taoyuan".into(), threshold: 100, created_at: 0 };
        assert_eq!(rule_state(&rule, &[]), "unknown");
        let cs = vec![CountySummary {
            county: "Taoyuan".into(), max_aqi: None, grade: "unknown".into(),
            ..Default::default()
        }];
        assert_eq!(rule_state(&rule, &cs), "unknown");
        let cs2 = vec![CountySummary {
            county: "Taoyuan".into(), max_aqi: Some(120), grade: "usg".into(),
            ..Default::default()
        }];
        assert_eq!(rule_state(&rule, &cs2), "triggered");
        let cs3 = vec![CountySummary {
            county: "Taoyuan".into(), max_aqi: Some(60), grade: "moderate".into(),
            ..Default::default()
        }];
        assert_eq!(rule_state(&rule, &cs3), "not_triggered");
    }

    #[test]
    fn collect_uv_nested() {
        let v = json!({"records": {"location": [
            {"StationName": "A", "UVIndex": "5"},
            {"StationName": "B", "UVIndex": 8.5},
            {"StationName": "C", "UVIndex": "-1"}
        ]}});
        let mut out = Vec::new();
        collect_uv(&v, &mut out);
        assert_eq!(out, vec![5.0, 8.5]);
    }


    #[test]
    fn timeseries_from_snapshots_and_cannot_judge_empty() {
        let snap = |t: i64, avg: f64, max: i64| Snapshot {
            fetched_at: t, publish_time: format!("t{t}"), station_count: 2,
            counties: vec![CountySummary { county: "Taoyuan".into(), stations: 2,
                stations_with_aqi: 2, avg_aqi: Some(avg), max_aqi: Some(max),
                worst_station: Some("a".into()), grade: grade_of(Some(max)).into() }],
        };
        let hist = vec![snap(100, 40.0, 60), snap(200, 80.0, 120)];
        let pts = series_points(&hist, "county_avg_aqi:Taoyuan");
        assert_eq!(pts.len(), 2);
        assert_eq!(pts[1]["value"], 80.0);
        assert_eq!(series_points(&hist, "national_max_aqi")[1]["value"], 120.0);
        assert!(series_defs(&hist).iter().any(|d| d.0 == "county_max_aqi:Taoyuan"));
        // No snapshots: catalog still lists national series, all empty.
        let defs = series_defs(&[]);
        assert_eq!(defs.len(), 4);
        assert!(defs.iter().all(|d| series_points(&[], &d.0).is_empty()));
        assert!(series_points(&hist, "county_avg_aqi:Nowhere").is_empty());
    }

    #[test]
    fn indicators_cannot_judge_without_data_known_with_data() {
        let empty = AqiData { status: "no_key".into(), ..Default::default() };
        let v = build_indicators(&empty, &[], 1000);
        assert_eq!(v["judgement"], "cannot_judge");
        let inds = v["indicators"].as_array().unwrap();
        assert!(inds.iter().filter(|i| i["id"] != "history_snapshots")
            .all(|i| i["judgement"] == "cannot_judge" && i["value"].is_null()));
        let mk = |name: &str, aqi: Option<i64>| Station {
            site_name: name.into(), county: "Taoyuan".into(), aqi,
            grade: grade_of(aqi).into(), pm25: Some(10.0), ..Default::default()
        };
        let data = AqiData { status: "ok".into(), fetched_at: Some(900),
            publish_time: Some("2026/12/27 19:00".into()),
            stations: vec![mk("a", Some(40)), mk("b", Some(160)), mk("c", None)],
            ..Default::default() };
        let v = build_indicators(&data, &[], 1000);
        assert_eq!(v["judgement"], "known");
        let get = |id: &str| v["indicators"].as_array().unwrap().iter()
            .find(|i| i["id"] == id).unwrap().clone();
        assert_eq!(get("national_avg_aqi")["value"], 100.0);
        assert_eq!(get("national_max_aqi")["value"], 160.0);
        assert_eq!(get("grade_distribution")["distribution"]["good"], 1);
        assert_eq!(get("grade_distribution")["distribution"]["unknown"], 1);
        assert_eq!(get("data_age_secs")["value"], 100.0);
    }

    #[test]
    fn csv_escape_quotes() {
        assert_eq!(csv_escape("a,b"), "\"a,b\"");
        assert_eq!(csv_escape("plain"), "plain");
    }
}
