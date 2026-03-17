//! Coupled system: Kuramoto oscillators + LMSR prediction market co-evolution.
//!
//! The market price P_coherent modulates coupling strength:
//!   K(t) = K_base × P_coherent(t)
//!
//! After each physics step, agents trade based on observed coherence r:
//!   r > 0.5 → buy "coherent", r < 0.5 → buy "incoherent"
//!   Trade size ∝ |r - 0.5|

use consciousness_core::kuramoto::{KuramotoModel, Oscillator};
use crate::lmsr::LmsrMarket;

/// Snapshot of system state at a point in time.
#[derive(Debug, Clone)]
pub struct Snapshot {
    pub step: usize,
    pub order_r: f32,
    pub mean_phase: f32,
    pub price_coherent: f32,
    pub k_effective: f32,
}

/// Configuration for a coupled simulation run.
#[derive(Debug, Clone)]
pub struct CoupledConfig {
    pub k_base: f32,
    pub dt: f32,
    pub steps: usize,
    pub market_b: f32,
    /// Trade intensity: how much agents trade per step
    pub trade_scale: f32,
    /// Whether to use market-mediated coupling (false = fixed K)
    pub market_mediated: bool,
    /// Noise amplitude (random phase perturbation per step)
    pub noise_amplitude: f32,
}

impl Default for CoupledConfig {
    fn default() -> Self {
        Self {
            k_base: 2.0,
            dt: 0.01,
            steps: 1000,
            market_b: 2.0,
            trade_scale: 0.5,
            market_mediated: true,
            noise_amplitude: 0.0,
        }
    }
}

/// Run the coupled Kuramoto + LMSR simulation.
///
/// Returns snapshots at requested steps.
pub fn run_simulation(
    oscillators: &mut [Oscillator],
    config: &CoupledConfig,
    snapshot_steps: &[usize],
    rng: &mut impl FnMut() -> f32, // returns uniform [-1, 1]
) -> Vec<Snapshot> {
    let n = oscillators.len() as f32;
    let mut market = LmsrMarket::new(config.market_b);
    let mut snapshots = Vec::new();

    for step in 0..=config.steps {
        // Compute order parameter
        let order = KuramotoModel::order_parameter(oscillators);
        let k_eff = if config.market_mediated {
            config.k_base * market.price_coherent()
        } else {
            config.k_base
        };

        // Record snapshot if requested
        if snapshot_steps.contains(&step) {
            snapshots.push(Snapshot {
                step,
                order_r: order.r,
                mean_phase: order.psi,
                price_coherent: market.price_coherent(),
                k_effective: k_eff,
            });
        }

        if step == config.steps {
            break;
        }

        // Kuramoto mean-field step for each oscillator
        // dθᵢ/dt = ωᵢ + K(P)·r·sin(ψ - θᵢ)
        for osc in oscillators.iter_mut() {
            let coupling = k_eff * order.r * (order.psi - osc.phase).sin();
            osc.phase += (osc.frequency + coupling) * config.dt;

            // Add noise if configured
            if config.noise_amplitude > 0.0 {
                osc.phase += config.noise_amplitude * rng() * config.dt;
            }
        }

        // Agents trade in the market based on observed coherence
        if config.market_mediated {
            let trade_amount = config.trade_scale * (order.r - 0.5).abs() / n;
            if order.r > 0.5 {
                // Agents collectively buy "coherent"
                market.trade(0, trade_amount);
            } else {
                // Agents collectively buy "incoherent"
                market.trade(1, trade_amount);
            }
        }
    }

    snapshots
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    fn make_oscillators(n: usize) -> Vec<Oscillator> {
        (0..n)
            .map(|i| {
                let phase = TAU * i as f32 / n as f32;
                let freq = 1.0 + 0.1 * i as f32;
                Oscillator::new(phase, freq)
            })
            .collect()
    }

    #[test]
    fn simulation_returns_correct_snapshots() {
        let mut oscs = make_oscillators(5);
        let config = CoupledConfig {
            steps: 100,
            market_mediated: false,
            ..Default::default()
        };
        let mut rng = || 0.0f32;
        let snaps = run_simulation(&mut oscs, &config, &[0, 50, 100], &mut rng);
        assert_eq!(snaps.len(), 3);
        assert_eq!(snaps[0].step, 0);
        assert_eq!(snaps[1].step, 50);
        assert_eq!(snaps[2].step, 100);
    }

    #[test]
    fn market_mediated_changes_price() {
        let mut oscs = make_oscillators(5);
        let config = CoupledConfig {
            steps: 100,
            market_mediated: true,
            ..Default::default()
        };
        let mut rng = || 0.0f32;
        let snaps = run_simulation(&mut oscs, &config, &[0, 100], &mut rng);
        // Price should have moved from 0.5
        assert!((snaps[1].price_coherent - 0.5).abs() > 0.001,
            "price should change, got {}", snaps[1].price_coherent);
    }
}
