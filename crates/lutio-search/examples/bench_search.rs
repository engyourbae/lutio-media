use lutio_search::SearchEngine;
use lutio_services::ProviderRegistry;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Executable benchmark measuring registry lazy-init and suggestion latency.
/// Run with: cargo run -p lutio-search --release --example bench_search
fn main() {
    let init_start = Instant::now();
    let Ok(registry) = ProviderRegistry::from_env(true) else {
        eprintln!("Failed initializing provider registry");
        return;
    };
    let init_elapsed = init_start.elapsed();

    let _engine = SearchEngine::new(Arc::new(registry), 3, Duration::from_secs(8), 120, 60_000);
    let history: Vec<String> = (0..100)
        .map(|i| format!("sample media query {i}"))
        .collect();

    let sug_start = Instant::now();
    for _ in 0..1000 {
        let _ = SearchEngine::build_suggestions("media", &history, 8);
    }
    let sug_elapsed = sug_start.elapsed();

    println!(
        "lutio-search bench | registry_lazy_init_us={:.1} | 1000x_suggestions_ms={:.2}",
        init_elapsed.as_secs_f64() * 1_000_000.0,
        sug_elapsed.as_secs_f64() * 1000.0
    );
}
