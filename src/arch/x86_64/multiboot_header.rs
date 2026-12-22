#![feature(lang_items, core_intrinsics, rustc_private)]
#![allow(internal_features)]

#![no_std]
#![no_main]

core::arch::global_asm! (
    r"
.section .multiboot_header
header_start:
    .long 0xe85250d6                /*  magic number (multiboot 2) */
    .long 0                         /* architecture 0 (protected mode i386) */
    .long header_end - header_start /* header length */
    /* checksum */
    .long (0x100000000 - (0xe85250d6 + 0 + (header_end - header_start)))

    /* insert optional multiboot tags here */

    /* required end tag */
    .word 0    /* type */
    .word 0    /* flags */
    .long 8    /* size */
header_end:    
    "
);

// Pull in the system libc library for what crt0.o likely requires.
#[cfg(not(windows))]
extern crate libc;

#[unsafe(no_mangle)] // ensure that this symbol is included in the output as `main`
extern "C" fn main(_argc: c_int, _argv: *const *const c_char) -> c_int {
    0
}

use core::ffi::{c_char, c_int};
use core::panic::PanicInfo;

// These functions are used by the compiler, but not for an empty program like this.
// They are normally provided by `std`.
#[lang = "eh_personality"]
fn rust_eh_personality() {}
#[panic_handler]
fn panic_handler(_info: &PanicInfo) -> ! { core::intrinsics::abort() }