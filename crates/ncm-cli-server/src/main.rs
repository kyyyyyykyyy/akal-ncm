mod routes;

use anyhow::Result;
use ncm_bandit_router::AdaptiveBanditPolicy;
use ncm_concept_graph::ConceptGraphEngine;
use ncm_core_types::ConceptTensorBatch;
use ncm_kaggle_stream::{KaggleAuth, KaggleStreamClient};
use ncm_neural_engine::NextConceptNeuralEngine;
use routes::{AppState, MetricPoint};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::sleep;

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let auth = KaggleAuth::from_env()?;
    let dataset_curriculum = vec![
        ("uciml", "student-alcohol-consumption"),
        ("spscientist", "students-performance-in-exams"),
        ("aljarah", "xAPI-Edu-Data"),
        ("thedevastator", "higher-education-predictors-of-student-retention"),
    ];

    let batch_size = 512;
    let client = KaggleStreamClient::new(auth, batch_size)?;
    let (tx, mut rx) = mpsc::channel::<ConceptTensorBatch>(8);

    let max_cycles = 2usize;
    let producer = tokio::spawn(async move {
        for cycle in 1..=max_cycles {
            println!("=== Siklus Training Kurikulum #{}/{} ===", cycle, max_cycles);
            for (owner, slug) in &dataset_curriculum {
                match client
                    .stream_dataset_to_batches(owner, slug, tx.clone())
                    .await
                {
                    Ok(batches) => {
                        println!("Stream {}/{} selesai ({} batch)", owner, slug, batches);
                    }
                    Err(err) => {
                        eprintln!("Gagal menarik {}/{}: {}", owner, slug, err);
                    }
                }
                sleep(Duration::from_millis(500)).await;
            }
        }
    });

    let mut concept_graph = ConceptGraphEngine::new();
    let mut neural_engine = NextConceptNeuralEngine::new(4096, 32, 0.008);
    let bandit_policy = AdaptiveBanditPolicy::new(0.75);

    let mut replay_pool: Vec<ConceptTensorBatch> = Vec::new();
    while let Some(batch) = rx.recv().await {
        replay_pool.push(batch);
    }
    producer.await?;

    let pool_len = replay_pool.len();
    for i in 0..pool_len {
        let swap_idx = (i * 7 + 3) % pool_len;
        replay_pool.swap(i, swap_idx);
    }

    let mut total_rows = 0usize;
    let mut step = 0usize;
    let mut prev_concept: Option<u32> = None;
    let mut history: Vec<MetricPoint> = Vec::new();
    let mut ema_loss = 0.65f32;
    let mut ema_acc = 55.0f32;

    for batch in replay_pool {
        for row in 0..batch.row_count {
            let base = row * batch.feature_dim;
            let curr_concept = batch.data[base] as u32;
            let is_correct = batch.data[base + 1];

            if let Some(prev) = prev_concept {
                concept_graph.observe_transition(prev, curr_concept, is_correct);
            }
            prev_concept = Some(curr_concept);
        }

        let neighbor_weights: Vec<f32> = if let Some(c) = prev_concept {
            concept_graph
                .get_neighbor_candidates(c)
                .into_iter()
                .map(|(_, w)| w)
                .collect()
        } else {
            vec![]
        };

        let (raw_loss, raw_acc) = neural_engine.train_on_batch(&batch, &neighbor_weights);
        ema_loss = (ema_loss * 0.85) + (raw_loss * 0.15);
        ema_acc = (ema_acc * 0.85) + (raw_acc * 0.15);

        total_rows += batch.row_count;
        step += 1;
        let (nodes, edges) = concept_graph.stats();

        history.push(MetricPoint {
            step,
            total_rows,
            loss: ema_loss,
            accuracy: ema_acc,
            graph_nodes: nodes,
            graph_edges: edges,
        });
    }

    let checkpoint_path = "checkpoints/akal_ncm_v1.bin";
    let saved_bytes = neural_engine.save_checkpoint(checkpoint_path)?;
    println!(
        "Training selesai ({} baris) | Checkpoint: {} ({} KB)",
        total_rows,
        checkpoint_path,
        saved_bytes / 1024
    );

    let initial_rec = bandit_policy.select_next_concept(101, 101, &[]);
    let shared_state = Arc::new(Mutex::new(AppState {
        neural_engine,
        concept_graph,
        bandit_policy,
        history,
        latest_recommendation: initial_rec,
    }));

    routes::start_dashboard_server("127.0.0.1:8080", shared_state).await?;
    Ok(())
}
