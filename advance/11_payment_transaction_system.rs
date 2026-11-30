// Java: PaymentTransaction.java, BankFindTotalSumByAccountTypeOrCustomerWise.java,
//       UserWithMaxTotalTransactionAmountPerDay.java, TransactionRollbackCodeReview.java,
//       ValidateCreditCardNumberAndMapProperty.java, CardTypeDetector.java
// Rust: a mini payment system with account types, groupBy, rollback simulation,
//       Luhn validation — all patterns used in Rust fintech backends.

use std::collections::HashMap;

// ---------- Domain types ----------
#[derive(Debug, Clone, PartialEq)]
enum AccountType { Savings, Current, Investment }

#[derive(Debug, Clone, PartialEq)]
enum TxStatus { Success, Failed, Rolledback }

#[derive(Debug, Clone)]
struct Transaction {
    id:       u64,
    user:     &'static str,
    account:  AccountType,
    amount:   i64,     // positive = credit, negative = debit
    day:      &'static str,
    status:   TxStatus,
}

fn sample_transactions() -> Vec<Transaction> {
    vec![
        Transaction { id: 1, user: "Alice", account: AccountType::Savings,    amount:  5000, day: "2024-01-01", status: TxStatus::Success },
        Transaction { id: 2, user: "Alice", account: AccountType::Savings,    amount: -2000, day: "2024-01-01", status: TxStatus::Success },
        Transaction { id: 3, user: "Bob",   account: AccountType::Current,    amount:  8000, day: "2024-01-01", status: TxStatus::Success },
        Transaction { id: 4, user: "Bob",   account: AccountType::Current,    amount: -3000, day: "2024-01-01", status: TxStatus::Rolledback },
        Transaction { id: 5, user: "Carol", account: AccountType::Investment, amount: 15000, day: "2024-01-02", status: TxStatus::Success },
        Transaction { id: 6, user: "Alice", account: AccountType::Savings,    amount:  1000, day: "2024-01-02", status: TxStatus::Success },
        Transaction { id: 7, user: "Bob",   account: AccountType::Current,    amount:  4000, day: "2024-01-02", status: TxStatus::Failed },
        Transaction { id: 8, user: "Carol", account: AccountType::Investment, amount: -5000, day: "2024-01-02", status: TxStatus::Success },
    ]
}

// ---------- 1. Total sum by AccountType (Java: BankFindTotalSumByAccountType) ----------
fn sum_by_account_type(txns: &[Transaction]) -> HashMap<String, i64> {
    let mut map: HashMap<String, i64> = HashMap::new();
    for t in txns.iter().filter(|t| t.status == TxStatus::Success) {
        *map.entry(format!("{:?}", t.account)).or_insert(0) += t.amount;
    }
    map
}

// ---------- 2. Total sum by Customer (Java: ...CustomerWise) ----------
fn sum_by_customer(txns: &[Transaction]) -> HashMap<&str, i64> {
    let mut map: HashMap<&str, i64> = HashMap::new();
    for t in txns.iter().filter(|t| t.status == TxStatus::Success) {
        *map.entry(t.user).or_insert(0) += t.amount;
    }
    map
}

// ---------- 3. User with max transaction amount per day ----------
fn max_user_per_day<'a>(txns: &'a [Transaction]) -> HashMap<&'a str, (&'a str, i64)> {
    let mut by_day: HashMap<&str, HashMap<&str, i64>> = HashMap::new();
    for t in txns.iter().filter(|t| t.status == TxStatus::Success && t.amount > 0) {
        *by_day.entry(t.day).or_default().entry(t.user).or_insert(0) += t.amount;
    }
    by_day.into_iter().filter_map(|(day, users)| {
        users.into_iter().max_by_key(|(_, v)| *v).map(|(user, total)| (day, (user, total)))
    }).collect()
}

// ---------- 4. Rollback simulation ----------
struct TransactionLedger {
    committed: Vec<Transaction>,
    pending:   Vec<Transaction>,
}

impl TransactionLedger {
    fn new() -> Self { TransactionLedger { committed: Vec::new(), pending: Vec::new() } }

    fn begin(&mut self, tx: Transaction) {
        println!("  BEGIN tx-{}", tx.id);
        self.pending.push(tx);
    }

    fn commit(&mut self) {
        for mut t in self.pending.drain(..) {
            t.status = TxStatus::Success;
            println!("  COMMIT tx-{}", t.id);
            self.committed.push(t);
        }
    }

    fn rollback(&mut self) {
        for mut t in self.pending.drain(..) {
            t.status = TxStatus::Rolledback;
            println!("  ROLLBACK tx-{}", t.id);
            self.committed.push(t);
        }
    }

    fn balance(&self) -> i64 {
        self.committed.iter()
            .filter(|t| t.status == TxStatus::Success)
            .map(|t| t.amount)
            .sum()
    }
}

// ---------- 5. Luhn + card type validation ----------
fn luhn_check(number: &str) -> bool {
    let digits: Vec<u32> = number.chars().filter(|c| c.is_ascii_digit())
        .filter_map(|c| c.to_digit(10)).collect();
    if digits.len() < 2 { return false; }
    let sum: u32 = digits.iter().rev().enumerate().map(|(i, &d)| {
        if i % 2 == 1 { let x = d * 2; if x > 9 { x - 9 } else { x } }
        else { d }
    }).sum();
    sum % 10 == 0
}

fn card_type(n: &str) -> &'static str {
    let n = &n.replace(' ', "");
    if n.starts_with('4') && (n.len() == 13 || n.len() == 16)           { return "Visa"; }
    if n[..2].parse::<u8>().map(|d| (51..=55).contains(&d)).unwrap_or(false) && n.len() == 16 { return "MasterCard"; }
    if (n.starts_with("34") || n.starts_with("37")) && n.len() == 15    { return "Amex"; }
    if n.starts_with("6011") && n.len() == 16                           { return "Discover"; }
    "Unknown"
}

fn main() {
    let txns = sample_transactions();

    println!("1. Sum by Account Type (success only):");
    let mut s1: Vec<_> = sum_by_account_type(&txns).into_iter().collect();
    s1.sort_by_key(|(k, _)| k.clone());
    for (t, v) in &s1 { println!("   {:12} = {}", t, v); }

    println!("\n2. Sum by Customer (success only):");
    let mut s2: Vec<_> = sum_by_customer(&txns).into_iter().collect();
    s2.sort_by_key(|(k, _)| *k);
    for (u, v) in &s2 { println!("   {:8} = {}", u, v); }

    println!("\n3. User with Max Credit per Day:");
    let mut s3: Vec<_> = max_user_per_day(&txns).into_iter().collect();
    s3.sort_by_key(|(d, _)| *d);
    for (d, (u, v)) in &s3 { println!("   {} -> {} ({})", d, u, v); }

    println!("\n4. Transaction Ledger with Rollback:");
    let mut ledger = TransactionLedger::new();
    ledger.begin(Transaction { id: 100, user: "Dave", account: AccountType::Savings,
        amount: 2000, day: "2024-01-03", status: TxStatus::Success });
    ledger.begin(Transaction { id: 101, user: "Dave", account: AccountType::Savings,
        amount: -500, day: "2024-01-03", status: TxStatus::Success });
    ledger.commit();
    println!("  Balance after commit: {}", ledger.balance());

    ledger.begin(Transaction { id: 102, user: "Dave", account: AccountType::Savings,
        amount: -9999, day: "2024-01-03", status: TxStatus::Success });
    ledger.rollback();
    println!("  Balance after rollback: {}", ledger.balance());

    println!("\n5. Card Validation (Luhn):");
    for card in ["4111111111111111", "5500005555555559", "371449635398431", "1234567890123456"] {
        println!("   {} | type={:12} | luhn={}", card, card_type(card), luhn_check(card));
    }
}
