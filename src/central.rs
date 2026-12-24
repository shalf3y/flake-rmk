//! Left half: scans its own keys, runs the keymap and talks to the host.

#![no_main]
#![no_std]

use rmk::macros::rmk_central;

#[rmk_central]
mod keyboard_central {}
