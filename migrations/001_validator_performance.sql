-- create database if not exists
CREATE DATABASE IF NOT EXISTS validator_analytics;

USE validator_analytics;

-- Validator performance table
CREATE TABLE validator_performance
(
    epoch UInt32,
    validator_pubkey String,
    vote_pubkey String,
    identity_pubkey String,
    
    -- Slot metrics
    slots_assigned UInt64 DEFAULT 0,
    slots_skipped UInt64 DEFAULT 0,
    slots_voted UInt64 DEFAULT 0,
    skip_rate Float64 DEFAULT 0,
    
    -- Credit metrics
    credits_earned UInt64 DEFAULT 0,
    credits_previous_epoch UInt64 DEFAULT 0,
    credits_total UInt64 DEFAULT 0,
    
    -- Vote latency (milliseconds)
    avg_vote_latency_ms Float64,
    p50_vote_latency_ms Float64,
    p95_vote_latency_ms Float64,
    p99_vote_latency_ms Float64,
    
    -- Vote distance (milliseconds)
    avg_vote_distance_ms Float64,
    max_vote_distance_ms Float64,
    
    -- Validator details
    activated_stake UInt64,
    commission UInt8,
    
    -- Timestamp
    epoch_start_time DateTime,
    epoch_end_time DateTime,
    inserted_at DateTime Default now()
)

ENGINE = MergeTree()
PARTITION BY toYYYYMM(epoch_start_time)
ORDER BY (epoch, validator_pubkey)
TTL epoch_start_time + INTERVAL 1 YEAR;

-- create materialised view for daily aggregates
CREATE MATERIALIZED VIEW validator_performance_daily
ENGINE = SummingMergeTree()
PARTITION BY toYYYYMM(date)
ORDER BY (date, validator_pubkey)
AS SELECT
    toDate(epoch_start_time) as date,
    validator_pubkey,
    count() as epochs_active,
    avg(skip_rate) as avg_skip_rate,
    sum(credits_earned) as total_credits,
    avg(activated_stake) as avg_stake
FROM validator_performance
GROUP BY date, validator_pubkey;