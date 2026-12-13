use crate::auth::KaggleAuth;
use anyhow::{anyhow, Context, Result};
use csv::{ReaderBuilder, StringRecord};
use futures_util::StreamExt;
use ncm_core_types::{ConceptEvent, ConceptTensorBatch};
use reqwest::Client;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::io::{Cursor, Read};
use tokio::sync::mpsc::Sender;
use zip::ZipArchive;

pub struct KaggleStreamClient {
    http: Client,
    auth: KaggleAuth,
    batch_size: usize,
}

impl KaggleStreamClient {
    pub fn new(auth: KaggleAuth, batch_size: usize) -> Result<Self> {
        let http = Client::builder()
            .user_agent("akal-ncm-rust-streamer/0.1")
            .build()
            .context("Gagal membuat HTTP client")?;

        Ok(Self {
            http,
            auth,
            batch_size,
        })
    }

    pub async fn stream_dataset_to_batches(
        &self,
        owner: &str,
        dataset_slug: &str,
        tx: Sender<ConceptTensorBatch>,
    ) -> Result<usize> {
        let url = format!(
            "https://www.kaggle.com/api/v1/datasets/download/{}/{}",
            owner, dataset_slug
        );

        let response = self
            .http
            .get(&url)
            .bearer_auth(&self.auth.bearer_token)
            .send()
            .await
            .context("Gagal menghubungi Kaggle API")?;

        if !response.status().is_success() {
            return Err(anyhow!(
                "Kaggle API menolak permintaan ({}/{}): status {}",
                owner,
                dataset_slug,
                response.status()
            ));
        }

        let mut raw_buffer: Vec<u8> = Vec::new();
        let mut byte_stream = response.bytes_stream();

        while let Some(chunk_result) = byte_stream.next().await {
            let chunk = chunk_result.context("Gagal membaca potongan stream dari jaringan")?;
            if raw_buffer.len() + chunk.len() > self.auth.max_ram_buffer_bytes {
                break;
            }
            raw_buffer.extend_from_slice(&chunk);
        }

        let csv_bytes = self.extract_first_csv_in_memory(raw_buffer)?;
        let total_batches = self.parse_and_dispatch(csv_bytes, tx).await?;

        Ok(total_batches)
    }

    fn extract_first_csv_in_memory(&self, buffer: Vec<u8>) -> Result<Vec<u8>> {
        if buffer.len() >= 4 && &buffer[0..4] == b"PK\x03\x04" {
            let cursor = Cursor::new(buffer);
            let mut archive =
                ZipArchive::new(cursor).context("Gagal membuka arsip ZIP di dalam memori")?;

            for i in 0..archive.len() {
                let mut file = archive.by_index(i)?;
                if file.name().ends_with(".csv") {
                    let mut extracted = Vec::with_capacity(file.size() as usize);
                    file.read_to_end(&mut extracted)?;
                    return Ok(extracted);
                }
            }
            Err(anyhow!("Tidak ditemukan file .csv di dalam arsip Kaggle"))
        } else {
            Ok(buffer)
        }
    }

    async fn parse_and_dispatch(
        &self,
        csv_bytes: Vec<u8>,
        tx: Sender<ConceptTensorBatch>,
    ) -> Result<usize> {
        let cursor = Cursor::new(csv_bytes);
        let mut reader = ReaderBuilder::new()
            .has_headers(true)
            .flexible(true)
            .from_reader(cursor);

        let mut event_buffer: Vec<ConceptEvent> = Vec::with_capacity(self.batch_size);
        let mut batch_index: usize = 0;

        for (row_idx, record_result) in reader.records().enumerate() {
            if let Ok(record) = record_result {
                let event = self.map_record_to_concept(row_idx as u64, &record);
                event_buffer.push(event);

                if event_buffer.len() >= self.batch_size {
                    let tensor_batch = ConceptTensorBatch::from_events(batch_index, &event_buffer);
                    event_buffer.clear();
                    batch_index += 1;

                    if tx.send(tensor_batch).await.is_err() {
                        break;
                    }
                }
            }
        }

        if !event_buffer.is_empty() {
            let tensor_batch = ConceptTensorBatch::from_events(batch_index, &event_buffer);
            event_buffer.clear();
            batch_index += 1;
            let _ = tx.send(tensor_batch).await;
        }

        Ok(batch_index)
    }

    fn map_record_to_concept(&self, row_id: u64, record: &StringRecord) -> ConceptEvent {
        let concept_pool = [101u32, 102, 103, 104, 201, 202, 203, 301, 302];
        let raw_sig = format!(
            "{}_{}",
            record.get(0).unwrap_or(""),
            record.get(1).unwrap_or("")
        );
        let hash_val = self.hash_string(&raw_sig);
        let concept_id = concept_pool[(hash_val as usize) % concept_pool.len()];

        let mut numeric_sum = 0.0f32;
        let mut numeric_count = 0.0f32;
        for field in record.iter() {
            let clean = field.trim().trim_matches('"');
            if let Ok(val) = clean.parse::<f32>() {
                numeric_sum += val;
                numeric_count += 1.0;
            }
        }

        let is_correct = if numeric_count > 0.0 {
            let avg = numeric_sum / numeric_count;
            if avg >= 12.0 || (avg > 0.5 && avg < 1.5) {
                1.0
            } else {
                0.0
            }
        } else if (hash_val % 3) == 0 {
            0.0
        } else {
            1.0
        };

        let elapsed_seconds = ((hash_val % 48) as f32 + 1.0) * 1800.0;
        let difficulty_level = match concept_id {
            101 | 201 => 0.25,
            102 | 301 | 302 => 0.35,
            202 => 0.45,
            103 => 0.55,
            203 => 0.65,
            _ => 0.85,
        };

        ConceptEvent {
            user_id: (row_id % 500) + 1,
            concept_id,
            is_correct,
            elapsed_seconds,
            difficulty_level,
        }
    }

    fn hash_string(&self, raw_label: &str) -> u64 {
        let mut hasher = DefaultHasher::new();
        raw_label.hash(&mut hasher);
        hasher.finish()
    }
}
