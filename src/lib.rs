#![cfg_attr(not(test), no_main)]
#![cfg_attr(not(test), no_std)]

#[cfg(not(test))]
extern crate alloc;

#[cfg(not(test))]
use alloc::{format, string::{String, ToString}, vec, vec::Vec};

#[cfg(test)]
use std::{format, string::{String, ToString}, vec::Vec};

#[cfg(not(test))]
use stylus_sdk::{
    alloy_primitives::U256,
    alloy_sol_types::sol,
    prelude::*,
};

#[cfg(test)]
use stylus_sdk::alloy_primitives::U256;

// Define the contract interface
#[cfg(not(test))]
sol! {
    error InvalidInput();
}

#[cfg(not(test))]
#[storage]
#[entrypoint]
pub struct StringsUtilsContract;

#[cfg(not(test))]
#[public]
impl StringsUtilsContract {
    /// Simple ping function for testing
    pub fn ping(&self) -> u32 {
        42
    }
}

/// Stylus Strings Utility Library
/// Reimplements OpenZeppelin's Strings.sol functionality in Rust

/// Converts a U256 value to its decimal string representation
/// Equivalent to OpenZeppelin's toString(uint256 value)
pub fn to_string(value: U256) -> String {
    if value.is_zero() {
        return "0".to_string();
    }
    
    let mut digits = Vec::new();
    let mut val = value;
    
    while !val.is_zero() {
        let remainder = val % U256::from(10);
        digits.push(remainder.to::<u8>() + b'0');
        val = val / U256::from(10);
    }
    
    digits.reverse();
    String::from_utf8(digits).expect("Valid ASCII digits")
}