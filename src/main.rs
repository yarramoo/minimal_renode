#![no_std]
#![no_main]

use panic_halt as _;
use cortex_m_rt::entry;

// USART2 registers for STM32F4
const USART2_BASE: usize = 0x4000_4400;
const USART_SR: usize = USART2_BASE + 0x00;  // Status register
const USART_DR: usize = USART2_BASE + 0x04;  // Data register

fn uart_putc(c: u8) {
    unsafe {
        // Wait for TXE (transmit data register empty)
        while (*(USART_SR as *const u32) & (1 << 7)) == 0 {}
        // Write character
        *(USART_DR as *mut u32) = c as u32;
    }
}

fn uart_puts(s: &str) {
    for byte in s.bytes() {
        uart_putc(byte);
    }
}

#[entry]
fn main() -> ! {
    uart_puts("Hello World from STM32 Rust!\r\n");
    
    loop {
        cortex_m::asm::nop();
    }
}