use arcis::prelude::*;

/// A confidential computation for credit scoring using OCCR-like logic
#[confidential]
fn compute_occr_score(
    wallet_age_months: mu64,
    late_repayments: mu64,
    high_ltv_flags: mu64,
    tx_volume_score: mu64,
) -> mu64 {
    let base = mu64::from(100);

    let penalty_late = late_repayments * mu64::from(5);
    let penalty_ltv = high_ltv_flags * mu64::from(10);
    let bonus_age = wallet_age_months / mu64::from(3);

    let mut score = base - penalty_late - penalty_ltv + bonus_age + tx_volume_score;

    score = score.min(mu64::from(100));
    score = score.max(mu64::from(0));
    score
}
