// src/sharded.rs
use crate::models::{Transaction, Receipt};
use std::collections::HashMap;
use std::thread;
use std::time::Duration;
use std::sync::{Arc, Mutex};

const NUM_SHARDS: usize = 4;

// Helper to determine which shard an address belongs to
fn get_shard_id(address: &str) -> usize {
    let first_char = address.chars().next().unwrap_or('?');
    (first_char as usize) % NUM_SHARDS
}

pub fn process(transactions: Vec<Transaction>) {
    println!("\n--- Starting SHARDED Processing (With Cross-Shard Comms) ---");

    // We use Arc<Mutex> to simulate the global network state accessible by shards
    // In a real blockchain, this would be separate nodes communicating over P2P.
    let global_state: Vec<Arc<Mutex<HashMap<String, u64>>>> = (0..NUM_SHARDS)
        .map(|_| Arc::new(Mutex::new(HashMap::new())))
        .collect();

    // Initialize State (Alice is in Shard 1, Bob in Shard 2)
    global_state[1].lock().unwrap().insert("Alice".to_string(), 1000);
    global_state[2].lock().unwrap().insert("Bob".to_string(), 1000);

    // --- STEP 1: SORT TRANSACTIONS ---
    let mut shard_queues: Vec<Vec<Transaction>> = vec![Vec::new(); NUM_SHARDS];
    for tx in transactions {
        let shard_id = get_shard_id(&tx.sender);
        shard_queues[shard_id].push(tx);
    }

    // --- STEP 2: PHASE 1 - EXECUTION & DEBIT ---
    // We execute transactions. If cross-shard, we generate a Receipt.
    let receipts: Vec<Receipt> = Vec::new();
    let receipts_mutex = Arc::new(Mutex::new(receipts));
    
    let mut handles = vec![];

    for (shard_id, txs) in shard_queues.into_iter().enumerate() {
        let state_clone = Arc::clone(&global_state[shard_id]);
        let receipts_clone = Arc::clone(&receipts_mutex);

        let handle = thread::spawn(move || {
            let mut locked_state = state_clone.lock().unwrap();
            
            println!("Shard #{} executing {} transactions...", shard_id, txs.len());

            for tx in txs {
                // Verify Signature
                if tx.signature != Transaction::sign(&tx.sender, &tx.receiver, tx.amount) { continue; }

                let sender_bal = locked_state.entry(tx.sender.clone()).or_insert(0);
                
                if *sender_bal >= tx.amount {
                    // DEBIT SENDER
                    *sender_bal -= tx.amount;

                    // CHECK DESTINATION
                    let dest_shard = get_shard_id(&tx.receiver);
                    
                    if dest_shard == shard_id {
                        // Intra-shard: Credit immediately
                        let receiver_bal = locked_state.entry(tx.receiver.clone()).or_insert(0);
                        *receiver_bal += tx.amount;
                    } else {
                        // Cross-shard: Generate Receipt
                        // We do NOT credit the receiver here. We wait for Phase 2.
                        let mut r_lock = receipts_clone.lock().unwrap();
                        r_lock.push(Receipt {
                            original_tx_id: "tx_hash_123".to_string(),
                            receiver: tx.receiver,
                            amount: tx.amount,
                        });
                        // println!("Shard #{}: Generated Cross-Shard Receipt for {}", shard_id, dest_shard);
                    }
                }
                thread::sleep(Duration::from_millis(5));
            }
        });
        handles.push(handle);
    }

    // Wait for Phase 1 to finish
    for h in handles { h.join().unwrap(); }

    // --- STEP 3: PHASE 2 - SETTLEMENT (Processing Receipts) ---
    // Now we take all receipts and deliver them to the destination shards.
    
    let final_receipts = receipts_mutex.lock().unwrap().clone();
    println!(">>> Phase 1 Complete. Processing {} Cross-Shard Receipts...", final_receipts.len());

    let mut receipt_handles = vec![];

    // Group receipts by destination shard
    let mut receipt_queues: Vec<Vec<Receipt>> = vec![Vec::new(); NUM_SHARDS];
    for r in final_receipts {
        let dest_shard = get_shard_id(&r.receiver);
        receipt_queues[dest_shard].push(r);
    }

    for (shard_id, receipts) in receipt_queues.into_iter().enumerate() {
        if receipts.is_empty() { continue; }
        
        let state_clone = Arc::clone(&global_state[shard_id]);
        
        let handle = thread::spawn(move || {
            let mut locked_state = state_clone.lock().unwrap();
            for r in receipts {
                // CREDIT RECEIVER (From Receipt)
                let receiver_bal = locked_state.entry(r.receiver.clone()).or_insert(0);
                *receiver_bal += r.amount;
                thread::sleep(Duration::from_millis(2)); // Simulation cost
            }
        });
        receipt_handles.push(handle);
    }

    for h in receipt_handles { h.join().unwrap(); }

    println!("Sharded: All processing complete.");
}