# Solana Validator Analytics

Real-time monitoring system for Solana validator performance and staking rewards.

## Quick Start

### 1. Clone and Setup
```bash
git clone <your-repo>
cd solana-validator-analytics
cp .env.example .env
```

### 2. Start Infrastructure
```bash
docker-compose up -d
```

### 3. Build and Run
```bash
cargo build
cargo run -- run
```

### 4. Access Dashboards
- Grafana: http://localhost:3000 (admin/admin)
- ClickHouse: http://localhost:8123

## Features
- Real-time validator skip rate tracking
- Staking rewards APY calculation
- Historical performance analysis
- Grafana dashboards for visualization
```

---

## **What to Do Now - Immediate Next Steps:**

### **1. Start Infrastructure:**
```bash
docker-compose up -d
```

### **2. Verify ClickHouse is Running:**
```bash
curl "http://localhost:8123/?query=SELECT%201"
```

### **3. Run Migrations (automatic with docker-compose):**
Check tables were created:
```bash
curl "http://localhost:8123/?query=SHOW%20TABLES"
```

### **4. Build and Test Connection:**
```bash
cargo build
cargo run -- --help
```

### **5. Implement Your First Test - Fetch Validators:**
Add this temporary test to `src/main.rs`:

```rust
async fn test_rpc_connection(config: &Config) -> Result<()> {
    let rpc_client = rpc_client::SolanaRpcClient::new(&config.rpc_url);
    
    println!("Testing RPC connection...");
    
    // Get current epoch
    let epoch = rpc_client.get_current_epoch().await?;
    println!("Current epoch: {}", epoch);
    
    // Get vote accounts
    let vote_accounts = rpc_client.get_vote_accounts().await?;
    println!("Found {} vote accounts", vote_accounts.len());
    
    // Show top 5 validators by stake
    for (i, account) in vote_accounts.iter().take(5).enumerate() {
        println!("{}. {} - {} SOL (skip rate: {:.2}%)", 
            i + 1, 
            &account.node_pubkey[0..8] + "...",
            account.activated_stake as f64 / 1_000_000_000.0,
            account.epoch_credits);
    }
    
    Ok(())
}
```

Then run it:
```bash
cargo run -- process-epoch 450
```
