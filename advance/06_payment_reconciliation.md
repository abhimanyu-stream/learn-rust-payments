# Payment Reconciliation in Rust

## Overview
Reconciliation is the process of verifying that your internal payment records match the gateway's settlement records. It's a core responsibility for any Senior Engineer in a payment team — the Arrive JD explicitly mentions "repeatable and traceable practices" and "root-cause analysis". This module builds a complete reconciliation system.

---

## What Reconciliation Solves

```
Your DB says:  Payment pay_abc → succeeded → $50.00
Stripe says:   Charge ch_xyz  → succeeded → $50.00  ✅ Match

Your DB says:  Payment pay_def → succeeded → $30.00
Stripe says:   (not found)                           ❌ Missing in gateway

Your DB says:  (not found)
Stripe says:   Charge ch_uvw  → succeeded → $20.00  ❌ Missing in our DB

Your DB says:  Payment pay_ghi → succeeded → $100.00
Stripe says:   Charge ch_rst  → succeeded → $99.00  ❌ Amount mismatch
```

---

## Database Schema

```sql
CREATE TYPE reconciliation_status AS ENUM (
    'matched',
    'missing_in_gateway',
    'missing_in_db',
    'amount_mismatch',
    'status_mismatch',
    'resolved'
);

CREATE TABLE reconciliation_runs (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    gateway         TEXT NOT NULL,          -- 'stripe', 'braintree'
    period_start    TIMESTAMPTZ NOT NULL,
    period_end      TIMESTAMPTZ NOT NULL,
    status          TEXT NOT NULL DEFAULT 'running',
    total_checked   INT NOT NULL DEFAULT 0,
    matched         INT NOT NULL DEFAULT 0,
    discrepancies   INT NOT NULL DEFAULT 0,
    started_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at    TIMESTAMPTZ
);

CREATE TABLE reconciliation_discrepancies (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    run_id              UUID NOT NULL REFERENCES reconciliation_runs(id),
    our_payment_id      UUID,
    gateway_charge_id   TEXT,
    discrepancy_type    reconciliation_status NOT NULL,
    our_amount          BIGINT,
    gateway_amount      BIGINT,
    our_status          TEXT,
    gateway_status      TEXT,
    notes               TEXT,
    resolved            BOOLEAN NOT NULL DEFAULT FALSE,
    resolved_at         TIMESTAMPTZ,
    resolved_by         TEXT,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```

---

## Gateway Settlement Report Models

```rust
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;

// Our internal payment record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InternalPayment {
    pub id: Uuid,
    pub gateway_charge_id: Option<String>,
    pub amount: i64,
    pub currency: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

// Stripe settlement record (from their API or CSV export)
#[derive(Debug, Clone, Deserialize)]
pub struct StripeCharge {
    pub id: String,              // ch_xxx
    pub amount: i64,
    pub currency: String,
    pub status: String,          // "succeeded", "failed"
    pub created: i64,            // Unix timestamp
    pub metadata: StripeMetadata,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StripeMetadata {
    pub payment_id: Option<String>, // We store our payment_id in Stripe metadata
}

// Reconciliation result for a single payment
#[derive(Debug, Clone, Serialize)]
pub struct ReconciliationResult {
    pub our_payment_id: Option<Uuid>,
    pub gateway_charge_id: Option<String>,
    pub status: ReconciliationStatus,
    pub our_amount: Option<i64>,
    pub gateway_amount: Option<i64>,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ReconciliationStatus {
    Matched,
    MissingInGateway,
    MissingInDb,
    AmountMismatch,
    StatusMismatch,
}
```

---

## Reconciliation Engine

```rust
use std::collections::HashMap;
use sqlx::PgPool;
use chrono::{DateTime, Utc};

pub struct ReconciliationEngine {
    pool: PgPool,
    stripe_client: StripeClient,
}

impl ReconciliationEngine {
    pub async fn run(
        &self,
        period_start: DateTime<Utc>,
        period_end: DateTime<Utc>,
    ) -> Result<ReconciliationReport, ReconciliationError> {
        tracing::info!(
            period_start = %period_start,
            period_end = %period_end,
            "Starting reconciliation run"
        );

        // 1. Create a run record
        let run_id = self.create_run(period_start, period_end).await?;

        // 2. Fetch our records
        let our_payments = self.fetch_our_payments(period_start, period_end).await?;
        tracing::info!(count = our_payments.len(), "Fetched internal payments");

        // 3. Fetch gateway records
        let gateway_charges = self.fetch_gateway_charges(period_start, period_end).await?;
        tracing::info!(count = gateway_charges.len(), "Fetched gateway charges");

        // 4. Reconcile
        let results = self.reconcile(&our_payments, &gateway_charges);

        // 5. Persist discrepancies
        let discrepancy_count = self.persist_results(run_id, &results).await?;

        // 6. Complete the run
        self.complete_run(run_id, our_payments.len() + gateway_charges.len(), discrepancy_count).await?;

        let report = ReconciliationReport {
            run_id,
            period_start,
            period_end,
            total_our_payments: our_payments.len(),
            total_gateway_charges: gateway_charges.len(),
            matched: results.iter().filter(|r| r.status == ReconciliationStatus::Matched).count(),
            discrepancies: results.iter().filter(|r| r.status != ReconciliationStatus::Matched).collect(),
        };

        tracing::info!(
            matched = report.matched,
            discrepancies = report.discrepancies.len(),
            "Reconciliation complete"
        );

        Ok(report)
    }

    fn reconcile(
        &self,
        our_payments: &[InternalPayment],
        gateway_charges: &[StripeCharge],
    ) -> Vec<ReconciliationResult> {
        let mut results = vec![];

        // Index our payments by gateway_charge_id for O(1) lookup
        let our_by_gateway_id: HashMap<&str, &InternalPayment> = our_payments
            .iter()
            .filter_map(|p| p.gateway_charge_id.as_deref().map(|id| (id, p)))
            .collect();

        // Index gateway charges by our payment_id (stored in metadata)
        let gateway_by_payment_id: HashMap<&str, &StripeCharge> = gateway_charges
            .iter()
            .filter_map(|c| {
                c.metadata.payment_id.as_deref().map(|id| (id, c))
            })
            .collect();

        // Check each of our payments against gateway
        for payment in our_payments {
            let result = match &payment.gateway_charge_id {
                None => {
                    // Payment has no gateway ID — was it ever sent to gateway?
                    if payment.status == "succeeded" {
                        ReconciliationResult {
                            our_payment_id: Some(payment.id),
                            gateway_charge_id: None,
                            status: ReconciliationStatus::MissingInGateway,
                            our_amount: Some(payment.amount),
                            gateway_amount: None,
                            notes: "Payment marked succeeded but has no gateway charge ID".to_string(),
                        }
                    } else {
                        continue; // Pending/failed payments without gateway ID are expected
                    }
                }
                Some(gateway_id) => {
                    match our_by_gateway_id.get(gateway_id.as_str()) {
                        None => ReconciliationResult {
                            our_payment_id: Some(payment.id),
                            gateway_charge_id: Some(gateway_id.clone()),
                            status: ReconciliationStatus::MissingInGateway,
                            our_amount: Some(payment.amount),
                            gateway_amount: None,
                            notes: format!("Gateway charge {} not found in settlement report", gateway_id),
                        },
                        Some(gateway_charge) => {
                            self.compare_payment_and_charge(payment, gateway_charge)
                        }
                    }
                }
            };
            results.push(result);
        }

        // Check gateway charges not in our DB
        for charge in gateway_charges {
            let our_payment_id = charge.metadata.payment_id.as_deref();

            let found_in_ours = match our_payment_id {
                Some(id) => gateway_by_payment_id.contains_key(id),
                None => our_by_gateway_id.contains_key(charge.id.as_str()),
            };

            if !found_in_ours {
                results.push(ReconciliationResult {
                    our_payment_id: our_payment_id.and_then(|id| id.parse().ok()),
                    gateway_charge_id: Some(charge.id.clone()),
                    status: ReconciliationStatus::MissingInDb,
                    our_amount: None,
                    gateway_amount: Some(charge.amount),
                    notes: format!(
                        "Gateway charge {} (${:.2}) not found in our database",
                        charge.id,
                        charge.amount as f64 / 100.0
                    ),
                });
            }
        }

        results
    }

    fn compare_payment_and_charge(
        &self,
        payment: &InternalPayment,
        charge: &StripeCharge,
    ) -> ReconciliationResult {
        // Amount mismatch
        if payment.amount != charge.amount {
            return ReconciliationResult {
                our_payment_id: Some(payment.id),
                gateway_charge_id: Some(charge.id.clone()),
                status: ReconciliationStatus::AmountMismatch,
                our_amount: Some(payment.amount),
                gateway_amount: Some(charge.amount),
                notes: format!(
                    "Amount mismatch: our ${:.2} vs gateway ${:.2}",
                    payment.amount as f64 / 100.0,
                    charge.amount as f64 / 100.0
                ),
            };
        }

        // Status mismatch
        let our_status_normalized = normalize_status(&payment.status);
        let gateway_status_normalized = normalize_status(&charge.status);

        if our_status_normalized != gateway_status_normalized {
            return ReconciliationResult {
                our_payment_id: Some(payment.id),
                gateway_charge_id: Some(charge.id.clone()),
                status: ReconciliationStatus::StatusMismatch,
                our_amount: Some(payment.amount),
                gateway_amount: Some(charge.amount),
                notes: format!(
                    "Status mismatch: our '{}' vs gateway '{}'",
                    payment.status, charge.status
                ),
            };
        }

        // All good
        ReconciliationResult {
            our_payment_id: Some(payment.id),
            gateway_charge_id: Some(charge.id.clone()),
            status: ReconciliationStatus::Matched,
            our_amount: Some(payment.amount),
            gateway_amount: Some(charge.amount),
            notes: String::new(),
        }
    }

    async fn fetch_our_payments(
        &self,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Result<Vec<InternalPayment>, sqlx::Error> {
        sqlx::query_as!(
            InternalPayment,
            r#"
            SELECT id, gateway_id AS gateway_charge_id, amount, currency, status::TEXT AS "status!", created_at
            FROM payments
            WHERE created_at >= $1 AND created_at < $2
              AND status IN ('succeeded', 'failed', 'refunded')
            ORDER BY created_at
            "#,
            start,
            end
        )
        .fetch_all(&self.pool)
        .await
    }

    async fn persist_results(
        &self,
        run_id: Uuid,
        results: &[ReconciliationResult],
    ) -> Result<usize, sqlx::Error> {
        let discrepancies: Vec<_> = results
            .iter()
            .filter(|r| r.status != ReconciliationStatus::Matched)
            .collect();

        for d in &discrepancies {
            sqlx::query!(
                r#"
                INSERT INTO reconciliation_discrepancies
                    (run_id, our_payment_id, gateway_charge_id, discrepancy_type, our_amount, gateway_amount, notes)
                VALUES ($1, $2, $3, $4, $5, $6, $7)
                "#,
                run_id,
                d.our_payment_id,
                d.gateway_charge_id,
                d.status.to_string(),
                d.our_amount,
                d.gateway_amount,
                d.notes
            )
            .execute(&self.pool)
            .await?;
        }

        Ok(discrepancies.len())
    }
}

fn normalize_status(status: &str) -> &str {
    match status {
        "succeeded" | "success" | "captured" => "succeeded",
        "failed" | "failure" | "declined" => "failed",
        "refunded" | "reversed" => "refunded",
        other => other,
    }
}
```

---

## Scheduled Reconciliation Job

```rust
use tokio_cron_scheduler::{Job, JobScheduler};

pub async fn start_reconciliation_scheduler(engine: Arc<ReconciliationEngine>) {
    let scheduler = JobScheduler::new().await.unwrap();

    // Run daily at 2 AM UTC
    scheduler.add(
        Job::new_async("0 0 2 * * *", move |_uuid, _lock| {
            let engine = engine.clone();
            Box::pin(async move {
                let end = Utc::now();
                let start = end - chrono::Duration::days(1);

                match engine.run(start, end).await {
                    Ok(report) => {
                        tracing::info!(
                            matched = report.matched,
                            discrepancies = report.discrepancies.len(),
                            "Daily reconciliation completed"
                        );

                        if !report.discrepancies.is_empty() {
                            // Alert ops team
                            send_reconciliation_alert(&report).await;
                        }
                    }
                    Err(e) => {
                        tracing::error!("Reconciliation failed: {}", e);
                        send_reconciliation_failure_alert(e).await;
                    }
                }
            })
        }).unwrap()
    ).await.unwrap();

    scheduler.start().await.unwrap();
}
```

---

## Reconciliation Report API

```rust
// GET /v1/reconciliation/runs — list recent runs
// GET /v1/reconciliation/runs/:id — get run details
// GET /v1/reconciliation/runs/:id/discrepancies — list discrepancies
// POST /v1/reconciliation/discrepancies/:id/resolve — mark as resolved

pub async fn list_discrepancies(
    State(pool): State<PgPool>,
    Path(run_id): Path<Uuid>,
    Query(params): Query<DiscrepancyFilter>,
) -> Result<Json<Vec<ReconciliationDiscrepancy>>, ApiError> {
    let discrepancies = sqlx::query_as!(
        ReconciliationDiscrepancy,
        r#"
        SELECT * FROM reconciliation_discrepancies
        WHERE run_id = $1
          AND ($2::TEXT IS NULL OR discrepancy_type::TEXT = $2)
          AND ($3::BOOLEAN IS NULL OR resolved = $3)
        ORDER BY created_at DESC
        "#,
        run_id,
        params.discrepancy_type,
        params.resolved
    )
    .fetch_all(&pool)
    .await?;

    Ok(Json(discrepancies))
}

pub async fn resolve_discrepancy(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
    merchant: AuthenticatedMerchant,
    Json(body): Json<ResolveDiscrepancyRequest>,
) -> Result<Json<ReconciliationDiscrepancy>, ApiError> {
    let updated = sqlx::query_as!(
        ReconciliationDiscrepancy,
        r#"
        UPDATE reconciliation_discrepancies
        SET resolved = TRUE, resolved_at = NOW(), resolved_by = $2, notes = COALESCE($3, notes)
        WHERE id = $1
        RETURNING *
        "#,
        id,
        merchant.merchant_id,
        body.resolution_notes
    )
    .fetch_one(&pool)
    .await?;

    Ok(Json(updated))
}
```

---

## Testing Reconciliation

```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn make_payment(id: &str, gateway_id: &str, amount: i64, status: &str) -> InternalPayment {
        InternalPayment {
            id: id.parse().unwrap(),
            gateway_charge_id: Some(gateway_id.to_string()),
            amount,
            currency: "USD".to_string(),
            status: status.to_string(),
            created_at: Utc::now(),
        }
    }

    fn make_charge(id: &str, payment_id: &str, amount: i64) -> StripeCharge {
        StripeCharge {
            id: id.to_string(),
            amount,
            currency: "usd".to_string(),
            status: "succeeded".to_string(),
            created: Utc::now().timestamp(),
            metadata: StripeMetadata { payment_id: Some(payment_id.to_string()) },
        }
    }

    #[test]
    fn test_matched_payment() {
        let engine = ReconciliationEngine::new_test();
        let payment_id = "550e8400-e29b-41d4-a716-446655440000";

        let our = vec![make_payment(payment_id, "ch_001", 5000, "succeeded")];
        let gateway = vec![make_charge("ch_001", payment_id, 5000)];

        let results = engine.reconcile(&our, &gateway);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].status, ReconciliationStatus::Matched);
    }

    #[test]
    fn test_amount_mismatch_detected() {
        let engine = ReconciliationEngine::new_test();
        let payment_id = "550e8400-e29b-41d4-a716-446655440001";

        let our = vec![make_payment(payment_id, "ch_002", 5000, "succeeded")];
        let gateway = vec![make_charge("ch_002", payment_id, 4999)]; // $0.01 less

        let results = engine.reconcile(&our, &gateway);
        assert_eq!(results[0].status, ReconciliationStatus::AmountMismatch);
        assert_eq!(results[0].our_amount, Some(5000));
        assert_eq!(results[0].gateway_amount, Some(4999));
    }

    #[test]
    fn test_missing_in_gateway_detected() {
        let engine = ReconciliationEngine::new_test();
        let payment_id = "550e8400-e29b-41d4-a716-446655440002";

        let our = vec![make_payment(payment_id, "ch_003", 5000, "succeeded")];
        let gateway = vec![]; // Empty — charge not in settlement

        let results = engine.reconcile(&our, &gateway);
        assert_eq!(results[0].status, ReconciliationStatus::MissingInGateway);
    }

    #[test]
    fn test_missing_in_db_detected() {
        let engine = ReconciliationEngine::new_test();
        let payment_id = "550e8400-e29b-41d4-a716-446655440003";

        let our = vec![]; // Empty — we have no record
        let gateway = vec![make_charge("ch_004", payment_id, 5000)];

        let results = engine.reconcile(&our, &gateway);
        assert_eq!(results[0].status, ReconciliationStatus::MissingInDb);
    }
}
```

---

## Key Takeaways

1. **Reconcile daily** — catch discrepancies before they compound
2. **Index by both sides** — build HashMaps for O(1) lookup, not O(n²) nested loops
3. **Normalize statuses** — gateways use different status names for the same state
4. **Persist all discrepancies** — never just log them; store for audit trail
5. **Alert on discrepancies** — ops team must know immediately
6. **Resolution workflow** — discrepancies need a human review and resolution path
7. **Test all mismatch types** — matched, missing both sides, amount mismatch, status mismatch
