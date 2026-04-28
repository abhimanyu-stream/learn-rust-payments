# Project 2: Arrive-Style Parking Payment API

## Overview
Build a parking payment API modeled after Arrive's real-world use case — EasyPark, RingGo, ParkMobile style. This project is directly relevant to the Arrive Senior Software Engineer role and demonstrates domain knowledge in mobility payments.

**Estimated time:** 3–4 days  
**Difficulty:** Advanced

---

## Domain Model

```
Driver starts parking session
    → Session created (plate, location, start time)
    → Payment method attached
    → Session active (timer running)

Driver ends session
    → Duration calculated
    → Amount computed (rate × duration)
    → Payment charged
    → Receipt generated
    → Session closed

Overstay detected (background job)
    → Grace period applied
    → Penalty fee added
    → Notification sent
```

---

## Database Schema

```sql
-- Parking locations
CREATE TABLE parking_locations (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name        TEXT NOT NULL,
    address     TEXT NOT NULL,
    city        TEXT NOT NULL,
    capacity    INT NOT NULL,
    rate_per_hour BIGINT NOT NULL,  -- cents per hour
    currency    CHAR(3) NOT NULL DEFAULT 'USD',
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Parking sessions
CREATE TYPE session_status AS ENUM (
    'active',
    'grace_period',
    'overstay',
    'ended',
    'disputed'
);

CREATE TABLE parking_sessions (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    location_id     UUID NOT NULL REFERENCES parking_locations(id),
    vehicle_plate   TEXT NOT NULL,
    driver_id       UUID,
    status          session_status NOT NULL DEFAULT 'active',
    started_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    ended_at        TIMESTAMPTZ,
    duration_minutes INT,
    amount_charged  BIGINT,
    payment_id      UUID,
    idempotency_key TEXT UNIQUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Payment methods (tokenized — no raw card data)
CREATE TABLE payment_methods (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    driver_id   UUID NOT NULL,
    type        TEXT NOT NULL,       -- 'card', 'wallet'
    last_four   CHAR(4),
    brand       TEXT,
    gateway_token TEXT NOT NULL,     -- Stripe/Braintree token
    is_default  BOOLEAN NOT NULL DEFAULT FALSE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Rates (can vary by time of day, day of week)
CREATE TABLE parking_rates (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    location_id     UUID NOT NULL REFERENCES parking_locations(id),
    day_of_week     INT,             -- NULL = all days, 0=Sun, 6=Sat
    hour_start      INT,             -- 0-23, NULL = all hours
    hour_end        INT,
    rate_per_hour   BIGINT NOT NULL,
    is_active       BOOLEAN NOT NULL DEFAULT TRUE
);
```

---

## Core Business Logic

```rust
// src/domain/pricing.rs

use chrono::{DateTime, Utc, Timelike, Datelike};

pub struct PricingEngine;

impl PricingEngine {
    /// Calculate parking fee for a session
    pub fn calculate_fee(
        started_at: DateTime<Utc>,
        ended_at: DateTime<Utc>,
        rate_per_hour: i64,  // cents
    ) -> i64 {
        let duration = ended_at - started_at;
        let minutes = duration.num_minutes().max(0);

        // Round up to nearest 15 minutes (common in parking)
        let billable_minutes = ((minutes + 14) / 15) * 15;

        // Fee = rate × (minutes / 60), rounded up to nearest cent
        (rate_per_hour * billable_minutes + 59) / 60
    }

    /// Apply grace period (first 10 minutes free)
    pub fn apply_grace_period(fee: i64, duration_minutes: i64) -> i64 {
        if duration_minutes <= 10 {
            0
        } else {
            fee
        }
    }

    /// Calculate overstay penalty
    pub fn overstay_penalty(
        max_duration_minutes: i64,
        actual_duration_minutes: i64,
        base_rate: i64,
    ) -> i64 {
        if actual_duration_minutes <= max_duration_minutes {
            return 0;
        }
        let overstay_minutes = actual_duration_minutes - max_duration_minutes;
        // Penalty: 2× normal rate for overstay
        (base_rate * 2 * overstay_minutes + 59) / 60
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn test_one_hour_parking() {
        let start = Utc.with_ymd_and_hms(2024, 1, 1, 10, 0, 0).unwrap();
        let end = Utc.with_ymd_and_hms(2024, 1, 1, 11, 0, 0).unwrap();
        let fee = PricingEngine::calculate_fee(start, end, 500); // $5/hr
        assert_eq!(fee, 500); // $5.00
    }

    #[test]
    fn test_partial_hour_rounds_up() {
        let start = Utc.with_ymd_and_hms(2024, 1, 1, 10, 0, 0).unwrap();
        let end = Utc.with_ymd_and_hms(2024, 1, 1, 10, 16, 0).unwrap(); // 16 min
        let fee = PricingEngine::calculate_fee(start, end, 500);
        // 16 min rounds up to 30 min = $2.50
        assert_eq!(fee, 250);
    }

    #[test]
    fn test_grace_period_is_free() {
        let fee = PricingEngine::apply_grace_period(100, 8); // 8 min
        assert_eq!(fee, 0);
    }
}
```

---

## Session Service

```rust
// src/services/session_service.rs

use sqlx::PgPool;
use uuid::Uuid;
use chrono::Utc;
use crate::{
    domain::pricing::PricingEngine,
    errors::AppError,
    models::session::*,
};

pub struct SessionService {
    pool: PgPool,
    payment_gateway: Arc<dyn PaymentGateway>,
}

impl SessionService {
    pub async fn start_session(
        &self,
        location_id: Uuid,
        vehicle_plate: String,
        driver_id: Option<Uuid>,
        idempotency_key: Option<String>,
    ) -> Result<ParkingSession, AppError> {
        // Check idempotency
        if let Some(ref key) = idempotency_key {
            if let Some(existing) = self.find_by_idempotency_key(key).await? {
                return Ok(existing);
            }
        }

        // Verify location exists and has capacity
        let location = self.get_location(location_id).await?;
        let active_count = self.count_active_sessions(location_id).await?;

        if active_count >= location.capacity as i64 {
            return Err(AppError::LocationFull(location_id));
        }

        let session = sqlx::query_as!(
            ParkingSession,
            r#"
            INSERT INTO parking_sessions (location_id, vehicle_plate, driver_id, idempotency_key)
            VALUES ($1, $2, $3, $4)
            RETURNING *
            "#,
            location_id,
            vehicle_plate,
            driver_id,
            idempotency_key
        )
        .fetch_one(&self.pool)
        .await?;

        tracing::info!(
            session_id = %session.id,
            plate = %vehicle_plate,
            location = %location_id,
            "Parking session started"
        );

        Ok(session)
    }

    pub async fn end_session(
        &self,
        session_id: Uuid,
        payment_method_id: Uuid,
    ) -> Result<EndSessionResult, AppError> {
        let mut tx = self.pool.begin().await?;

        // Lock session row
        let session = sqlx::query_as!(
            ParkingSession,
            "SELECT * FROM parking_sessions WHERE id = $1 AND status = 'active' FOR UPDATE",
            session_id
        )
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(AppError::SessionNotFound(session_id))?;

        let ended_at = Utc::now();
        let duration_minutes = (ended_at - session.started_at).num_minutes();

        // Get location rate
        let location = self.get_location(session.location_id).await?;

        // Calculate fee
        let raw_fee = PricingEngine::calculate_fee(
            session.started_at,
            ended_at,
            location.rate_per_hour,
        );
        let fee = PricingEngine::apply_grace_period(raw_fee, duration_minutes);

        // Charge payment (if fee > 0)
        let payment_id = if fee > 0 {
            let payment_method = self.get_payment_method(payment_method_id).await?;

            let gateway_result = self.payment_gateway
                .charge(fee, &location.currency, &payment_method.gateway_token)
                .await
                .map_err(AppError::PaymentFailed)?;

            Some(gateway_result.payment_id)
        } else {
            None
        };

        // Update session
        let updated = sqlx::query_as!(
            ParkingSession,
            r#"
            UPDATE parking_sessions
            SET status = 'ended',
                ended_at = $2,
                duration_minutes = $3,
                amount_charged = $4,
                payment_id = $5
            WHERE id = $1
            RETURNING *
            "#,
            session_id,
            ended_at,
            duration_minutes as i32,
            fee,
            payment_id
        )
        .fetch_one(&mut *tx)
        .await?;

        tx.commit().await?;

        tracing::info!(
            session_id = %session_id,
            duration_minutes = duration_minutes,
            fee = fee,
            "Parking session ended"
        );

        Ok(EndSessionResult {
            session: updated,
            duration_minutes,
            amount_charged: fee,
            currency: location.currency,
        })
    }
}
```

---

## Background Job: Overstay Detection

```rust
// src/jobs/overstay_detector.rs

use tokio::time::{interval, Duration};

pub async fn run_overstay_detector(pool: PgPool) {
    let mut ticker = interval(Duration::from_secs(60)); // Check every minute

    loop {
        ticker.tick().await;

        if let Err(e) = check_overstays(&pool).await {
            tracing::error!("Overstay check failed: {}", e);
        }
    }
}

async fn check_overstays(pool: &PgPool) -> Result<(), sqlx::Error> {
    // Find sessions active for more than 24 hours
    let overstays = sqlx::query!(
        r#"
        SELECT id, vehicle_plate, location_id,
               EXTRACT(EPOCH FROM (NOW() - started_at)) / 60 AS duration_minutes
        FROM parking_sessions
        WHERE status = 'active'
          AND started_at < NOW() - INTERVAL '24 hours'
        "#
    )
    .fetch_all(pool)
    .await?;

    for session in overstays {
        tracing::warn!(
            session_id = %session.id,
            plate = %session.vehicle_plate,
            duration_minutes = session.duration_minutes.unwrap_or(0.0),
            "Overstay detected"
        );

        sqlx::query!(
            "UPDATE parking_sessions SET status = 'overstay' WHERE id = $1",
            session.id
        )
        .execute(pool)
        .await?;
    }

    Ok(())
}
```

---

## API Endpoints

```
POST   /v1/sessions                    Start parking session
GET    /v1/sessions/:id                Get session details
POST   /v1/sessions/:id/end            End session and charge
GET    /v1/sessions?plate=ABC123       Find sessions by plate

GET    /v1/locations                   List parking locations
GET    /v1/locations/:id               Get location details
GET    /v1/locations/:id/availability  Check available spots

POST   /v1/payment-methods             Add payment method
GET    /v1/payment-methods             List payment methods
DELETE /v1/payment-methods/:id         Remove payment method

GET    /v1/receipts/:session_id        Get parking receipt
```

---

## Extension Challenges

1. **Dynamic pricing** — higher rates during peak hours (8–10am, 5–7pm)
2. **Pre-booking** — reserve a spot in advance, hold with payment method
3. **Monthly passes** — subscription-based unlimited parking
4. **Multi-currency** — support USD, EUR, GBP with real exchange rates
5. **Enforcement API** — endpoint for parking officers to check active sessions by plate

---

## What This Demonstrates to Arrive Interviewers

- Deep understanding of the parking payment domain
- Session lifecycle management with state machines
- Pricing engine with business rules
- Background jobs for operational monitoring
- Idempotency in a real-world context
- Integration with payment gateways
- Audit trail for compliance
