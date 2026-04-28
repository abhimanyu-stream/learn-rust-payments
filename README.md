# Rust Learning Curriculum — Payment Domain
### Targeted at: Senior Software Engineer roles (Arrive, HyperSwitch)

---

## Learning Path

```
basic/          → Rust fundamentals (start here)
intermediate/   → Async, APIs, databases, testing
advance/        → Kafka, distributed systems, security, cloud
project/        → Real payment projects + interview prep
```

---

## Module Index

### Basic
| File | Topics |
|------|--------|
| `01_rust_fundamentals_extended.md` | Variables, types, ownership, borrowing, lifetimes |
| `02_structs_traits_generics.md` | Structs, enums, traits, generics, iterators |
| `03_concurrency_basics.md` | Threads, channels, Arc, Mutex |

### Intermediate
| File | Topics |
|------|--------|
| `01_async_await_tokio.md` | Async/await, Tokio runtime, futures |
| `02_restful_apis_web_frameworks.md` | Axum, routing, middleware, extractors |
| `03_postgresql_sqlx.md` | SQLx, migrations, transactions, idempotency |
| `04_error_handling_patterns.md` | thiserror, anyhow, status machines |
| `05_testing_strategies.md` | Unit, integration, mockall, wiremock, proptest |

### Advanced
| File | Topics |
|------|--------|
| `01_kafka_event_streaming.md` | rdkafka, producers, consumers, outbox pattern |
| `02_distributed_systems_patterns.md` | Circuit breaker, saga, tracing, health checks |
| `03_security_best_practices.md` | Validation, JWT, webhook verification, audit logs |
| `04_cloud_native_devops.md` | Docker, Kubernetes, CI/CD, Prometheus |
| `05_performance_optimization.md` | Criterion benchmarks, flamegraph, N+1 fixes, caching, concurrency |
| `06_payment_reconciliation.md` | Reconciliation engine, discrepancy detection, settlement matching |
| `07_production_incident_handling.md` | Structured logging, alerting, runbooks, post-mortems |

### Projects
| File | Description |
|------|-------------|
| `01_payment_gateway_mock.md` | Full Stripe-like gateway in Rust |
| `02_parking_payment_api.md` | Arrive-style parking payment system |
| `03_interview_prep.md` | Rust Q&A + payment domain + system design |

---

## Tech Stack Covered

| Technology | Where Covered |
|------------|---------------|
| Rust (async) | Basic → Intermediate |
| Axum (REST API) | Intermediate 02 |
| PostgreSQL + SQLx | Intermediate 03 |
| Kafka (rdkafka) | Advanced 01 |
| Redis | Advanced 02 |
| Docker + Kubernetes | Advanced 04 |
| CI/CD (GitHub Actions) | Advanced 04 |
| OpenTelemetry | Advanced 02 |
| Prometheus | Advanced 04 |

---

## Suggested Study Schedule

| Week | Focus |
|------|-------|
| Week 1 | All of `basic/` — get comfortable with Rust syntax and ownership |
| Week 2 | `intermediate/01` and `02` — async and REST APIs |
| Week 3 | `intermediate/03`, `04`, `05` — database, errors, testing |
| Week 4 | `advance/01` and `02` — Kafka and distributed patterns |
| Week 5 | `advance/03` and `04` — security and cloud/DevOps |
| Week 5b | `advance/05`, `06`, `07` — performance, reconciliation, incident handling |
| Week 6 | `project/01` — build the payment gateway mock |
| Week 7 | `project/02` — build the parking payment API |
| Week 8 | `project/03` — interview prep and mock interviews |

---

## JD Coverage

### Arrive JD Requirements
- ✅ Rust expertise — entire curriculum
- ✅ RESTful APIs — Intermediate 02
- ✅ Kafka — Advanced 01
- ✅ PostgreSQL — Intermediate 03
- ✅ Cloud native (Docker, K8s) — Advanced 04
- ✅ CI/CD — Advanced 04
- ✅ Security / secure-by-design — Advanced 03
- ✅ Payment domain knowledge — Projects 01, 02, Interview Prep
- ✅ Distributed systems — Advanced 02
- ✅ Monitoring / observability — Advanced 02, 04
# learn-rust-payments
