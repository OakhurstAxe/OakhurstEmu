
pub mod base_cpu;
pub mod m6502;
pub mod m6502_address;
pub mod m6502_alu;
pub mod m6502_opcodes;
pub mod m6502_opcode_ticks;
pub mod m68000;
pub mod m68000_address;
pub mod m68000_opcodes;
pub mod prelude;

#[cfg(test)]
pub mod m6502opcode_tests;
#[cfg(test)]
pub mod m6502_tests;
#[cfg(test)]
pub mod nes6502_tests;