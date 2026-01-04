use std::sync::atomic::{AtomicU64, Ordering};

pub struct Metrics {
    transactions_submitted: AtomicU64,
    transactions_successful: AtomicU64,
    transactions_failed: AtomicU64,
}

impl Metrics {
    pub fn new() -> Self {
        Self {
            transactions_submitted: AtomicU64::new(0),
            transactions_successful: AtomicU64::new(0),
            transactions_failed: AtomicU64::new(0),
        }
    }

    pub fn record_submission(&self) {
        self.transactions_submitted.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_success(&self) {
        self.transactions_successful.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_failure(&self) {
        self.transactions_failed.fetch_add(1, Ordering::Relaxed);
    }

    pub fn export_prometheus(&self) -> String {
        format!(
            "# HELP shadowpay_relayer_transactions_submitted Total transactions submitted\n\
             # TYPE shadowpay_relayer_transactions_submitted counter\n\
             shadowpay_relayer_transactions_submitted {}\n\
             # HELP shadowpay_relayer_transactions_successful Total successful transactions\n\
             # TYPE shadowpay_relayer_transactions_successful counter\n\
             shadowpay_relayer_transactions_successful {}\n\
             # HELP shadowpay_relayer_transactions_failed Total failed transactions\n\
             # TYPE shadowpay_relayer_transactions_failed counter\n\
             shadowpay_relayer_transactions_failed {}\n",
            self.transactions_submitted.load(Ordering::Relaxed),
            self.transactions_successful.load(Ordering::Relaxed),
            self.transactions_failed.load(Ordering::Relaxed),
        )
    }
}
