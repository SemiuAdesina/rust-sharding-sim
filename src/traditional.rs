// src/traditional.rs
use crate::models::Transaction;
use std::collections::HashMap;
use std::thread;
use std::time::Duration;

pub fn process(transactions: Vec<Transaction>) {
    println!("\n--- Starting TRADITIONAL Processing ---");
    let mut state: HashMap<String, u64> = HashMap::new();
    
    // Initial State
    state.insert("Alice".to_string(), 1000);
    state.insert("Bob".to_string(), 1000);

    for tx in transactions {
        // 1. SECURITY CHECK: Verify Signature
        let expected_sig = Transaction::sign(&tx.sender, &tx.receiver, tx.amount);
        if tx.signature != expected_sig {
            println!("Security Alert: Invalid signature for tx from {}", tx.sender);
            continue;
        }

        // 2. Process Logic
        let sender_bal = state.entry(tx.sender.clone()).or_insert(0);
        if *sender_bal >= tx.amount {
            *sender_bal -= tx.amount;
            let receiver_bal = state.entry(tx.receiver.clone()).or_insert(0);
            *receiver_bal += tx.amount;
        }
        
        thread::sleep(Duration::from_millis(5)); 
    }
    println!("Traditional: Final State: {:?}", state);
}