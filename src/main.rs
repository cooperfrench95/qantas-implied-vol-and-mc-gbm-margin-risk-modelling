#![allow(non_snake_case)]

use RustQuant::{
    prelude::StochasticProcess, prelude::StochasticProcessConfig,
    stochastics::GeometricBrownianMotion,
};
use blackscholes::{ImpliedVolatility, Inputs, OptionType::Call};

struct CallOption {
    strike: f32,
    expiry: f32,
    premium: f32,
}

struct MarginCallData {
    maxCashOutlay: f64,
    numMarginCalls: f64,
}

const CURRENT_SPOT: f32 = 84.20;
const CARRY_COST: f32 = 0.1086; // 10.86%
const SIX_MONTH_FORWARD_PRICE: f64 = 88.9;
const INITIAL_MARGIN_RATIO: f64 = 0.1;
const MAINTENANCE_MARGIN_RATIO: f64 = 0.075;
const INITIAL_MARGIN: f64 = INITIAL_MARGIN_RATIO * SIX_MONTH_FORWARD_PRICE;
const MAINTENANCE_MARGIN: f64 = MAINTENANCE_MARGIN_RATIO * SIX_MONTH_FORWARD_PRICE;
const NUM_SIMULATIONS: usize = 1_000_000; // 1 million independent simulations
const NUM_STEPS: usize = 126; // 252 trading days in 2026, this is half that

fn getImpliedVol(option: CallOption) {
    let inputs = Inputs::new(
        Call,
        CURRENT_SPOT,
        option.strike,
        Some(option.premium),
        CARRY_COST,
        0.0,
        option.expiry,
        None,
    );

    let answer = inputs.calc_iv(0.0001).unwrap();

    println!(
        "Implied vol. for {:?} strike call: {:?}",
        option.strike, answer
    )
}

fn calcImpliedVolatilityOfOptionSurface() {
    println!("Calculating option surface implied volatility\n");
    let options = [
        CallOption {
            strike: 80f32,
            expiry: 0.5,
            premium: 9.6,
        },
        CallOption {
            strike: 85f32,
            expiry: 0.5,
            premium: 7.8,
        },
        CallOption {
            strike: 90f32,
            expiry: 0.5,
            premium: 6.1,
        },
        CallOption {
            strike: 95f32,
            expiry: 0.5,
            premium: 4.8,
        },
    ];

    for op in options {
        getImpliedVol(op);
    }
}

fn getMarginCalls(volRegime: f64) {
    let gbm = GeometricBrownianMotion::new(0.0, volRegime);
    let config = StochasticProcessConfig::new(
        SIX_MONTH_FORWARD_PRICE,
        0.0,
        0.5,
        NUM_STEPS,
        NUM_SIMULATIONS,
        true,
    );
    // Euler maruyama is just what the standard implementation of GBM is called
    let monteoCarloSims = gbm.euler_maruyama(&config);

    let mut marginCallResults: Vec<MarginCallData> = Vec::with_capacity(NUM_SIMULATIONS);
    for sim in monteoCarloSims.paths {
        let mut marginAccountBalance = INITIAL_MARGIN;
        let mut prev_price = SIX_MONTH_FORWARD_PRICE;
        let mut additionalCashPutForward: Vec<f64> = Vec::with_capacity(NUM_SIMULATIONS);
        for (index, trading_day_price_outcome) in sim.iter().enumerate() {
            // First entry nothing happens, total entries is n+1
            if index == 0 {
                continue;
            }

            let price_change = prev_price - trading_day_price_outcome;
            prev_price = *trading_day_price_outcome;
            marginAccountBalance += price_change;
            // Margin call
            if marginAccountBalance < MAINTENANCE_MARGIN {
                // Required to refill to initial, not just maintenance margin
                let marginRefillRequired = INITIAL_MARGIN - marginAccountBalance;
                additionalCashPutForward.push(marginRefillRequired);
                marginAccountBalance = INITIAL_MARGIN;
            } else {
                additionalCashPutForward.push(0f64);
            }
        }

        let mut numMarginCalls: usize = 0;
        let mut largestCashOutlay: f64 = 0.0;
        for cashOutlay in additionalCashPutForward {
            if cashOutlay > 0.0 {
                numMarginCalls += 1;
            }
            if cashOutlay > largestCashOutlay {
                largestCashOutlay = cashOutlay
            }
        }

        let data = MarginCallData {
            maxCashOutlay: largestCashOutlay,
            numMarginCalls: numMarginCalls as f64,
        };
        marginCallResults.push(data);
    }

    // Take the average number of margin call events per simulation and average max cash injection needed to maintain margin
    let mut sumNumMarginCalls: f64 = 0.0;
    let mut sumMaxCashOutlay: f64 = 0.0;
    for sim in marginCallResults {
        sumNumMarginCalls += sim.numMarginCalls;
        sumMaxCashOutlay += sim.maxCashOutlay;
    }

    println!(
        "Vol. regime: {:?}. Average margin calls over 6mo: {:?}. Avg. max liquidity injection needed for maintenance: {:?}",
        volRegime,
        sumNumMarginCalls / NUM_SIMULATIONS as f64,
        sumMaxCashOutlay / NUM_SIMULATIONS as f64
    )
}

fn calcMarginCallRiskForVolRegimes() {
    println!("\nCalculating margin call risk under volatility regimes\n");
    let volRegimes = [0.18, 0.25, 0.42];
    for regime in volRegimes {
        getMarginCalls(regime);
    }
}
fn main() {
    calcImpliedVolatilityOfOptionSurface();
    calcMarginCallRiskForVolRegimes();
}
