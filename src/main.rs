#![allow(non_snake_case)]

use blackscholes::{ImpliedVolatility, Inputs, OptionType::Call};

struct CallOption {
    strike: f32,
    expiry: f32,
    premium: f32,
}

const CURRENT_SPOT: f32 = 84.20;
const CARRY_COST: f32 = 0.1086; // 10.86%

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

fn calcMarginCallLikelihoodForVolatilityRegimes() {}

fn main() {
    calcImpliedVolatilityOfOptionSurface();
}
