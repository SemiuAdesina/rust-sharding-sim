#[derive(Debug, Clone)]
pub struct Transaction {
    pub sender: String,
    pub receiver: String,
    pub amount: u64,
    pub signature: String,
}

#[derive(Debug, Clone)]
#[allow(dead_code)] // <--- ADD THIS LINE. It silences the warning.
pub struct Receipt {
    pub original_tx_id: String,
    pub receiver: String,
    pub amount: u64,
}

impl Transaction {
    pub fn sign(sender: &str, receiver: &str, amount: u64) -> String {
        format!("{}-{}-{}", sender, receiver, amount)
    }
}