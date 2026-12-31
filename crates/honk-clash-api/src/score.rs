use honk_group::group::{ScoreBudgetCounters, ScoreVerificationCounters};

pub(crate) fn counters(counters: ScoreVerificationCounters) -> serde_json::Value {
    serde_json::json!({
        "provisionalSelections": counters.provisional_selections,
        "usableSelections": counters.usable_selections,
        "validationSelections": counters.validation_selections,
    })
}

pub(crate) fn budget(value: ScoreBudgetCounters) -> serde_json::Value {
    serde_json::json!({
        "businessStarts": value.business_starts,
        "sources": { "cold": value.cold_trial_starts, "periodic": value.periodic_trial_starts, "recovery": value.recovery_starts },
        "trialStarts": value.trial_starts,
        "reserved": value.reserved,
        "spent": value.spent,
        "budgetBlocked": value.budget_blocked,
        "inFlightBlocked": value.in_flight_blocked,
        "refunded": value.refunded,
        "expired": value.expired,
        "coldAllowance": value.cold_allowance,
        "coldAvailable": value.cold_available,
        "earnedAvailable": value.earned_available,
        "earningPeriod": value.earning_period,
        "scopes": value.scopes,
        "trialSuccess": value.trial_success,
        "trialFailure": value.trial_failure,
        "trialCancelled": value.trial_cancelled,
        "trialSetupHistogram": value.trial_setup_histogram,
        "trialSetupMillis": value.trial_setup_millis,
        "trialElapsedMillis": value.trial_elapsed_millis,
    })
}
