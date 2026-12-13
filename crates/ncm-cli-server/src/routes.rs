use anyhow::Result;
use ncm_bandit_router::AdaptiveBanditPolicy;
use ncm_concept_graph::ConceptGraphEngine;
use ncm_core_types::NextConceptRecommendation;
use ncm_neural_engine::NextConceptNeuralEngine;
use serde::{Deserialize, Serialize};
use std::fs;
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

#[derive(Serialize, Clone)]
pub struct MetricPoint {
    pub step: usize,
    pub total_rows: usize,
    pub loss: f32,
    pub accuracy: f32,
    pub graph_nodes: usize,
    pub graph_edges: usize,
}

#[derive(Serialize)]
pub struct DashboardPayload {
    pub history: Vec<MetricPoint>,
    pub hawkes_base_decay: f32,
    pub hawkes_difficulty_sens: f32,
    pub latest_recommendation: NextConceptRecommendation,
}

#[derive(Deserialize)]
struct InteractRequest {
    user_id: u64,
    concept_id: u32,
    is_correct: f32,
    elapsed_seconds: f32,
    difficulty: f32,
}

#[derive(Serialize)]
struct InteractResponse {
    current_mastery: f32,
    current_retention: f32,
    recommendation: NextConceptRecommendation,
}

pub struct AppState {
    pub neural_engine: NextConceptNeuralEngine,
    pub concept_graph: ConceptGraphEngine,
    pub bandit_policy: AdaptiveBanditPolicy,
    pub history: Vec<MetricPoint>,
    pub latest_recommendation: NextConceptRecommendation,
}

pub async fn start_dashboard_server(addr: &str, state: Arc<Mutex<AppState>>) -> Result<()> {
    let listener = TcpListener::bind(addr).await?;
    println!("\n=======================================================");
    println!("AKAL-NCM Siap Digunakan di: http://{}", addr);
    println!("Buka URL tersebut di browser untuk Belajar & Cek Grafik.");
    println!("=======================================================");

    loop {
        let (mut socket, _) = listener.accept().await?;
        let shared_state = Arc::clone(&state);

        tokio::spawn(async move {
            let mut buf = [0u8; 4096];
            let n = match socket.read(&mut buf).await {
                Ok(n) if n > 0 => n,
                _ => return,
            };

            let request = String::from_utf8_lossy(&buf[..n]);
            let first_line = request.lines().next().unwrap_or("");
            let mut parts = first_line.split_whitespace();
            let method = parts.next().unwrap_or("GET");
            let path = parts.next().unwrap_or("/");

            let (content_type, body) = match (method, path) {
                ("GET", "/style.css") => (
                    "text/css; charset=utf-8",
                    fs::read_to_string("web-client/style.css").unwrap_or_default(),
                ),
                ("GET", "/app.js") => (
                    "application/javascript; charset=utf-8",
                    fs::read_to_string("web-client/app.js").unwrap_or_default(),
                ),
                ("GET", "/api/concepts") => (
                    "application/json; charset=utf-8",
                    fs::read_to_string("configs/concepts.json")
                        .unwrap_or_else(|_| "{\"concepts\":[]}".to_string()),
                ),
                ("GET", "/api/metrics") => {
                    let st = shared_state.lock().unwrap();
                    let payload = DashboardPayload {
                        history: st.history.clone(),
                        hawkes_base_decay: st.neural_engine.hawkes.base_decay,
                        hawkes_difficulty_sens: st.neural_engine.hawkes.difficulty_sensitivity,
                        latest_recommendation: st.latest_recommendation.clone(),
                    };
                    (
                        "application/json; charset=utf-8",
                        serde_json::to_string(&payload).unwrap_or_else(|_| "{}".to_string()),
                    )
                }
                ("POST", "/api/interact") => {
                    let raw_body = request.split("\r\n\r\n").nth(1).unwrap_or("{}");
                    let req_data: InteractRequest =
                        serde_json::from_str(raw_body).unwrap_or(InteractRequest {
                            user_id: 101,
                            concept_id: 101,
                            is_correct: 1.0,
                            elapsed_seconds: 60.0,
                            difficulty: 0.3,
                        });

                    let mut st = shared_state.lock().unwrap();
                    let all_concepts = [101u32, 102, 103, 201, 202, 203, 301, 302];

                    let (curr_mastery, curr_retention) = st.neural_engine.predict_mastery(
                        req_data.concept_id,
                        req_data.elapsed_seconds,
                        req_data.difficulty,
                        &[],
                    );

                    let adjusted_mastery = if req_data.is_correct >= 0.5 {
                        (curr_mastery * 0.6 + 0.4).clamp(0.1, 0.99)
                    } else {
                        (curr_mastery * 0.4).clamp(0.05, 0.6)
                    };

                    let mut candidates = Vec::new();
                    for &cid in &all_concepts {
                        if cid == req_data.concept_id && req_data.is_correct >= 0.5 {
                            continue;
                        }
                        let diff = match cid {
                            101 | 201 => 0.25,
                            102 | 301 | 302 => 0.35,
                            202 => 0.45,
                            103 => 0.55,
                            _ => 0.65,
                        };
                        let (m, r) = st.neural_engine.predict_mastery(
                            cid,
                            req_data.elapsed_seconds,
                            diff,
                            &[],
                        );
                        let effective_m = if req_data.is_correct < 0.5 && cid == req_data.concept_id {
                            adjusted_mastery
                        } else {
                            m
                        };
                        candidates.push((cid, effective_m, r));
                    }

                    let mut rec = st.bandit_policy.select_next_concept(
                        req_data.user_id,
                        req_data.concept_id,
                        &candidates,
                    );

                    if req_data.is_correct < 0.5 {
                        rec.recommended_concept_id = req_data.concept_id;
                        rec.predicted_mastery = adjusted_mastery;
                        rec.reason = "Jawaban belum tepat: NCM mengulang konsep ini dengan pendekatan bertahap sebelum lanjut.".to_string();
                    }

                    st.concept_graph.observe_transition(
                        req_data.concept_id,
                        rec.recommended_concept_id,
                        req_data.is_correct,
                    );
                    st.latest_recommendation = rec.clone();

                    let resp = InteractResponse {
                        current_mastery: adjusted_mastery,
                        current_retention: curr_retention,
                        recommendation: rec,
                    };
                    (
                        "application/json; charset=utf-8",
                        serde_json::to_string(&resp).unwrap_or_else(|_| "{}".to_string()),
                    )
                }
                _ => (
                    "text/html; charset=utf-8",
                    fs::read_to_string("web-client/index.html")
                        .unwrap_or_else(|_| "<h1>index.html tidak ditemukan</h1>".to_string()),
                ),
            };

            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                content_type,
                body.len(),
                body
            );
            let _ = socket.write_all(response.as_bytes()).await;
        });
    }
}
