# Implied Volatility Calculation & Stochastic Margin Risk Modelling

This was completed as part of a university assessment involving creating a hypothetical fuel hedging program for Qantas airlines.

The code in this repository does 2 things:

* Calculates the implied volatility of the 6-month Brent crude oil option surface, using the implied cost of carry from the forward curve in the Brent futures market as the rate of return and a drift parameter of 0.0 (for risk-neutral pricing)
* Runs a Monte Carlo simulation with a GBM (geometric Brownian motion) function to simulate price movements under 3 volatility regimes. This is used to determine the average frequency and intensity of liquidity injections required due to margin calls over a 6-month period of holding the available futures contracts.

## Why was Rust used?

* Because I like the language and want to use it more. Python or Excel would have sufficed.
* The speed also helps, since we're doing 1 million iterations in the Monte Carlo simulation.

## Inputs

* 6-month maturity Brent futures price: $88.90
* Brent spot price (at $S_T$): $84.20
* 6-month Brent call option surface:
  * $80 strike @ $9.60
  * $85 strike @ $7.80
  * $90 strike @ $6.10
  * $95 strike @ $4.80
* The implied cost of carry (10.86%) from the Brent futures market was used as the $r$ input for the black-scholes calculations. In combination with a drift parameter of 0.0, this ensures a risk neutral basis for evaluating the implied volatility of the options surface.
* An initial margin ratio of 10%, with a maintenance level of 75% initial, was assumed for modelling margin calls.
* 126 was used as the NUM_STEPS input for stochastic modelling, to represent 6 months worth of active trading days.

## Outputs

```
Calculating option surface implied volatility

Implied vol. for 80.0 strike call: 0.18072887
Implied vol. for 85.0 strike call: 0.2485863
Implied vol. for 90.0 strike call: 0.2769593
Implied vol. for 95.0 strike call: 0.29902354

Calculating margin call risk under volatility regimes

Vol. regime: 0.18. Average margin calls over 6mo: 2.791109. Avg. max liquidity injection needed for maintenance: 2.608483497877376
Vol. regime: 0.25. Average margin calls over 6mo: 3.712623. Avg. max liquidity injection needed for maintenance: 3.2142260966345537
Vol. regime: 0.42. Average margin calls over 6mo: 5.355474. Avg. max liquidity injection needed for maintenance: 4.772521219421112
```

Note that outputs will vary slightly between each run due to the random nature of geometric Brownian motion functions being used to simulate price movements.

## How to run

* [Install `cargo` and `rust`](https://doc.rust-lang.org/cargo/getting-started/installation.html)
* Clone this repository
* Open the repository folder in a terminal and run `cargo run`.
* If you want the compiled version with optimisations: `cargo build --release && cargo run --release`. I can't guaruntee this will work on Windows or MacOS, it has only been tested on Ubuntu.