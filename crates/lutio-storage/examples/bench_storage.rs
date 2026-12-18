use lutio_core::{ContentType, LutioResult, ProviderId, SavedItem};
use lutio_storage::{now_ms, Storage};
use std::time::Instant;

/// Executable benchmark measuring real SQLite write/read latency on the host machine.
/// Run with: cargo run -p lutio-storage --release --example bench_storage
#[tokio::main]
async fn main() -> LutioResult<()> {
    let storage = Storage::open_in_memory().await?;
    let iterations = 250usize;

    let write_start = Instant::now();
    for i in 0..iterations {
        let item = SavedItem {
            id: format!("bench-{i}"),
            provider: ProviderId::YouTube,
            content_type: ContentType::Video,
            title: format!("Benchmark Item {i}"),
            creator: "Bench".to_string(),
            creator_url: None,
            thumbnail_url: None,
            external_url: format!("https://www.youtube.com/watch?v=bench-{i}"),
            embed_url: None,
            attribution: "YouTube".to_string(),
            saved_at_ms: now_ms(),
        };
        storage.save_favorite(&item).await?;
    }
    let write_elapsed = write_start.elapsed();

    let read_start = Instant::now();
    let rows = storage.list_favorites(None).await?;
    let read_elapsed = read_start.elapsed();

    println!(
        "lutio-storage bench | inserts={iterations} total_ms={:.2} avg_us={:.1} | list_rows={} list_ms={:.2}",
        write_elapsed.as_secs_f64() * 1000.0,
        (write_elapsed.as_secs_f64() * 1_000_000.0) / iterations as f64,
        rows.len(),
        read_elapsed.as_secs_f64() * 1000.0
    );
    Ok(())
}
