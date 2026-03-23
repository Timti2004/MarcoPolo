mod crawler;
mod index;
mod search;

use std::time::Instant;

fn main() {
    let root_dir = "/"; // Change to "C:\\" if testing on Windows
    let search_query = "test"; // Hardcoded test query

    println!("Initializing Fast Search Engine...");
    let mut arena = index::PathArena::new();

    // Create a bounded channel to prevent the crawler from using infinite RAM 
    // if it crawls faster than the indexer can insert.
    let (tx, rx) = crossbeam_channel::bounded(100_000);

    let crawl_start = Instant::now();

    // Spawn the crawler on a background thread
    let crawler_handle = std::thread::spawn(move || {
        println!("Crawler started indexing at: {}", root_dir);
        crawler::crawl_directory(root_dir, tx);
    });

    // Main thread consumes paths and builds the index
    let mut count = 0;
    while let Ok(path_bytes) = rx.recv() {
        arena.insert(&path_bytes);
        count += 1;
        
        if count % 100_000 == 0 {
            println!("Indexed {} files...", count);
        }
    }

    // Wait for crawler to fully finish
    let _ = crawler_handle.join();
    
    println!(
        "Indexing complete! Indexed {} files in {:.2?}. Arena size: {:.2} MB",
        count,
        crawl_start.elapsed(),
        arena.arena.len() as f64 / 1024.0 / 1024.0
    );

    // --- Search Phase ---
    println!("\nSearching for '{}'...", search_query);
    let search_start = Instant::now();
    
    let results = search::search(&arena, search_query);
    let search_duration = search_start.elapsed();

    println!("Found {} results in {:.2?}", results.len(), search_duration);
    
    // Print top 10 results
    for (i, res) in results.iter().take(10).enumerate() {
        println!("  {}. {}", i + 1, res);
    }
}