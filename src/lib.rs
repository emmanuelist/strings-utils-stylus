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

/// Converts a U256 value to its hexadecimal string representation with "0x" prefix
/// Variable length (no leading zeros except for value 0)
/// Equivalent to OpenZeppelin's toHexString(uint256 value)
pub fn to_hex_string(value: U256) -> String {
    if value.is_zero() {
        return "0x0".to_string();
    }
    
    let mut hex_chars = Vec::new();
    let mut val = value;
    
    while !val.is_zero() {
        let remainder = (val % U256::from(16)).to::<u8>();
        let hex_char = if remainder < 10 {
            b'0' + remainder
        } else {
            b'a' + (remainder - 10)
        };
        hex_chars.push(hex_char);
        val = val / U256::from(16);
    }
    
    hex_chars.reverse();
    let hex_string = String::from_utf8(hex_chars).expect("Valid ASCII hex");
    format!("0x{}", hex_string)
}

/// Converts a U256 value to its hexadecimal string representation with "0x" prefix
/// Fixed length with leading zeros if necessary
/// Equivalent to OpenZeppelin's toHexString(uint256 value, uint256 length)
pub fn to_hex_string_fixed(value: U256, length: usize) -> String {
    if length == 0 {
        return "0x".to_string();
    }
    
    let mut hex_chars = Vec::with_capacity(length);
    let mut val = value;
    
    // Extract hex digits (in reverse order)
    for _ in 0..length {
        let remainder = (val % U256::from(16)).to::<u8>();
        let hex_char = if remainder < 10 {
            b'0' + remainder
        } else {
            b'a' + (remainder - 10)
        };
        hex_chars.push(hex_char);
        val = val / U256::from(16);
    }
    
    hex_chars.reverse();
    let hex_string = String::from_utf8(hex_chars).expect("Valid ASCII hex");
    format!("0x{}", hex_string)
}

/// Utility function to get the number of hex characters needed for a U256 value
pub fn hex_length(value: U256) -> usize {
    if value.is_zero() {
        return 1;
    }
    
    let mut len = 0;
    let mut val = value;
    while !val.is_zero() {
        len += 1;
        val = val / U256::from(16);
    }
    len
}