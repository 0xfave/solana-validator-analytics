use std::env;

use anyhow::Error;
use clickhouse::Client;
use dotenv::dotenv;

#[derive(Debug, Clone)]
pub struct Config {
    pub rpc_url: String,
    pub clickhouse_host: String,
    pub clickhouse_port: u16,
    pub clickhouse_db: String,
    pub clickhouse_user: String,
    pub clickhouse_password: String,
    pub secure: bool,
    pub start_epoch: Option<u64>,
}

impl Config {
    pub fn from_env() -> Result<Self, Error> {
        dotenv().ok();

        Ok(Config {
            rpc_url: env::var("RPC_URL").unwrap_or_else(|_| "https://api.mainnet-beta.solana.com".to_string()),
            clickhouse_host: env::var("CLICKHOUSE_HOST").unwrap_or_else(|_| "localhost".to_string()),
            clickhouse_port: env::var("CLICKHOUSE_PORT").unwrap_or_else(|_| "8123".to_string()).parse().unwrap_or(8123),
            clickhouse_db: env::var("CLICKHOUSE_DB").unwrap_or_else(|_| "validator_analytics".to_string()),
            clickhouse_user: env::var("CLICKHOUSE_USER").unwrap_or_else(|_| "default".to_string()),
            clickhouse_password: env::var("CLICKHOUSE_PASSWORD").unwrap_or_else(|_| "".to_string()),
            secure: env::var("CLICKHOUSE_SECURE").ok().and_then(|s| s.parse::<bool>().ok()).unwrap_or(false),
            start_epoch: env::var("START_EPOCH").ok().and_then(|s| s.parse().ok()),
        })
    }

    pub fn clickhouse_connection_string(&self) -> String {
        let scheme = if self.secure { "https" } else { "http" };
        format!("{}://{}:{}", scheme, self.clickhouse_host, self.clickhouse_port)
    }

    pub fn create_clickhouse_client(&self) -> Client {
        let mut client =
            Client::default().with_url(self.clickhouse_connection_string()).with_user(&self.clickhouse_user);

        if !self.clickhouse_password.is_empty() {
            client = client.with_password(&self.clickhouse_password);
        }

        if !self.clickhouse_db.is_empty() {
            client = client.with_database(&self.clickhouse_db);
        }

        client
    }
}
