# Production Incident Handling for Payment Systems

## Overview
The Arrive JD explicitly requires "root-cause analysis", "understanding common failure points", and "contributing to documentation to ensure the team learns from every incident." This module covers structured incident response, runbooks, post-mortems, and the observability patterns that make incidents manageable.

---

## 1. Structured Logging for Incident Investigation

Good logs are your first tool when something goes wrong. Structure them so they're queryable.

```rust
use tracing::{error, warn, info, instrument};
use serde_json::json;

// BAD: Unstructured — hard to query in production
tracing::error!("Payment failed for user 123 with error connection timeout after 5000ms");

// GOOD: Structured — every field is queryable in Datadog/Grafana/CloudWatch
tracing::error!(
    payment_id = %payment_id,
    merchant_id = %merchant_id,
    amount = amount,
    currency = %currency,
    gateway = "stripe",
    error_type = "gateway_timeout",
    duration_ms = 5000,
    attempt = 1,
    "Payment gateway timeout"
);

// Correlation ID — trace a request across all services
#[derive(Clone)]
pub struct RequestContext {
    pub correlation_id: Uuid,
    pub merchant_id: String,
    pub request_id: Uuid,
}

// Add to every log line via tracing span
#[instrument(
    skip(pool, gateway),
    fields(
        correlation_id = %ctx.correlation_id,
        merchant_id = %ctx.merchant_id,
        payment_id = %payment_id,
    )
)]
pub async fn process_payment(
    ctx: &RequestContext,
    pool: &PgPool,
    gateway: &dyn PaymentGateway,
    payment_id: Uuid,
) -> Result<Payment, PaymentError> {
    info!("Payment processing started");
    // All logs inside this function automatically include correlation_id, merchant_id, payment_id
    let result = do_process(pool, gateway, payment_id).await;
    match &result {
        Ok(_) => info!("Payment processing succeeded"),
        Err(e) => error!(error = %e, "Payment processing failed"),
    }
    result
}
```

---

## 2. Alerting Rules

Define what constitutes an incident before one happens.

```yaml
# prometheus/alerts.yaml
groups:
  - name: payment_service_alerts
    rules:

      # High error rate — page immediately
      - alert: PaymentErrorRateHigh
        expr: |
          rate(payment_errors_total[5m]) / rate(payments_total[5m]) > 0.05
        for: 2m
        labels:
          severity: critical
          team: payments
        annotations:
          summary: "Payment error rate above 5%"
          description: "Error rate is {{ $value | humanizePercentage }} over the last 5 minutes"
          runbook: "https://wiki.arrive.com/runbooks/payment-error-rate"

      # High latency — warn
      - alert: PaymentLatencyHigh
        expr: |
          histogram_quantile(0.99, rate(payment_duration_seconds_bucket[5m])) > 2.0
        for: 5m
        labels:
          severity: warning
        annotations:
          summary: "Payment p99 latency above 2 seconds"
          description: "p99 latency is {{ $value }}s"

      # Gateway down — page immediately
      - alert: GatewayCircuitOpen
        expr: payment_gateway_circuit_state{state="open"} == 1
        for: 1m
        labels:
          severity: critical
        annotations:
          summary: "Payment gateway circuit breaker is OPEN"
          description: "Gateway {{ $labels.gateway }} circuit breaker opened"

      # Kafka consumer lag — warn
      - alert: KafkaConsumerLagHigh
        expr: kafka_consumer_lag > 10000
        for: 10m
        labels:
          severity: warning
        annotations:
          summary: "Kafka consumer lag is high"
          description: "Consumer group {{ $labels.group }} lag: {{ $value }}"

      # Reconciliation discrepancies
      - alert: ReconciliationDiscrepanciesFound
        expr: reconciliation_discrepancies_total > 0
        for: 0m
        labels:
          severity: warning
        annotations:
          summary: "Reconciliation discrepancies found"
          description: "{{ $value }} discrepancies found in latest reconciliation run"
```

---

## 3. Runbooks

A runbook is a step-by-step guide for responding to a specific alert. Write these before incidents happen.

```markdown
# Runbook: PaymentErrorRateHigh

## Severity: Critical
## On-call: Payments team
## Escalation: Engineering Manager after 15 minutes unresolved

## Symptoms
- Alert: PaymentErrorRateHigh firing
- Users reporting payment failures
- Error rate > 5% in Grafana dashboard

## Immediate Steps (first 5 minutes)

1. Check the error breakdown:
   ```
   # In Grafana: payment_errors_total by error_type
   # Or in logs: search for error_type in last 10 minutes
   ```

2. Identify the error type:
   - `gateway_timeout` → Go to "Gateway Issues" section
   - `database_error` → Go to "Database Issues" section
   - `validation_error` → Likely a bad deployment, check recent deploys

3. Check if it's a single gateway or all gateways:
   ```
   # Grafana: payment_errors_total{gateway="stripe"} vs {gateway="braintree"}
   ```

## Gateway Issues

1. Check Stripe status: https://status.stripe.com
2. Check circuit breaker state:
   ```bash
   curl https://api.payments.arrive.com/internal/circuit-status
   ```
3. If Stripe is down and circuit is open — this is expected behavior.
   - Payments are failing fast (not hanging)
   - Monitor Stripe status page
   - No action needed unless outage > 30 minutes

4. If circuit is closed but errors are high:
   ```bash
   # Check recent Stripe errors in logs
   kubectl logs -n payments deployment/payment-service --since=10m | grep "gateway_error"
   ```

## Database Issues

1. Check DB connection pool:
   ```bash
   # Check pool exhaustion
   kubectl logs -n payments deployment/payment-service --since=5m | grep "pool"
   ```

2. Check PostgreSQL:
   ```bash
   kubectl exec -n payments deployment/postgres -- psql -U payments -c "SELECT count(*) FROM pg_stat_activity;"
   ```

3. Check for long-running queries:
   ```sql
   SELECT pid, now() - pg_stat_activity.query_start AS duration, query
   FROM pg_stat_activity
   WHERE state = 'active' AND now() - pg_stat_activity.query_start > interval '5 seconds';
   ```

## Rollback Procedure

If a recent deployment caused the issue:
```bash
# Check recent deployments
kubectl rollout history deployment/payment-service -n payments

# Rollback to previous version
kubectl rollout undo deployment/payment-service -n payments

# Verify rollback
kubectl rollout status deployment/payment-service -n payments
```

## Post-Incident

- File incident report within 24 hours
- Schedule post-mortem within 48 hours
- Update this runbook with any new findings
```

---

## 4. Implementing Runbook Links in Code

```rust
// Link alerts directly to runbooks in your error handling
#[derive(Debug, thiserror::Error)]
pub enum PaymentError {
    #[error("Gateway timeout after {duration_ms}ms")]
    GatewayTimeout {
        duration_ms: u64,
        // Runbook URL embedded in error for ops tooling
        #[allow(dead_code)]
        runbook: &'static str,
    },
}

impl PaymentError {
    pub fn gateway_timeout(duration_ms: u64) -> Self {
        Self::GatewayTimeout {
            duration_ms,
            runbook: "https://wiki.arrive.com/runbooks/gateway-timeout",
        }
    }
}

// Log with runbook reference
tracing::error!(
    error = %e,
    runbook = "https://wiki.arrive.com/runbooks/payment-error-rate",
    "Payment processing failed"
);
```

---

## 5. Post-Mortem Template

Every significant incident gets a post-mortem. This is what the Arrive JD means by "the team learns from every incident."

```markdown
# Post-Mortem: Payment Gateway Outage
**Date:** 2024-01-15
**Duration:** 14:32 UTC – 15:47 UTC (75 minutes)
**Severity:** P1 — Critical
**Author:** [Your Name]
**Reviewers:** [Team]

## Summary
A Stripe API key rotation was performed without updating the Kubernetes secret,
causing all payment charges to fail with 401 Unauthorized for 75 minutes.
Approximately 2,400 payment attempts failed during this window.

## Impact
- 2,400 failed payment attempts
- ~$120,000 in failed transactions (customers will retry)
- 0 data loss
- 0 security incidents

## Timeline
| Time (UTC) | Event |
|------------|-------|
| 14:30 | Stripe API key rotated by security team (planned) |
| 14:32 | PaymentErrorRateHigh alert fires |
| 14:35 | On-call engineer acknowledges alert |
| 14:40 | Engineer identifies 401 errors in logs |
| 14:45 | Root cause identified: K8s secret not updated |
| 14:50 | New secret applied, deployment rolling |
| 15:47 | Error rate returns to baseline |

## Root Cause
The Stripe API key rotation procedure did not include a step to update the
Kubernetes secret `payment-secrets`. The runbook for key rotation was incomplete.

## Contributing Factors
1. No automated test that verifies the API key works after rotation
2. Key rotation runbook did not mention Kubernetes secrets
3. No staging environment test before production rotation

## What Went Well
- Alert fired within 2 minutes of the issue starting
- Root cause identified in 10 minutes
- Fix deployed in 15 minutes
- No data loss or security breach

## Action Items
| Action | Owner | Due Date | Priority |
|--------|-------|----------|----------|
| Add API key validation step to key rotation runbook | @alice | 2024-01-22 | P1 |
| Add smoke test: verify gateway connectivity after secret update | @bob | 2024-01-29 | P1 |
| Add alert: 401 errors from gateway should page immediately | @charlie | 2024-01-22 | P2 |
| Document all secrets and their rotation procedures | @alice | 2024-02-05 | P2 |

## Lessons Learned
1. Runbooks must cover all systems that depend on a rotated credential
2. Automated smoke tests catch configuration errors before they become incidents
3. 401 errors from a payment gateway are always critical — should have a dedicated alert
```

---

## 6. Observability Checklist for Payment Services

Before going to production, verify:

```
Logging:
  ✅ Every payment operation logs: payment_id, merchant_id, amount, currency
  ✅ Every error logs: error_type, error_message, stack context
  ✅ Correlation IDs propagated across service boundaries
  ✅ Sensitive data (card numbers, CVV) never logged
  ✅ Log level configurable without restart (env var)

Metrics:
  ✅ payments_total counter (by status, gateway, currency)
  ✅ payment_duration_seconds histogram (p50, p95, p99)
  ✅ payment_errors_total counter (by error_type, gateway)
  ✅ gateway_circuit_state gauge (open/closed/half-open)
  ✅ db_pool_connections gauge (active, idle, waiting)
  ✅ kafka_consumer_lag gauge (by topic, partition)

Tracing:
  ✅ Distributed traces for full payment flow
  ✅ DB query spans with query text (sanitized)
  ✅ Gateway call spans with latency
  ✅ Kafka publish/consume spans

Alerting:
  ✅ Error rate > 5% → page
  ✅ p99 latency > 2s → warn
  ✅ Circuit breaker open → page
  ✅ Kafka lag > 10k → warn
  ✅ DB connection pool exhausted → page
  ✅ Reconciliation discrepancies → warn

Runbooks:
  ✅ High error rate
  ✅ Gateway down
  ✅ Database issues
  ✅ Kafka consumer lag
  ✅ Rollback procedure
```

---

## 7. Implementing a Dead Man's Switch

For critical background jobs (reconciliation, outbox publisher), alert if they stop running.

```rust
use std::time::{Duration, Instant};
use tokio::sync::watch;

pub struct DeadMansSwitch {
    last_heartbeat: Arc<tokio::sync::Mutex<Instant>>,
    timeout: Duration,
}

impl DeadMansSwitch {
    pub fn new(timeout: Duration) -> Self {
        Self {
            last_heartbeat: Arc::new(tokio::sync::Mutex::new(Instant::now())),
            timeout,
        }
    }

    pub async fn heartbeat(&self) {
        *self.last_heartbeat.lock().await = Instant::now();
    }

    pub async fn start_watchdog(&self, job_name: &'static str) {
        let last_heartbeat = self.last_heartbeat.clone();
        let timeout = self.timeout;

        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(60)).await;
                let elapsed = last_heartbeat.lock().await.elapsed();
                if elapsed > timeout {
                    tracing::error!(
                        job = job_name,
                        elapsed_secs = elapsed.as_secs(),
                        "Dead man's switch triggered — job has not run recently"
                    );
                    // Increment a Prometheus counter that triggers an alert
                    DEAD_MANS_SWITCH_TRIGGERED.with_label_values(&[job_name]).inc();
                }
            }
        });
    }
}

// Usage in reconciliation job
pub async fn run_reconciliation_with_watchdog(engine: Arc<ReconciliationEngine>) {
    let switch = DeadMansSwitch::new(Duration::from_secs(3600 * 25)); // Alert if no run in 25h
    switch.start_watchdog("reconciliation").await;

    loop {
        engine.run(yesterday_start(), yesterday_end()).await.ok();
        switch.heartbeat().await;
        tokio::time::sleep(Duration::from_secs(3600 * 24)).await; // Run daily
    }
}
```

---

## Key Takeaways

1. **Structured logs** — every field queryable; include payment_id, merchant_id on every line
2. **Correlation IDs** — trace a request across all services
3. **Alerts before incidents** — define thresholds and runbooks proactively
4. **Runbooks** — step-by-step guides written before incidents, not during
5. **Post-mortems** — blameless, action-item focused, shared with the team
6. **Dead man's switch** — alert when critical jobs stop running silently
7. **Observability checklist** — verify logging, metrics, tracing, alerting before go-live
