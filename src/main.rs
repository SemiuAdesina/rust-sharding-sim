// src/main.rs
mod models;
mod traditional;
mod sharded;

use models::Transaction;
use std::time::Instant;

fn main() {
    let mut tx_pool = Vec::new();

    // 1. Generate Transactions (Mixed Intra-shard and Cross-shard)
    for i in 0..100 {
        let sender = if i % 2 == 0 { "Alice" } else { "Bob" }; // Shard 1 & 2
        let receiver = "Charlie"; // Shard 3 (C = 67 % 4 = 3)
        let amount = 10;
        
        // Sign the transaction
        let sig = Transaction::sign(sender, receiver, amount);

        tx_pool.push(Transaction {
            sender: sender.to_string(),
            receiver: receiver.to_string(),
            amount,
            signature: sig,
        });
    }

    println!("Generated {} transactions.", tx_pool.len());

    // --- RUN TRADITIONAL ---
    let start_trad = Instant::now();
    traditional::process(tx_pool.clone());
    let duration_trad = start_trad.elapsed();

    // --- RUN SHARDED ---
    let start_shard = Instant::now();
    sharded::process(tx_pool);
    let duration_shard = start_shard.elapsed();

    // --- RESULTS ---
    println!("\n==================================");
    println!("BENCHMARK RESULTS");
    println!("Traditional Time: {:?}", duration_trad);
    println!("Sharded Time:     {:?}", duration_shard);
    println!("==================================");
}