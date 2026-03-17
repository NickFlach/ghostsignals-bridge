use consciousness_core::kuramoto::Oscillator;
use ghostsignals_bridge::coupled::{run_simulation, CoupledConfig, Snapshot};
use rand::Rng;
use std::f32::consts::TAU;

fn make_oscillators(n: usize, seed: u64) -> Vec<Oscillator> {
    use rand::SeedableRng;
    let mut rng = rand::rngs::StdRng::seed_from_u64(seed);
    (0..n)
        .map(|_| {
            let phase = rng.gen::<f32>() * TAU;
            let freq = 1.0 + rng.gen::<f32>() * 0.5; // ω ∈ [1.0, 1.5]
            Oscillator::new(phase, freq)
        })
        .collect()
}

fn print_header(name: &str) {
    println!("\n{}", "=".repeat(60));
    println!("  {}", name);
    println!("{}", "=".repeat(60));
    println!("{:>6}  {:>8}  {:>10}  {:>8}", "Step", "r", "P_coh", "K_eff");
    println!("{:-<42}", "");
}

fn print_snapshots(snapshots: &[Snapshot]) {
    for s in snapshots {
        println!("{:>6}  {:>8.4}  {:>10.4}  {:>8.4}", s.step, s.order_r, s.price_coherent, s.k_effective);
    }
}

fn main() {
    let n = 10;
    let steps = 1000;
    let snapshot_steps = vec![0, 100, 250, 500, 1000];
    let seed = 42;

    // ── Experiment 1: Standard Kuramoto (fixed K=2.0) ──
    {
        let mut oscs = make_oscillators(n, seed);
        let config = CoupledConfig {
            k_base: 2.0,
            dt: 0.01,
            steps,
            market_mediated: false,
            ..Default::default()
        };
        let mut rng_fn = || 0.0f32;
        let snaps = run_simulation(&mut oscs, &config, &snapshot_steps, &mut rng_fn);
        print_header("Experiment 1: Standard Kuramoto (fixed K=2.0)");
        print_snapshots(&snaps);
    }

    // ── Experiment 2: Market-mediated Kuramoto ──
    {
        let mut oscs = make_oscillators(n, seed);
        let config = CoupledConfig {
            k_base: 4.0,  // Higher base to compensate for market scaling
            dt: 0.01,
            steps,
            market_mediated: true,
            market_b: 5.0,  // Higher liquidity = less price impact
            trade_scale: 0.3,
            noise_amplitude: 0.0,
        };
        let mut rng_fn = || 0.0f32;
        let snaps = run_simulation(&mut oscs, &config, &snapshot_steps, &mut rng_fn);
        print_header("Experiment 2: Market-mediated Kuramoto (K = 2.0 × P_coherent)");
        print_snapshots(&snaps);
    }

    // ── Experiment 3: Market-mediated with noise ──
    {
        let mut oscs = make_oscillators(n, seed);
        let config = CoupledConfig {
            k_base: 4.0,
            dt: 0.01,
            steps,
            market_mediated: true,
            market_b: 5.0,
            trade_scale: 0.3,
            noise_amplitude: 1.0,
        };
        use rand::SeedableRng;
        let mut rng = rand::rngs::StdRng::seed_from_u64(123);
        let mut rng_fn = move || rng.gen_range(-1.0f32..1.0f32);
        let snaps = run_simulation(&mut oscs, &config, &snapshot_steps, &mut rng_fn);
        print_header("Experiment 3: Market-mediated with noise (amplitude=2.0)");
        print_snapshots(&snaps);
    }

    println!("\n✓ All experiments complete.");
    println!("\nKey insight: The market creates a feedback loop —");
    println!("  high coherence → buy 'coherent' → P rises → K increases → MORE coherence");
    println!("  perturbation → buy 'incoherent' → P drops → K decreases → explore freely");
}
