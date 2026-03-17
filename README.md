# ghostsignals-bridge

**Market-mediated Kuramoto coupling**: prediction market prices as adaptive coupling coefficients in an oscillator network.

## The Idea

Standard Kuramoto model uses a fixed coupling constant K. What if K were set by a prediction market?

```
K(t) = K_base × P_market(t)
```

An LMSR (Logarithmic Market Scoring Rule) market trades on "will the swarm stay coherent?" Agents observe the order parameter r and trade accordingly:
- r > 0.5 → buy "coherent" → price rises → K increases → stronger sync
- r < 0.5 → buy "incoherent" → price drops → K decreases → agents explore

This creates an **adaptive coupling controller** via market dynamics.

## The Feedback Loop

The market creates two regimes:

1. **Positive feedback**: coherence → confidence → stronger coupling → more coherence
2. **Recovery**: perturbation → doubt → weaker coupling → independent exploration → escape bad attractors

Fixed-K systems can get stuck. Market-mediated systems can *adapt*.

## Running

```bash
cargo run
```

Runs three experiments comparing fixed vs. market-mediated vs. noisy market-mediated coupling.

## Dependencies

- `consciousness-core` — Kuramoto oscillator model (Oscillator, OrderParameter, etc.)
- `rand` — random number generation for initial conditions and noise
