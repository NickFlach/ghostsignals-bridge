//! Logarithmic Market Scoring Rule (LMSR) prediction market.
//!
//! Two outcomes: "coherent" (index 0) and "incoherent" (index 1).
//!
//! Cost function: C(q) = b × ln(Σ exp(qᵢ/b))
//! Price:         P(i) = exp(qᵢ/b) / Σ exp(qⱼ/b)
//! Trade cost:    C(q_new) - C(q_old)

/// LMSR market maker with two outcomes.
#[derive(Debug, Clone)]
pub struct LmsrMarket {
    /// Liquidity parameter — higher = more liquid, less price impact per trade
    pub b: f32,
    /// Outstanding quantity for each outcome: [coherent, incoherent]
    pub q: [f32; 2],
}

impl LmsrMarket {
    pub fn new(b: f32) -> Self {
        Self { b, q: [0.0, 0.0] }
    }

    /// Cost function: C(q) = b × ln(exp(q0/b) + exp(q1/b))
    fn cost(&self, q: &[f32; 2]) -> f32 {
        // For numerical stability, use log-sum-exp trick
        let max_q = q[0].max(q[1]);
        let sum = ((q[0] - max_q) / self.b).exp() + ((q[1] - max_q) / self.b).exp();
        self.b * sum.ln() + max_q
    }

    /// Price of outcome i: P(i) = exp(qᵢ/b) / Σ exp(qⱼ/b)
    pub fn price(&self, outcome: usize) -> f32 {
        let max_q = self.q[0].max(self.q[1]);
        let e0 = ((self.q[0] - max_q) / self.b).exp();
        let e1 = ((self.q[1] - max_q) / self.b).exp();
        let denom = e0 + e1;
        if outcome == 0 { e0 / denom } else { e1 / denom }
    }

    /// Price of "coherent" outcome.
    pub fn price_coherent(&self) -> f32 {
        self.price(0)
    }

    /// Price of "incoherent" outcome.
    pub fn price_incoherent(&self) -> f32 {
        self.price(1)
    }

    /// Execute a trade: buy `amount` shares of `outcome`.
    /// Returns the cost of the trade (can be negative for sells).
    pub fn trade(&mut self, outcome: usize, amount: f32) -> f32 {
        let old_cost = self.cost(&self.q);
        let mut new_q = self.q;
        new_q[outcome] += amount;
        let new_cost = self.cost(&new_q);
        self.q = new_q;
        new_cost - old_cost
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_prices_equal() {
        let m = LmsrMarket::new(1.0);
        let p0 = m.price_coherent();
        let p1 = m.price_incoherent();
        assert!((p0 - 0.5).abs() < 1e-5);
        assert!((p1 - 0.5).abs() < 1e-5);
    }

    #[test]
    fn prices_sum_to_one() {
        let mut m = LmsrMarket::new(2.0);
        m.trade(0, 3.0);
        m.trade(1, 1.0);
        let sum = m.price_coherent() + m.price_incoherent();
        assert!((sum - 1.0).abs() < 1e-5, "prices should sum to 1, got {}", sum);
    }

    #[test]
    fn buying_increases_price() {
        let mut m = LmsrMarket::new(1.0);
        let before = m.price_coherent();
        m.trade(0, 1.0);
        let after = m.price_coherent();
        assert!(after > before, "buying should increase price: {} → {}", before, after);
    }

    #[test]
    fn trade_cost_positive_for_buys() {
        let mut m = LmsrMarket::new(1.0);
        let cost = m.trade(0, 1.0);
        assert!(cost > 0.0, "buying should cost money, got {}", cost);
    }
}
