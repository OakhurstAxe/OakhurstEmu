use crate::m6502_alu::M6502AluOp::Decrement;



#[derive(Default, Clone, Copy)]
pub struct M6502Alu {
    pub accumulator: u8,
    pub data: u8,
    pub carry_in: bool,
    pub result: u8,
    pub carry_out: bool,
    pub overflow: bool,
    pub negative: bool,
    pub zero: bool,
}

pub enum M6502AluOp {
    Pass,
    Add,
    Subtract,
    Compare,
    And,
    Or,
    Xor,
    ShiftLeft,
    RotateLeft,
    ShiftRight,
    RotateRight,
    Increment,
    Decrement,
}

impl M6502Alu {

    pub fn new() -> Self {
        M6502Alu {
            accumulator: 0,
            data: 0,
            carry_in: false,
            result: 0,
            carry_out: false,
            overflow: false,
            negative: false,
            zero: false,
        }
    }

    pub fn set_inputs(&mut self, accumulator: u8, data: u8, carry_in: bool) {
        self.accumulator = accumulator;
        self.data = data;
        self.carry_in = carry_in;
    }

    pub fn execute(&mut self, op: M6502AluOp) {

        let subtracting: bool = matches!(op, M6502AluOp::Subtract | M6502AluOp::Compare);

        let mut second: u8 = 
            match op {
                M6502AluOp::Add => {
                    self.data
                },
                M6502AluOp::Decrement => {
                    0xFF
                },
                _ => 0,
            };
        if subtracting {
            second = !self.data;
        }

        let first_carry: bool =
            match op {
                M6502AluOp::Add | M6502AluOp::Subtract => {
                    self.carry_in
                },
                M6502AluOp::Compare | M6502AluOp::Increment => {
                    true
                },
                _ => false,
            };

        let sum: u16 = (self.accumulator as u16).wrapping_add(second as u16).wrapping_add(first_carry as u16);

        self.result = 
            match op {
                M6502AluOp::Pass => {
                    self.accumulator
                },
                M6502AluOp::And => {
                    self.accumulator & self.data
                },
                M6502AluOp::Or => {
                    self.accumulator | self.data
                },
                M6502AluOp::Xor => {
                    self.accumulator ^ self.data
                },
                M6502AluOp::ShiftLeft => {
                    self.accumulator << 1
                },
                M6502AluOp::RotateLeft => {
                    (self.accumulator << 1) + (self.carry_in as u8)
                },
                M6502AluOp::ShiftRight => {
                    self.accumulator >> 1
                },
                M6502AluOp::RotateRight => {
                    (self.accumulator >> 1) + ((self.carry_in as u8) << 7)
                },
                _ => sum as u8
            };

        self.carry_out = 
            match op {
                M6502AluOp::ShiftLeft | M6502AluOp::RotateLeft => {
                    self.accumulator & 0x80 != 0
                },
                M6502AluOp::ShiftRight | M6502AluOp::RotateRight => {
                    self.accumulator & 0x01 != 0
                },
                _ => (sum & 0x0100) != 0
            };

        self.overflow = (self.accumulator & 0x80 == second & 0x80) &&
            (sum as u8 & 0x80 != self.accumulator & 0x80);

        self.negative = self.result & 0x80 != 0;
        self.zero = self.result == 0;

    }
}

