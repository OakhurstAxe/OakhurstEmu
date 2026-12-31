
#[derive(Default, Clone, Copy)]
pub struct M6502Alu {
    pub accumulator: u8,
    pub data: u8,
    pub carry_in: bool,
    pub decimal_mode: bool,
    pub result: u8,
    pub carry_out: bool,
    pub overflow: bool,
    pub negative: bool,
    pub zero: bool,
}

#[derive(PartialEq)]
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
            decimal_mode: false,
            result: 0,
            carry_out: false,
            overflow: false,
            negative: false,
            zero: false,
        }
    }

    pub fn set_inputs(&mut self, accumulator: u8, data: u8, carry_in: bool) {
        self.set_inputs_decimal(accumulator, data, carry_in, false);
    }

    pub fn set_inputs_decimal(&mut self, accumulator: u8, data: u8, carry_in: bool, decimal_mode: bool) {
        self.accumulator = accumulator;
        self.data = data;
        self.carry_in = carry_in;
        self.decimal_mode = decimal_mode;
    }

    pub fn execute(&mut self, op: M6502AluOp) {

        if self.decimal_mode {
            if op == M6502AluOp::Add {
                self.add_decimal();
                return;
            } else if op == M6502AluOp::Subtract {
                self.subtract_decimal();
                return;
            }
        }
        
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
            second = self.data ^ 0xFF;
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

    fn add_decimal(&mut self,) {
        let mut low_result = (self.accumulator & 0x0F).wrapping_add(self.data & 0x0F).wrapping_add(self.carry_in as u8);
        let half_carry = low_result >= 0x0A;

        let mut high_result = ((self.accumulator >> 4) & 0x0F).wrapping_add((self.data >> 4) & 0x0F).wrapping_add(half_carry as u8);

        self.carry_out = high_result >= 0x0A;
        self.negative = high_result & 0x08 > 0;

        if low_result >= 0x0A {
            low_result = low_result.wrapping_add(0x06) & 0x0F;
        }

        self.overflow = (self.accumulator & 0x80 == self.data & 0x80) && (self.accumulator & 0x80 != ((high_result & 0x08) << 4));
        if high_result >= 0x0A {
            high_result = high_result.wrapping_add(0x06) & 0x0F;
        }

        self.result = ((high_result) << 4) | (low_result);
        self.zero = self.accumulator.wrapping_add(self.data).wrapping_add(self.carry_in as u8) == 0;
    }

    fn subtract_decimal(&mut self,) {
        let sum = (self.accumulator as u16).wrapping_add((self.data as u16) ^ 0xFFFF).wrapping_add(self.carry_in as u16);
        let mut low_result = (self.accumulator & 0x0F).wrapping_add((self.data & 0x0F) ^ 0xFF).wrapping_add(self.carry_in as u8);
        let half_carry = low_result & 0x80 == 0;

        let mut high_result = ((self.accumulator & 0xF0) >> 4).wrapping_add(((self.data & 0xF0) >> 4) ^ 0xFF).wrapping_add(half_carry as u8);
        self.carry_out = (high_result & 0x80) == 0;
        self.negative = (high_result & 0x08) != 0;

        if low_result >= 0x80 {
            low_result = low_result.wrapping_sub(0x06) & 0x0F;
        }

        if high_result >= 0x80 {
            high_result = high_result.wrapping_sub(0x06) & 0x0F;
        }

        self.result = ((high_result & 0x0F) << 4) | (low_result & 0x0F);
        self.zero = (sum & 0x00FF) == 0;
        self.overflow = (self.accumulator & 0x80 == (self.data ^ 0xFF) & 0x80) &&
            (sum as u8 & 0x80 != self.accumulator & 0x80);
    }
    
}

