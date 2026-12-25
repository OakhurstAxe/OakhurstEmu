
use crate::{m6502::*, m6502_alu::M6502AluOp};

const RESET_FIRST_READ: u16 = 0xFFFC;
const RESET_SECOND_READ: u16 = 0xFFFD;

pub struct OpCodesUtils {}
impl OpCodesUtils {
    pub fn get_opcodes() -> Vec<Box<dyn CpuOperation>> {
        let mut op_code_lookup: Vec<Box<dyn CpuOperation>> = Vec::with_capacity(0x200);
        for _i in 0..0x200 {
            op_code_lookup.push(Box::new(CpuOpPanic {}));
        }
        op_code_lookup[0x00] = Box::new(CpuOpBrk {});
        op_code_lookup[0x01] = Box::new(CpuOpOra {});
        op_code_lookup[0x02] = Box::new(CpuOpBrk {});
        op_code_lookup[0x03] = Box::new(CpuOpSlo {});
        op_code_lookup[0x04] = Box::new(CpuOpNop {});
        op_code_lookup[0x05] = Box::new(CpuOpOra {});
        op_code_lookup[0x06] = Box::new(CpuOpAsl {});
        op_code_lookup[0x07] = Box::new(CpuOpSlo {});
        op_code_lookup[0x08] = Box::new(CpuOpPhp {});
        op_code_lookup[0x09] = Box::new(CpuOpOra {});
        op_code_lookup[0x0a] = Box::new(CpuOpAsl2 {});
        op_code_lookup[0x0b] = Box::new(CpuOpAnc {});
        op_code_lookup[0x0c] = Box::new(CpuOpNop {});
        op_code_lookup[0x0d] = Box::new(CpuOpOra {});
        op_code_lookup[0x0e] = Box::new(CpuOpAsl {});
        op_code_lookup[0x0f] = Box::new(CpuOpSlo {});

        op_code_lookup[0x10] = Box::new(CpuOpBpl {});
        op_code_lookup[0x11] = Box::new(CpuOpOra {});
        op_code_lookup[0x12] = Box::new(CpuOpBrk {});
        op_code_lookup[0x13] = Box::new(CpuOpSlo {});
        op_code_lookup[0x14] = Box::new(CpuOpNop {});
        op_code_lookup[0x15] = Box::new(CpuOpOra {});
        op_code_lookup[0x16] = Box::new(CpuOpAsl {});
        op_code_lookup[0x17] = Box::new(CpuOpSlo {});
        op_code_lookup[0x18] = Box::new(CpuOpClc {});
        op_code_lookup[0x19] = Box::new(CpuOpOra {});
        op_code_lookup[0x1a] = Box::new(CpuOpNop {});
        op_code_lookup[0x1b] = Box::new(CpuOpSlo {});
        op_code_lookup[0x1c] = Box::new(CpuOpNop {});
        op_code_lookup[0x1d] = Box::new(CpuOpOra {});
        op_code_lookup[0x1e] = Box::new(CpuOpAsl {});
        op_code_lookup[0x1f] = Box::new(CpuOpSlo {});

        op_code_lookup[0x20] = Box::new(CpuOpJsr {});
        op_code_lookup[0x21] = Box::new(CpuOpAnd {});
        op_code_lookup[0x22] = Box::new(CpuOpRla {});
        op_code_lookup[0x23] = Box::new(CpuOpRla {});
        op_code_lookup[0x24] = Box::new(CpuOpBit {});
        op_code_lookup[0x25] = Box::new(CpuOpAnd {});
        op_code_lookup[0x26] = Box::new(CpuOpRol {});
        op_code_lookup[0x27] = Box::new(CpuOpRla {});
        op_code_lookup[0x28] = Box::new(CpuOpPlp {});
        op_code_lookup[0x29] = Box::new(CpuOpAnd {});
        op_code_lookup[0x2a] = Box::new(CpuOpRol {});
        op_code_lookup[0x2b] = Box::new(CpuOpAnc {});
        op_code_lookup[0x2c] = Box::new(CpuOpBit {});
        op_code_lookup[0x2d] = Box::new(CpuOpAnd {});
        op_code_lookup[0x2e] = Box::new(CpuOpRol {});
        op_code_lookup[0x2f] = Box::new(CpuOpRla {});

        op_code_lookup[0x30] = Box::new(CpuOpBmi {});
        op_code_lookup[0x31] = Box::new(CpuOpAnd {});
        op_code_lookup[0x32] = Box::new(CpuOpBrk {});
        op_code_lookup[0x33] = Box::new(CpuOpRla {});
        op_code_lookup[0x34] = Box::new(CpuOpNop {});
        op_code_lookup[0x35] = Box::new(CpuOpAnd {});
        op_code_lookup[0x36] = Box::new(CpuOpRol {});
        op_code_lookup[0x37] = Box::new(CpuOpRla {});
        op_code_lookup[0x38] = Box::new(CpuOpSec {});
        op_code_lookup[0x39] = Box::new(CpuOpAnd {});
        op_code_lookup[0x3a] = Box::new(CpuOpNop {});
        op_code_lookup[0x3b] = Box::new(CpuOpRla {});
        op_code_lookup[0x3c] = Box::new(CpuOpNop {});
        op_code_lookup[0x3d] = Box::new(CpuOpAnd {});
        op_code_lookup[0x3e] = Box::new(CpuOpRol {});
        op_code_lookup[0x3f] = Box::new(CpuOpRla {});

        op_code_lookup[0x40] = Box::new(CpuOpRti {});
        op_code_lookup[0x41] = Box::new(CpuOpEor {});
        op_code_lookup[0x42] = Box::new(CpuOpBrk {});
        op_code_lookup[0x43] = Box::new(CpuOpSre {});
        op_code_lookup[0x44] = Box::new(CpuOpNop {});
        op_code_lookup[0x45] = Box::new(CpuOpEor {});
        op_code_lookup[0x46] = Box::new(CpuOpLsr {});
        op_code_lookup[0x47] = Box::new(CpuOpSre {});
        op_code_lookup[0x48] = Box::new(CpuOpPha {});
        op_code_lookup[0x49] = Box::new(CpuOpEor {});
        op_code_lookup[0x4a] = Box::new(CpuOpLsr {});
        op_code_lookup[0x4b] = Box::new(CpuOpAsr {});
        op_code_lookup[0x4c] = Box::new(CpuOpJmp {});
        op_code_lookup[0x4d] = Box::new(CpuOpEor {});
        op_code_lookup[0x4e] = Box::new(CpuOpLsr {});
        op_code_lookup[0x4f] = Box::new(CpuOpSre {});

        op_code_lookup[0x50] = Box::new(CpuOpBvc {});
        op_code_lookup[0x51] = Box::new(CpuOpEor {});
        op_code_lookup[0x52] = Box::new(CpuOpBrk {});
        op_code_lookup[0x53] = Box::new(CpuOpSre {});
        op_code_lookup[0x54] = Box::new(CpuOpNop {});
        op_code_lookup[0x55] = Box::new(CpuOpEor {});
        op_code_lookup[0x56] = Box::new(CpuOpLsr {});
        op_code_lookup[0x57] = Box::new(CpuOpSre {});
        op_code_lookup[0x58] = Box::new(CpuOpCli {});
        op_code_lookup[0x59] = Box::new(CpuOpEor {});
        op_code_lookup[0x5a] = Box::new(CpuOpNop {});
        op_code_lookup[0x5b] = Box::new(CpuOpSre {});
        op_code_lookup[0x5c] = Box::new(CpuOpNop {});
        op_code_lookup[0x5d] = Box::new(CpuOpEor {});
        op_code_lookup[0x5e] = Box::new(CpuOpLsr {});
        op_code_lookup[0x5f] = Box::new(CpuOpSre {});

        op_code_lookup[0x60] = Box::new(CpuOpRts {});
        op_code_lookup[0x61] = Box::new(CpuOpAdc {});
        op_code_lookup[0x62] = Box::new(CpuOpBrk {});
        op_code_lookup[0x63] = Box::new(CpuOpRra {});
        op_code_lookup[0x64] = Box::new(CpuOpNop {});
        op_code_lookup[0x65] = Box::new(CpuOpAdc {});
        op_code_lookup[0x66] = Box::new(CpuOpRor {});
        op_code_lookup[0x67] = Box::new(CpuOpRra {});
        op_code_lookup[0x68] = Box::new(CpuOpPla {});
        op_code_lookup[0x69] = Box::new(CpuOpAdc {});
        op_code_lookup[0x6a] = Box::new(CpuOpRor {});
        op_code_lookup[0x6b] = Box::new(CpuOpArr {});
        op_code_lookup[0x6c] = Box::new(CpuOpJmp {});
        op_code_lookup[0x6d] = Box::new(CpuOpAdc {});
        op_code_lookup[0x6e] = Box::new(CpuOpRor {});
        op_code_lookup[0x6f] = Box::new(CpuOpRra {});

        op_code_lookup[0x70] = Box::new(CpuOpBvs {});
        op_code_lookup[0x71] = Box::new(CpuOpAdc {});
        op_code_lookup[0x72] = Box::new(CpuOpBrk {});
        op_code_lookup[0x73] = Box::new(CpuOpRra {});
        op_code_lookup[0x74] = Box::new(CpuOpNop {});
        op_code_lookup[0x75] = Box::new(CpuOpAdc {});
        op_code_lookup[0x76] = Box::new(CpuOpRor {});
        op_code_lookup[0x77] = Box::new(CpuOpRra {});
        op_code_lookup[0x78] = Box::new(CpuOpSei {});
        op_code_lookup[0x79] = Box::new(CpuOpAdc {});
        op_code_lookup[0x7a] = Box::new(CpuOpNop {});
        op_code_lookup[0x7b] = Box::new(CpuOpRra {});
        op_code_lookup[0x7c] = Box::new(CpuOpNop {});
        op_code_lookup[0x7d] = Box::new(CpuOpAdc {});
        op_code_lookup[0x7e] = Box::new(CpuOpRor {});
        op_code_lookup[0x7f] = Box::new(CpuOpRra {});

        op_code_lookup[0x80] = Box::new(CpuOpNop {});
        op_code_lookup[0x81] = Box::new(CpuOpSta {});
        op_code_lookup[0x82] = Box::new(CpuOpNop {});
        op_code_lookup[0x83] = Box::new(CpuOpSax {});
        op_code_lookup[0x84] = Box::new(CpuOpSty {});
        op_code_lookup[0x85] = Box::new(CpuOpSta {});
        op_code_lookup[0x86] = Box::new(CpuOpStx {});
        op_code_lookup[0x87] = Box::new(CpuOpSax {});
        op_code_lookup[0x88] = Box::new(CpuOpDey {});
        op_code_lookup[0x89] = Box::new(CpuOpNop {});
        op_code_lookup[0x8a] = Box::new(CpuOpTxa {});
        op_code_lookup[0x8b] = Box::new(CpuOpAne {});
        op_code_lookup[0x8c] = Box::new(CpuOpSty {});
        op_code_lookup[0x8d] = Box::new(CpuOpSta {});
        op_code_lookup[0x8e] = Box::new(CpuOpStx {});
        op_code_lookup[0x8f] = Box::new(CpuOpSax {});

        op_code_lookup[0x90] = Box::new(CpuOpBcc {});
        op_code_lookup[0x91] = Box::new(CpuOpSta {});
        op_code_lookup[0x92] = Box::new(CpuOpBrk {});
        op_code_lookup[0x93] = Box::new(CpuOpSha {});
        op_code_lookup[0x94] = Box::new(CpuOpSty {});
        op_code_lookup[0x95] = Box::new(CpuOpSta {});
        op_code_lookup[0x96] = Box::new(CpuOpStx {});
        op_code_lookup[0x97] = Box::new(CpuOpSax {});
        op_code_lookup[0x98] = Box::new(CpuOpTya {});
        op_code_lookup[0x99] = Box::new(CpuOpStaAbsY {});
        op_code_lookup[0x9a] = Box::new(CpuOpTxs {});
        op_code_lookup[0x9b] = Box::new(CpuOpShs {});
        op_code_lookup[0x9c] = Box::new(CpuOpShy {});
        op_code_lookup[0x9d] = Box::new(CpuOpSta {});
        op_code_lookup[0x9e] = Box::new(CpuOpShx {});
        op_code_lookup[0x9f] = Box::new(CpuOpSha {});

        op_code_lookup[0xa0] = Box::new(CpuOpLdy {});
        op_code_lookup[0xa1] = Box::new(CpuOpLda {});
        op_code_lookup[0xa2] = Box::new(CpuOpLdx {});
        op_code_lookup[0xa3] = Box::new(CpuOpLax {});
        op_code_lookup[0xa4] = Box::new(CpuOpLdy {});
        op_code_lookup[0xa5] = Box::new(CpuOpLda {});
        op_code_lookup[0xa6] = Box::new(CpuOpLdx {});
        op_code_lookup[0xa7] = Box::new(CpuOpLax {});
        op_code_lookup[0xa8] = Box::new(CpuOpTay {});
        op_code_lookup[0xa9] = Box::new(CpuOpLda {});
        op_code_lookup[0xaa] = Box::new(CpuOpTax {});
        op_code_lookup[0xab] = Box::new(CpuOpLxa {});
        op_code_lookup[0xac] = Box::new(CpuOpLdy {});
        op_code_lookup[0xad] = Box::new(CpuOpLda {});
        op_code_lookup[0xae] = Box::new(CpuOpLdx {});
        op_code_lookup[0xaf] = Box::new(CpuOpLax {});

        op_code_lookup[0xb0] = Box::new(CpuOpBcs {});
        op_code_lookup[0xb1] = Box::new(CpuOpLda {});
        op_code_lookup[0xb2] = Box::new(CpuOpBrk {});
        op_code_lookup[0xb3] = Box::new(CpuOpLax {});
        op_code_lookup[0xb4] = Box::new(CpuOpLdy {});
        op_code_lookup[0xb5] = Box::new(CpuOpLda {});
        op_code_lookup[0xb6] = Box::new(CpuOpLdx {});
        op_code_lookup[0xb7] = Box::new(CpuOpLax {});
        op_code_lookup[0xb8] = Box::new(CpuOpCly {});
        op_code_lookup[0xb9] = Box::new(CpuOpLda {});
        op_code_lookup[0xba] = Box::new(CpuOpTsx {});
        op_code_lookup[0xbb] = Box::new(CpuOpLae {});
        op_code_lookup[0xbc] = Box::new(CpuOpLdy {});
        op_code_lookup[0xbd] = Box::new(CpuOpLda {});
        op_code_lookup[0xbe] = Box::new(CpuOpLdx {});
        op_code_lookup[0xbf] = Box::new(CpuOpLax {});

        op_code_lookup[0xc0] = Box::new(CpuOpCpy {});
        op_code_lookup[0xc1] = Box::new(CpuOpCmp {});
        op_code_lookup[0xc2] = Box::new(CpuOpNop {});
        op_code_lookup[0xc3] = Box::new(CpuOpDcp {});
        op_code_lookup[0xc4] = Box::new(CpuOpCpy {});
        op_code_lookup[0xc5] = Box::new(CpuOpCmp {});
        op_code_lookup[0xc6] = Box::new(CpuOpDec {});
        op_code_lookup[0xc7] = Box::new(CpuOpDcp {});
        op_code_lookup[0xc8] = Box::new(CpuOpIny {});
        op_code_lookup[0xc9] = Box::new(CpuOpCmp {});
        op_code_lookup[0xca] = Box::new(CpuOpDex {});
        op_code_lookup[0xcb] = Box::new(CpuOpAxs {});
        op_code_lookup[0xcc] = Box::new(CpuOpCpy {});
        op_code_lookup[0xcd] = Box::new(CpuOpCmp {});
        op_code_lookup[0xce] = Box::new(CpuOpDec {});
        op_code_lookup[0xcf] = Box::new(CpuOpDcp {});

        op_code_lookup[0xd0] = Box::new(CpuOpBne {});
        op_code_lookup[0xd1] = Box::new(CpuOpCmp {});
        op_code_lookup[0xd2] = Box::new(CpuOpDcp {});
        op_code_lookup[0xd3] = Box::new(CpuOpDcp {});
        op_code_lookup[0xd4] = Box::new(CpuOpNop {});
        op_code_lookup[0xd5] = Box::new(CpuOpCmp {});
        op_code_lookup[0xd6] = Box::new(CpuOpDec {});
        op_code_lookup[0xd7] = Box::new(CpuOpDcp {});
        op_code_lookup[0xd8] = Box::new(CpuOpCld {});
        op_code_lookup[0xd9] = Box::new(CpuOpCmp {});
        op_code_lookup[0xda] = Box::new(CpuOpNop {});
        op_code_lookup[0xdb] = Box::new(CpuOpDcp {});
        op_code_lookup[0xdc] = Box::new(CpuOpNop {});
        op_code_lookup[0xdd] = Box::new(CpuOpCmp {});
        op_code_lookup[0xde] = Box::new(CpuOpDec {});
        op_code_lookup[0xdf] = Box::new(CpuOpDcp {});

        op_code_lookup[0xe0] = Box::new(CpuOpCpx {});
        op_code_lookup[0xe1] = Box::new(CpuOpSbc {});
        op_code_lookup[0xe2] = Box::new(CpuOpNop {});
        op_code_lookup[0xe3] = Box::new(CpuOpIsc {});
        op_code_lookup[0xe4] = Box::new(CpuOpCpx {});
        op_code_lookup[0xe5] = Box::new(CpuOpSbc {});
        op_code_lookup[0xe6] = Box::new(CpuOpInc {});
        op_code_lookup[0xe7] = Box::new(CpuOpIsc {});
        op_code_lookup[0xe8] = Box::new(CpuOpInx {});
        op_code_lookup[0xe9] = Box::new(CpuOpSbc {});
        op_code_lookup[0xea] = Box::new(CpuOpNop {});
        op_code_lookup[0xeb] = Box::new(CpuOpSbc {});
        op_code_lookup[0xec] = Box::new(CpuOpCpx {});
        op_code_lookup[0xed] = Box::new(CpuOpSbc {});
        op_code_lookup[0xee] = Box::new(CpuOpInc {});
        op_code_lookup[0xef] = Box::new(CpuOpIsc {});

        op_code_lookup[0xf0] = Box::new(CpuOpBeq {});
        op_code_lookup[0xf1] = Box::new(CpuOpSbc {});
        op_code_lookup[0xf2] = Box::new(CpuOpBrk {});
        op_code_lookup[0xf3] = Box::new(CpuOpIsc {});
        op_code_lookup[0xf4] = Box::new(CpuOpNop {});
        op_code_lookup[0xf5] = Box::new(CpuOpSbc {});
        op_code_lookup[0xf6] = Box::new(CpuOpInc {});
        op_code_lookup[0xf7] = Box::new(CpuOpIsc {});
        op_code_lookup[0xf8] = Box::new(CpuOpSed {});
        op_code_lookup[0xf9] = Box::new(CpuOpSbc {});
        op_code_lookup[0xfa] = Box::new(CpuOpNop {});
        op_code_lookup[0xfb] = Box::new(CpuOpIsc {});
        op_code_lookup[0xfc] = Box::new(CpuOpNop {});
        op_code_lookup[0xfd] = Box::new(CpuOpSbc {});
        op_code_lookup[0xfe] = Box::new(CpuOpInc {});
        op_code_lookup[0xff] = Box::new(CpuOpIsc {});

        op_code_lookup[0x100] = Box::new(CpuOpReset {});
        op_code_lookup[0x101] = Box::new(CpuOpNmi {});
        op_code_lookup[0x102] = Box::new(CpuOpIrq {});
        op_code_lookup
    }

    fn push_stack(cpu: &mut M6502, addr: &mut AddressBus, byte: u8) {
        if cpu.stack_pointer == 0 {
            println!("Stack overflow PC:{}  sp:{}", cpu.current_state.program_counter, cpu.stack_pointer.wrapping_sub(1));
        }
        addr.addr_write(cpu.stack_pointer_page | cpu.stack_pointer as u16, byte);
        
        if cpu.stack_pointer > 0 {
            cpu.stack_pointer = cpu.stack_pointer.wrapping_sub(1);
        } else {
            cpu.stack_pointer = 0xFF;
        }

    }

    fn pop_stack(cpu: &mut M6502, addr: &mut AddressBus) {
        if cpu.stack_pointer == 255 {
            println!("Stack underflow PC:{}  sp:{}", cpu.current_state.program_counter, cpu.stack_pointer);
        }
        cpu.stack_pointer = cpu.stack_pointer.wrapping_add(1);
        addr.cpu_read(cpu.stack_pointer_page | cpu.stack_pointer as u16);
    }

    pub fn get_status_flag(cpu: &mut M6502, flag: u8) -> u8 {
        cpu.status_register & flag
    }

    fn set_status_flag(cpu: &mut M6502, flag: u8, set_clear: bool) {
        if set_clear {
            cpu.status_register |= flag;
        }
        else {
            cpu.status_register &= !flag;
        }
    }

    fn set_negative(cpu: &mut M6502, byte: u8) {
        OpCodesUtils::set_status_flag(cpu, NEGATIVE_FLAG, (byte & 0x80) != 0);
    }

    fn set_zero(cpu: &mut M6502, byte: u8) {
        OpCodesUtils::set_status_flag(cpu, ZERO_FLAG, byte == 0);
    }

    fn set_negative_zero(cpu: &mut M6502, byte: u8) {
        OpCodesUtils::set_negative(cpu, byte);
        OpCodesUtils::set_zero(cpu, byte);
    }
}

pub trait CpuOperation: Sync + Send {
    fn execute(&self, cpu: &mut M6502, addr: &mut AddressBus, step: u8) -> bool {
        let mut result = false;
        match step {
            0 => result = self.step_0(cpu, addr),
            1 => result = self.step_1(cpu, addr),
            2 => result = self.step_2(cpu, addr),
            3 => result = self.step_3(cpu, addr),
            4 => result = self.step_4(cpu, addr),
            5 => result = self.step_5(cpu, addr),
            _ => {}
        }
        result            
    }
    fn needs_addr_byte(&self, addr: &mut AddressBus) -> bool { 
        !addr.is_accumulator 
    }
    fn step_0(&self, _cpu: &mut M6502, _addr: &mut AddressBus) -> bool { true }
    fn step_1(&self, _cpu: &mut M6502, _addr: &mut AddressBus) -> bool { true }
    fn step_2(&self, _cpu: &mut M6502, _addr: &mut AddressBus) -> bool { true }
    fn step_3(&self, _cpu: &mut M6502, _addr: &mut AddressBus) -> bool { true }
    fn step_4(&self, _cpu: &mut M6502, _addr: &mut AddressBus) -> bool { true }
    fn step_5(&self, _cpu: &mut M6502, _addr: &mut AddressBus) -> bool { true }
}

struct CpuOpPanic {}
impl CpuOperation for CpuOpPanic {
    fn step_0(&self, _cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        true
    }
}

// NES Opcodes
struct CpuOpRla {}
impl CpuOperation for CpuOpRla {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        let mut byte = cpu.lookup_address.byte;
        let mut carry: u8 = 0;
        if OpCodesUtils::get_status_flag(cpu, CARRY_FLAG) != 0 {
            carry = 0x01;
        }
        OpCodesUtils::set_status_flag(cpu, CARRY_FLAG, byte & 0x80 != 0);

        let temp: u8 = (byte << 1) | carry;
        byte = temp;
        addr.addr_write(cpu.lookup_address.address, byte);

        cpu.accumulator &= byte;
        OpCodesUtils::set_negative_zero(cpu, byte);
        true
    }
}

struct CpuOpSre {}
impl CpuOperation for CpuOpSre {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        let mut byte = cpu.lookup_address.byte;
        OpCodesUtils::set_status_flag(cpu, CARRY_FLAG, (byte & 0x01) != 0);
        byte >>= 1;

        addr.addr_write(cpu.lookup_address.address, byte);
        cpu.accumulator ^= byte;
        OpCodesUtils::set_negative_zero(cpu, cpu.accumulator);
        true
    }
}

struct CpuOpRra {}
impl CpuOperation for CpuOpRra {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        // ROR
        let mut byte = cpu.lookup_address.byte;
        let mut carry: u8 = 0;
        if OpCodesUtils::get_status_flag(cpu, CARRY_FLAG) != 0 {
            carry = 0x80;
        }
        OpCodesUtils::set_status_flag(cpu, CARRY_FLAG, byte & 0x01 != 0);

        byte = (byte >> 1) | carry;
        cpu.lookup_address.byte = byte;
        addr.addr_write(cpu.lookup_address.address, byte);
        false
    }
    fn step_1(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        // ADC
        let byte = cpu.lookup_address.byte;
        let mut carry: u8 = 0;
        if OpCodesUtils::get_status_flag(cpu, CARRY_FLAG) != 0 {
            carry = 0x01;
        }

        let(value1, overflow1) = cpu.accumulator.overflowing_add(addr.byte);
        let(value2, overflow2) = value1.overflowing_add(carry);
        let value = value2;
        OpCodesUtils::set_status_flag(cpu, OVERFLOW_FLAG, ((cpu.accumulator ^ value) & (byte ^ value) & 0x080) == 0x80);
        OpCodesUtils::set_status_flag(cpu, CARRY_FLAG, overflow1 || overflow2);
        cpu.accumulator = value;
        OpCodesUtils::set_negative_zero(cpu, cpu.accumulator);
        true
    }
}

pub(crate) struct CpuOpLax {}
impl CpuOperation for CpuOpLax {
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        cpu.accumulator = cpu.lookup_address.byte;
        cpu.register_x = cpu.accumulator;
        OpCodesUtils::set_negative_zero(cpu, cpu.accumulator);    
        true 
    }
}        

pub(crate) struct CpuOpDcp{}
impl CpuOperation for CpuOpDcp {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        let byte = cpu.lookup_address.byte.wrapping_sub(1);
        addr.addr_write(cpu.lookup_address.address, byte);
        OpCodesUtils::set_status_flag(cpu, CARRY_FLAG, cpu.accumulator >= byte);
        OpCodesUtils::set_status_flag(cpu, ZERO_FLAG, cpu.accumulator == byte);
        let negzerocheck= cpu.accumulator.wrapping_sub(byte);
        OpCodesUtils::set_status_flag(cpu,NEGATIVE_FLAG, negzerocheck & 0x80 != 0);
        true
    }
}

// Load Store Operations
pub(crate) struct CpuOpLda {}
impl CpuOperation for CpuOpLda {
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        cpu.accumulator = cpu.lookup_address.byte;
        OpCodesUtils::set_negative_zero(cpu, cpu.accumulator);
        true
    }
}

pub(crate) struct CpuOpLdx {}
impl CpuOperation for CpuOpLdx {
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        cpu.register_x = cpu.lookup_address.byte;
        OpCodesUtils::set_negative_zero(cpu, cpu.register_x);
        true
    }
}

pub(crate) struct CpuOpLdy {}
impl CpuOperation for CpuOpLdy {
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        cpu.register_y = cpu.lookup_address.byte;
        OpCodesUtils::set_negative_zero(cpu, cpu.register_y);
        true
    }
}

pub(crate) struct CpuOpSta {}
impl CpuOperation for CpuOpSta {
    fn needs_addr_byte(&self, _addr: &mut AddressBus) -> bool { false }
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        addr.addr_write(addr.address, cpu.accumulator);
        true
    }
}

pub(crate) struct CpuOpStaAbsY {}
impl CpuOperation for CpuOpStaAbsY {
    fn needs_addr_byte(&self, _addr: &mut AddressBus) -> bool { false }
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        addr.addr_write(addr.address, cpu.accumulator);
        true
    }
    fn step_1(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        addr.addr_write(addr.address, cpu.accumulator);
        false
    }
}

pub(crate) struct CpuOpStx {}
impl CpuOperation for CpuOpStx {
    fn needs_addr_byte(&self, _addr: &mut AddressBus) -> bool { false }
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        addr.addr_write(addr.address, cpu.register_x);
        true
    }
}

pub(crate) struct CpuOpSty {}
impl CpuOperation for CpuOpSty {
    fn needs_addr_byte(&self, _addr: &mut AddressBus) -> bool { false }
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        addr.addr_write(addr.address, cpu.register_y);
        true
    }
}

// Register Transfers
pub(crate) struct CpuOpTax {}
impl CpuOperation for CpuOpTax {
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        cpu.register_x = cpu.accumulator;
        OpCodesUtils::set_negative_zero(cpu, cpu.register_x);
        true
    }
}

pub(crate) struct CpuOpTay {}
impl CpuOperation for CpuOpTay {
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        cpu.register_y = cpu.accumulator;
        OpCodesUtils::set_negative_zero(cpu, cpu.register_y);
        true
    }
}

pub(crate) struct CpuOpTxa {}
impl CpuOperation for CpuOpTxa {
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        cpu.accumulator = cpu.register_x;
        OpCodesUtils::set_negative_zero(cpu, cpu.accumulator);
        true
    }
}

pub(crate) struct CpuOpTya {}
impl CpuOperation for CpuOpTya {
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        cpu.accumulator = cpu.register_y;
        OpCodesUtils::set_negative_zero(cpu, cpu.accumulator);
        true
    }
}

// Stack Operations
pub(crate) struct CpuOpTsx {}
impl CpuOperation for CpuOpTsx {
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        cpu.register_x = cpu.stack_pointer as u8;
        OpCodesUtils::set_negative_zero(cpu, cpu.register_x);
        true
    }
}

pub(crate) struct CpuOpTxs {}
impl CpuOperation for CpuOpTxs {
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        cpu.stack_pointer = cpu.register_x;
        true
    }
}

pub(crate) struct CpuOpPha {}
impl CpuOperation for CpuOpPha {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        OpCodesUtils::push_stack(cpu, addr, cpu.accumulator);
        true
    }
}

pub(crate) struct CpuOpPhp {}
impl CpuOperation for CpuOpPhp {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        OpCodesUtils::set_status_flag(cpu, BREAK_COMMAND, true);
        OpCodesUtils::set_status_flag(cpu, IGNORED, true);
        OpCodesUtils::push_stack(cpu, addr, cpu.status_register);
        false
    }
    fn step_1(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        OpCodesUtils::set_status_flag(cpu, BREAK_COMMAND, false);
        OpCodesUtils::set_status_flag(cpu, IGNORED, true);
        true
    }
}

pub(crate) struct CpuOpPla {}
impl CpuOperation for CpuOpPla {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        addr.cpu_read(cpu.stack_pointer_page | cpu.stack_pointer as u16);
        false
    }
    fn step_1(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        OpCodesUtils::pop_stack(cpu, addr);
        false
    }
    fn step_2(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        cpu.accumulator = addr.byte;
        OpCodesUtils::set_negative_zero(cpu, cpu.accumulator);
        true
    }
}

pub(crate) struct CpuOpPlp {}
impl CpuOperation for CpuOpPlp {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        addr.cpu_read(cpu.stack_pointer_page | cpu.stack_pointer as u16);
        false
    }
    fn step_1(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        OpCodesUtils::pop_stack(cpu, addr);
        false
    }
    fn step_2(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        cpu.status_register = addr.byte;
        OpCodesUtils::set_status_flag(cpu, IGNORED, true);
        OpCodesUtils::set_status_flag(cpu, BREAK_COMMAND, false);
        true
    }
}

// Logical Operations
pub(crate) struct CpuOpAnd {}
impl CpuOperation for CpuOpAnd {
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        let byte: u8 = cpu.lookup_address.byte;
        let carry: bool = OpCodesUtils::get_status_flag(cpu, CARRY_FLAG) != 0;
        cpu.alu.set_inputs(cpu.accumulator, byte, carry);
        cpu.alu.execute(M6502AluOp::And);
        cpu.accumulator = cpu.alu.result;
        OpCodesUtils::set_status_flag(cpu, ZERO_FLAG, cpu.alu.zero);
        OpCodesUtils::set_status_flag(cpu, NEGATIVE_FLAG, cpu.alu.negative);
        true
    }
}

pub(crate) struct CpuOpEor {}
impl CpuOperation for CpuOpEor {
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        let byte: u8 = cpu.lookup_address.byte;
        let carry: bool = OpCodesUtils::get_status_flag(cpu, CARRY_FLAG) != 0;
        cpu.alu.set_inputs(cpu.accumulator, byte, carry);
        cpu.alu.execute(M6502AluOp::Xor);
        cpu.accumulator = cpu.alu.result;
        OpCodesUtils::set_status_flag(cpu, ZERO_FLAG, cpu.alu.zero);
        OpCodesUtils::set_status_flag(cpu, NEGATIVE_FLAG, cpu.alu.negative);
        true
    }
}

pub(crate) struct CpuOpOra {}
impl CpuOperation for CpuOpOra {
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        let byte: u8 = cpu.lookup_address.byte;
        let carry: bool = OpCodesUtils::get_status_flag(cpu, CARRY_FLAG) != 0;
        cpu.alu.set_inputs(cpu.accumulator, byte, carry);
        cpu.alu.execute(M6502AluOp::Or);
        cpu.accumulator = cpu.alu.result;
        OpCodesUtils::set_status_flag(cpu, ZERO_FLAG, cpu.alu.zero);
        OpCodesUtils::set_status_flag(cpu, NEGATIVE_FLAG, cpu.alu.negative);
        true
    }
}

pub(crate) struct CpuOpBit {}
impl CpuOperation for CpuOpBit {
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        let byte = cpu.lookup_address.byte;
        OpCodesUtils::set_status_flag(cpu, OVERFLOW_FLAG, (byte & 0x40) != 0);
        OpCodesUtils::set_negative(cpu, byte);
        OpCodesUtils::set_zero(cpu, byte & cpu.accumulator);
        true
    }
}

pub(crate) struct CpuOpAdc {}
impl CpuOperation for CpuOpAdc {
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        let byte: u8 = cpu.lookup_address.byte;
        let carry: bool = OpCodesUtils::get_status_flag(cpu, CARRY_FLAG) != 0;

        cpu.alu.set_inputs(cpu.accumulator, byte, carry);
        cpu.alu.execute(M6502AluOp::Add);
        OpCodesUtils::set_status_flag(cpu, ZERO_FLAG, cpu.alu.zero);
        OpCodesUtils::set_status_flag(cpu, NEGATIVE_FLAG, cpu.alu.negative);
        OpCodesUtils::set_status_flag(cpu, OVERFLOW_FLAG, cpu.alu.overflow);

        if OpCodesUtils::get_status_flag(cpu, DECIMAL_MODE) == 0 {
            cpu.accumulator = cpu.alu.result;
            OpCodesUtils::set_status_flag(cpu, CARRY_FLAG, cpu.alu.carry_out);
        }
        else {            
            cpu.alu.set_inputs(cpu.accumulator & 0x0F, byte & 0x0F, carry);
            cpu.alu.execute(M6502AluOp::Add);

            let mut low_result = cpu.alu.result;
            let half_carry = cpu.alu.result >= 0x0A;

            cpu.alu.set_inputs((cpu.accumulator & 0xF0) >> 4, (byte & 0xF0) >> 4, half_carry);
            cpu.alu.execute(M6502AluOp::Add);
            let mut high_result = cpu.alu.result;

            OpCodesUtils::set_status_flag(cpu, CARRY_FLAG, cpu.alu.result >= 0x0A);
            OpCodesUtils::set_status_flag(cpu, NEGATIVE_FLAG, high_result & 0x08 > 0);

            if low_result >= 0x0A {
                low_result = low_result.wrapping_add(0x06) & 0x0F;
            }

            let overflow = (cpu.accumulator & 0x80 == byte & 0x80) && (cpu.accumulator & 0x80 != ((high_result & 0x08) << 4));
            OpCodesUtils::set_status_flag(cpu, OVERFLOW_FLAG, overflow);
            if high_result >= 0x0A {
                high_result = high_result.wrapping_add(0x06) & 0x0F;
            }

            cpu.accumulator = ((high_result) << 4) | (low_result);
        }
        true
    }
}

pub(crate) struct CpuOpAdcNoDecimal {}
impl CpuOperation for CpuOpAdcNoDecimal {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        let has_decimal_flag = cpu.status_register & DECIMAL_MODE > 0;
        cpu.status_register &= !DECIMAL_MODE;

        let op = CpuOpAdc {};
        op.step_0(cpu, addr);

        if has_decimal_flag {
            cpu.status_register |= DECIMAL_MODE;
        }
        true
    }
}

pub(crate) struct CpuOpSbc {}
impl CpuOperation for CpuOpSbc {

    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        let byte: u8 = cpu.lookup_address.byte;

        let carry: bool = OpCodesUtils::get_status_flag(cpu, CARRY_FLAG) != 0;
        let decimal: bool = OpCodesUtils::get_status_flag(cpu, DECIMAL_MODE) != 0;
//println!("acc: {:x} byte: {:x} carry: {} decimal: {}", cpu.accumulator, byte, carry, decimal);
        cpu.alu.set_inputs(cpu.accumulator, byte, carry);
        cpu.alu.execute(M6502AluOp::Subtract);
        let full_carry = cpu.alu.carry_out;
        OpCodesUtils::set_status_flag(cpu, ZERO_FLAG, cpu.alu.zero);
        OpCodesUtils::set_status_flag(cpu, NEGATIVE_FLAG, cpu.alu.negative);
        OpCodesUtils::set_status_flag(cpu, OVERFLOW_FLAG, cpu.alu.overflow);

        if OpCodesUtils::get_status_flag(cpu, DECIMAL_MODE) == 0 {
            cpu.accumulator = cpu.alu.result;
            OpCodesUtils::set_status_flag(cpu, CARRY_FLAG, cpu.alu.carry_out);
        }
        else {
            cpu.alu.set_inputs(cpu.accumulator & 0x0F, byte & 0x0F, carry);
            cpu.alu.execute(M6502AluOp::Subtract);

            let mut low_result = cpu.alu.result;
            let half_carry = cpu.alu.carry_out;

            cpu.alu.set_inputs((cpu.accumulator & 0xF0) >> 4, (byte & 0xF0) >> 4, half_carry);
            cpu.alu.execute(M6502AluOp::Subtract);
            let mut high_result = cpu.alu.result;

            OpCodesUtils::set_status_flag(cpu, CARRY_FLAG, cpu.alu.carry_out);

            if !half_carry {
                low_result = low_result.wrapping_sub(0x06) & 0x0F;
            }

            if !full_carry {
                high_result = high_result.wrapping_sub(0x06) & 0x0F;
            }

            cpu.accumulator = ((high_result) << 4) | (low_result);
        }
//println!("result: {:x} byte: {:x} carry: {} decimal: {}", cpu.accumulator, byte, carry, decimal);
        true
    }
}

pub(crate) struct CpuOpSbcNoDecimal {}
impl CpuOperation for CpuOpSbcNoDecimal {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        let has_decimal_flag = cpu.status_register & DECIMAL_MODE > 0;
        cpu.status_register &= !DECIMAL_MODE;

        let op = CpuOpSbc {};
        op.step_0(cpu, addr);

        if has_decimal_flag {
            cpu.status_register |= DECIMAL_MODE;
        }
        true
    }
}

pub(crate) struct CpuOpCmp {}
impl CpuOperation for CpuOpCmp {
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        let byte: u8 = cpu.lookup_address.byte;
        let carry: bool = OpCodesUtils::get_status_flag(cpu, CARRY_FLAG) != 0;
        cpu.alu.set_inputs(cpu.accumulator, byte, carry);
        cpu.alu.execute(M6502AluOp::Compare);
        OpCodesUtils::set_status_flag(cpu, CARRY_FLAG, cpu.alu.carry_out);
        OpCodesUtils::set_status_flag(cpu, ZERO_FLAG, cpu.alu.zero);
        OpCodesUtils::set_status_flag(cpu, NEGATIVE_FLAG, cpu.alu.negative);
        true
    }
}

pub(crate) struct CpuOpCpx {}
impl CpuOperation for CpuOpCpx {
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        let byte: u8 = cpu.lookup_address.byte;
        let carry: bool = OpCodesUtils::get_status_flag(cpu, CARRY_FLAG) != 0;      
        cpu.alu.set_inputs(cpu.register_x, byte, carry);
        cpu.alu.execute(M6502AluOp::Compare);
        OpCodesUtils::set_status_flag(cpu, CARRY_FLAG, cpu.alu.carry_out);
        OpCodesUtils::set_status_flag(cpu, ZERO_FLAG, cpu.alu.zero);
        OpCodesUtils::set_status_flag(cpu, NEGATIVE_FLAG, cpu.alu.negative);
        true
    }
}

pub(crate) struct CpuOpCpy {}
impl CpuOperation for CpuOpCpy {
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        let byte: u8 = cpu.lookup_address.byte;
        let carry: bool = OpCodesUtils::get_status_flag(cpu, CARRY_FLAG) != 0;
        cpu.alu.set_inputs(cpu.register_y, byte, carry);
        cpu.alu.execute(M6502AluOp::Compare);
        OpCodesUtils::set_status_flag(cpu, CARRY_FLAG, cpu.alu.carry_out);
        OpCodesUtils::set_status_flag(cpu, ZERO_FLAG, cpu.alu.zero);
        OpCodesUtils::set_status_flag(cpu, NEGATIVE_FLAG, cpu.alu.negative);
        true
    }
}

// Increment and Decrement Operations
pub(crate) struct CpuOpInc {}
impl CpuOperation for CpuOpInc {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        let byte: u8 = cpu.lookup_address.byte;
        let carry: bool = OpCodesUtils::get_status_flag(cpu, CARRY_FLAG) != 0;
        cpu.alu.set_inputs(byte, 0, carry);
        cpu.alu.execute(M6502AluOp::Increment);
        addr.addr_write(cpu.lookup_address.address, cpu.lookup_address.byte);
        OpCodesUtils::set_status_flag(cpu, ZERO_FLAG, cpu.alu.zero);
        OpCodesUtils::set_status_flag(cpu, NEGATIVE_FLAG, cpu.alu.negative);
        false
    }
    fn step_1(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        addr.addr_write(cpu.lookup_address.address, cpu.alu.result);
        true
    }
}

pub(crate) struct CpuOpInx {}
impl CpuOperation for CpuOpInx {
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        let carry: bool = OpCodesUtils::get_status_flag(cpu, CARRY_FLAG) != 0;
        cpu.alu.set_inputs(cpu.register_x, 0, carry);
        cpu.alu.execute(M6502AluOp::Increment);
        cpu.register_x = cpu.alu.result;
        OpCodesUtils::set_status_flag(cpu, ZERO_FLAG, cpu.alu.zero);
        OpCodesUtils::set_status_flag(cpu, NEGATIVE_FLAG, cpu.alu.negative);
        true
    }
}

pub(crate) struct CpuOpIny {}
impl CpuOperation for CpuOpIny {
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        let carry: bool = OpCodesUtils::get_status_flag(cpu, CARRY_FLAG) != 0;
        cpu.alu.set_inputs(cpu.register_y, 0, carry);
        cpu.alu.execute(M6502AluOp::Increment);
        cpu.register_y = cpu.alu.result;
        OpCodesUtils::set_status_flag(cpu, ZERO_FLAG, cpu.alu.zero);
        OpCodesUtils::set_status_flag(cpu, NEGATIVE_FLAG, cpu.alu.negative);
        true
    }
}

pub(crate) struct CpuOpDec {}
impl CpuOperation for CpuOpDec {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        let carry: bool = OpCodesUtils::get_status_flag(cpu, CARRY_FLAG) != 0;
        cpu.alu.set_inputs(cpu.lookup_address.byte, 0, carry);
        cpu.alu.execute(M6502AluOp::Decrement);
        addr.addr_write(cpu.lookup_address.address, cpu.lookup_address.byte);
        OpCodesUtils::set_status_flag(cpu, ZERO_FLAG, cpu.alu.zero);
        OpCodesUtils::set_status_flag(cpu, NEGATIVE_FLAG, cpu.alu.negative);
        false
    }
    fn step_1(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        addr.addr_write(cpu.lookup_address.address, cpu.alu.result);
        false
    }
}

pub(crate) struct CpuOpDex {}
impl CpuOperation for CpuOpDex {
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        let carry: bool = OpCodesUtils::get_status_flag(cpu, CARRY_FLAG) != 0;
        cpu.alu.set_inputs(cpu.register_x, 0, carry);
        cpu.alu.execute(M6502AluOp::Decrement);
        cpu.register_x = cpu.alu.result;
        OpCodesUtils::set_status_flag(cpu, ZERO_FLAG, cpu.alu.zero);
        OpCodesUtils::set_status_flag(cpu, NEGATIVE_FLAG, cpu.alu.negative);
        true
    }
}

pub(crate) struct CpuOpDey {}
impl CpuOperation for CpuOpDey {
    fn needs_addr_byte(&self, _addr: &mut AddressBus) -> bool { false }
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        let carry: bool = OpCodesUtils::get_status_flag(cpu, CARRY_FLAG) != 0;
        cpu.alu.set_inputs(cpu.register_y, 0, carry);
        cpu.alu.execute(M6502AluOp::Decrement);
        cpu.register_y = cpu.alu.result;
        OpCodesUtils::set_status_flag(cpu, ZERO_FLAG, cpu.alu.zero);
        OpCodesUtils::set_status_flag(cpu, NEGATIVE_FLAG, cpu.alu.negative);
        false
    }
}

// Shift Operations

pub(crate) struct CpuOpAsl2 {}
impl CpuOperation for CpuOpAsl2 {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        let mut byte: u8 = cpu.lookup_address.byte;

        if cpu.lookup_address.is_accumulator {
            byte = cpu.accumulator;
        }

        let carry: bool = OpCodesUtils::get_status_flag(cpu, CARRY_FLAG) != 0;
        cpu.alu.set_inputs(byte, 0, carry);
        cpu.alu.execute(M6502AluOp::ShiftLeft);
        OpCodesUtils::set_status_flag(cpu,CARRY_FLAG, cpu.alu.carry_out);
        OpCodesUtils::set_status_flag(cpu, ZERO_FLAG, cpu.alu.zero);
        OpCodesUtils::set_status_flag(cpu, NEGATIVE_FLAG, cpu.alu.negative);

        if cpu.lookup_address.is_accumulator {
            cpu.accumulator = cpu.alu.result;
        } else {
            addr.addr_write(cpu.lookup_address.address, cpu.alu.result);
        }
        true
    }
}

pub(crate) struct CpuOpAsl {}
impl CpuOperation for CpuOpAsl {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        let mut byte: u8 = cpu.lookup_address.byte;

        if cpu.lookup_address.is_accumulator {
            byte = cpu.accumulator;
        }

        let carry: bool = OpCodesUtils::get_status_flag(cpu, CARRY_FLAG) != 0;
        cpu.alu.set_inputs(byte, 0, carry);
        cpu.alu.execute(M6502AluOp::ShiftLeft);
        OpCodesUtils::set_status_flag(cpu,CARRY_FLAG, cpu.alu.carry_out);
        OpCodesUtils::set_status_flag(cpu, ZERO_FLAG, cpu.alu.zero);
        OpCodesUtils::set_status_flag(cpu, NEGATIVE_FLAG, cpu.alu.negative);

        if cpu.lookup_address.is_accumulator {
            cpu.accumulator = cpu.alu.result;
        } else {
            addr.addr_write(cpu.lookup_address.address, byte);
        }
        false
    }
    fn step_1(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        if !cpu.lookup_address.is_accumulator {
            addr.addr_write(cpu.lookup_address.address, cpu.alu.result);
        }
        true
    }
}

pub(crate) struct CpuOpLsr {}
impl CpuOperation for CpuOpLsr {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        let mut byte: u8 = cpu.lookup_address.byte;
        if cpu.lookup_address.is_accumulator {
            byte = cpu.accumulator;
        }

        let carry: bool = OpCodesUtils::get_status_flag(cpu, CARRY_FLAG) != 0;
        cpu.alu.set_inputs(byte, 0, carry);
        cpu.alu.execute(M6502AluOp::ShiftRight);
        OpCodesUtils::set_status_flag(cpu,CARRY_FLAG, cpu.alu.carry_out);
        OpCodesUtils::set_status_flag(cpu, ZERO_FLAG, cpu.alu.zero);
        OpCodesUtils::set_status_flag(cpu, NEGATIVE_FLAG, cpu.alu.negative);
        cpu.lookup_address.byte = cpu.alu.result;

        if cpu.lookup_address.is_accumulator {
            cpu.accumulator = cpu.lookup_address.byte;
            return true;
        }
        
        addr.addr_write(cpu.lookup_address.address, byte);
        false
    }
    fn step_1(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        addr.addr_write(cpu.lookup_address.address, cpu.alu.result);
        true
    }
}

pub(crate) struct CpuOpRol {}
impl CpuOperation for CpuOpRol {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        let mut byte: u8 = cpu.lookup_address.byte;

        if cpu.lookup_address.is_accumulator {
            byte = cpu.accumulator;
        }

        let carry: bool = OpCodesUtils::get_status_flag(cpu, CARRY_FLAG) != 0;
        cpu.alu.set_inputs(byte, 0, carry);
        cpu.alu.execute(M6502AluOp::RotateLeft);
        OpCodesUtils::set_status_flag(cpu,CARRY_FLAG, cpu.alu.carry_out);
        OpCodesUtils::set_status_flag(cpu, ZERO_FLAG, cpu.alu.zero);
        OpCodesUtils::set_status_flag(cpu, NEGATIVE_FLAG, cpu.alu.negative);
        cpu.lookup_address.byte = cpu.alu.result;

        if cpu.lookup_address.is_accumulator {
            cpu.accumulator = cpu.alu.result;
            return true;
        } else {
            addr.addr_write(cpu.lookup_address.address, byte);
        }
        false
    }
    fn step_1(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        addr.addr_write(cpu.lookup_address.address, cpu.alu.result);
        true
    }
}

pub(crate) struct CpuOpRor {}
impl CpuOperation for CpuOpRor {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        let mut byte: u8 = cpu.lookup_address.byte;

        if cpu.lookup_address.is_accumulator {
            byte = cpu.accumulator;
        }

        let carry: bool = OpCodesUtils::get_status_flag(cpu, CARRY_FLAG) != 0;
        cpu.alu.set_inputs(byte, 0, carry);
        cpu.alu.execute(M6502AluOp::RotateRight);
        OpCodesUtils::set_status_flag(cpu,CARRY_FLAG, cpu.alu.carry_out);
        OpCodesUtils::set_status_flag(cpu, ZERO_FLAG, cpu.alu.zero);
        OpCodesUtils::set_status_flag(cpu, NEGATIVE_FLAG, cpu.alu.negative);
        cpu.lookup_address.byte = cpu.alu.result;

        if cpu.lookup_address.is_accumulator {
            cpu.accumulator = cpu.lookup_address.byte;
            return true;
        }

        addr.addr_write(cpu.lookup_address.address, byte);
        false
    }
    fn step_1(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        addr.addr_write(cpu.lookup_address.address, cpu.lookup_address.byte);
        true
    }
}

// Jumps and Call Operations
pub(crate) struct CpuOpJmp {}
impl CpuOperation for CpuOpJmp {
    fn needs_addr_byte(&self, _addr: &mut AddressBus) -> bool { false }
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        cpu.current_state.program_counter = addr.address;
        cpu.prefetch_state.program_counter = addr.address;
        cpu.prefetch_state.is_op_code_updated = false;
        addr.bus_state = M6502AddressBus::ReadOpCode;
        true
    }
}

pub(crate) struct CpuOpJsr {}
impl CpuOperation for CpuOpJsr {
    fn needs_addr_byte(&self, _addr: &mut AddressBus) -> bool { false }
    // Read first operand
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        addr.addr_read(cpu.current_state.program_counter);
        cpu.current_state.program_counter += 1;
        false
    }
    // dummy read stack
    fn step_1(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        cpu.lookup_address.address = addr.byte as u16;
        addr.addr_read(cpu.stack_pointer_page | cpu.stack_pointer as u16);
        false
    }
    // push pc high to stack
    fn step_2(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        OpCodesUtils::push_stack(cpu, addr, ((cpu.current_state.program_counter & 0xff00) >> 8) as u8);
        false
    }
    // push PC low to stack
    fn step_3(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        OpCodesUtils::push_stack(cpu, addr, (cpu.current_state.program_counter & 0x00ff) as u8);
        false
    }
    // read second operand
    fn step_4(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        addr.addr_read(cpu.current_state.program_counter);
        false
    }
    // perform jsr
    fn step_5(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        cpu.lookup_address.address += (addr.byte as u16) << 8;
        cpu.current_state.program_counter = cpu.lookup_address.address;
        cpu.prefetch_state.program_counter = cpu.lookup_address.address;
        cpu.prefetch_state.is_op_code_updated = false;
        true
    }
}

pub(crate) struct CpuOpRts {}
impl CpuOperation for CpuOpRts {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        addr.addr_read(cpu.stack_pointer_page | cpu.stack_pointer as u16);
        false
    }
    fn step_1(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        OpCodesUtils::pop_stack(cpu, addr);
        false
    }
    fn step_2(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        cpu.current_state.program_counter = addr.byte as u16;
        OpCodesUtils::pop_stack(cpu, addr);
        false
    }
    fn step_3(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        cpu.current_state.program_counter |= (addr.byte as u16) << 8;
        addr.cpu_read(cpu.current_state.program_counter);
        cpu.current_state.program_counter = cpu.current_state.program_counter.wrapping_add(1);
        true
    }
}

// Branch Operations
pub(crate) struct CpuOpBcc {}
impl CpuOperation for CpuOpBcc {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        if OpCodesUtils::get_status_flag(cpu, CARRY_FLAG) == 0 {
            cpu.alu.set_inputs((cpu.current_state.program_counter & 0x00FF) as u8, cpu.lookup_address.byte, false);
            cpu.alu.execute(M6502AluOp::Add);
            addr.addr_read(cpu.current_state.program_counter);
            return false;
        }
        true
    }
    fn step_1(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        let mut carry_high: u8 = 0;
        if cpu.alu.data & 0x80 > 0 {
            carry_high = 0xFF;
        }
        cpu.current_state.program_counter = cpu.current_state.program_counter & 0xFF00 | cpu.alu.result as u16;
        addr.addr_read(cpu.current_state.program_counter);
        cpu.alu.set_inputs(((cpu.current_state.program_counter & 0xFF00) >> 8) as u8, carry_high, cpu.alu.carry_out);
        cpu.alu.execute(M6502AluOp::Add);
        if cpu.current_state.program_counter & 0xFF00 == ((cpu.alu.result as u16) << 8) {
            addr.bus_state = M6502AddressBus::None;
            cpu.prefetch_state.program_counter = cpu.current_state.program_counter;
            return true;
        }
        false
    }
    fn step_2(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        cpu.current_state.program_counter = ((cpu.alu.result as u16) << 8) | cpu.current_state.program_counter & 0x00FF;
        cpu.prefetch_state.program_counter = cpu.current_state.program_counter;
        true
    }
}

pub(crate) struct CpuOpBcs {}
impl CpuOperation for CpuOpBcs {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        if OpCodesUtils::get_status_flag(cpu, CARRY_FLAG) != 0 {
            cpu.alu.set_inputs((cpu.current_state.program_counter & 0x00FF) as u8, cpu.lookup_address.byte, false);
            cpu.alu.execute(M6502AluOp::Add);
            addr.addr_read(cpu.current_state.program_counter);
            return false;
        }
        true
    }
    fn step_1(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        let mut carry_high: u8 = 0;
        if cpu.alu.data & 0x80 > 0 {
            carry_high = 0xFF;
        }
        cpu.current_state.program_counter = cpu.current_state.program_counter & 0xFF00 | cpu.alu.result as u16;
        addr.addr_read(cpu.current_state.program_counter);
        cpu.alu.set_inputs(((cpu.current_state.program_counter & 0xFF00) >> 8) as u8, carry_high, cpu.alu.carry_out);
        cpu.alu.execute(M6502AluOp::Add);
        if cpu.current_state.program_counter & 0xFF00 == ((cpu.alu.result as u16) << 8) {
            addr.bus_state = M6502AddressBus::None;
            cpu.prefetch_state.program_counter = cpu.current_state.program_counter;
            return true;
        }
        false
    }
    fn step_2(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        cpu.current_state.program_counter = ((cpu.alu.result as u16) << 8) | cpu.current_state.program_counter & 0x00FF;
        cpu.prefetch_state.program_counter = cpu.current_state.program_counter;
        true
    }
}

pub(crate) struct CpuOpBne {}
impl CpuOperation for CpuOpBne {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        if OpCodesUtils::get_status_flag(cpu, ZERO_FLAG) == 0 {
            cpu.alu.set_inputs((cpu.current_state.program_counter & 0x00FF) as u8, cpu.lookup_address.byte, false);
            cpu.alu.execute(M6502AluOp::Add);
            addr.addr_read(cpu.current_state.program_counter);
            return false;
        }
        true
    }
    fn step_1(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        let mut carry_high: u8 = 0;
        if cpu.alu.data & 0x80 > 0 {
            carry_high = 0xFF;
        }
        cpu.current_state.program_counter = cpu.current_state.program_counter & 0xFF00 | cpu.alu.result as u16;
        addr.addr_read(cpu.current_state.program_counter);
        cpu.alu.set_inputs(((cpu.current_state.program_counter & 0xFF00) >> 8) as u8, carry_high, cpu.alu.carry_out);
        cpu.alu.execute(M6502AluOp::Add);
        if cpu.current_state.program_counter & 0xFF00 == ((cpu.alu.result as u16) << 8) {
            addr.bus_state = M6502AddressBus::None;
            cpu.prefetch_state.program_counter = cpu.current_state.program_counter;
            return true;
        }
        false
    }
    fn step_2(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        cpu.current_state.program_counter = ((cpu.alu.result as u16) << 8) | cpu.current_state.program_counter & 0x00FF;
        cpu.prefetch_state.program_counter = cpu.current_state.program_counter;
        true
    }
}

pub(crate) struct CpuOpBeq {}
impl CpuOperation for CpuOpBeq {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        if OpCodesUtils::get_status_flag(cpu, ZERO_FLAG) != 0 {
            cpu.alu.set_inputs((cpu.current_state.program_counter & 0x00FF) as u8, cpu.lookup_address.byte, false);
            cpu.alu.execute(M6502AluOp::Add);
            addr.addr_read(cpu.current_state.program_counter);
            return false;
        }
        true
    }
    fn step_1(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        let mut carry_high: u8 = 0;
        if cpu.alu.data & 0x80 > 0 {
            carry_high = 0xFF;
        }
        cpu.current_state.program_counter = cpu.current_state.program_counter & 0xFF00 | cpu.alu.result as u16;
        addr.addr_read(cpu.current_state.program_counter);
        cpu.alu.set_inputs(((cpu.current_state.program_counter & 0xFF00) >> 8) as u8, carry_high, cpu.alu.carry_out);
        cpu.alu.execute(M6502AluOp::Add);
        if cpu.current_state.program_counter & 0xFF00 == ((cpu.alu.result as u16) << 8) {
            addr.bus_state = M6502AddressBus::None;
            cpu.prefetch_state.program_counter = cpu.current_state.program_counter;
            return true;
        }
        false
    }
    fn step_2(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        cpu.current_state.program_counter = ((cpu.alu.result as u16) << 8) | cpu.current_state.program_counter & 0x00FF;
        cpu.prefetch_state.program_counter = cpu.current_state.program_counter;
        true
    }
}

pub(crate) struct CpuOpBpl {}
impl CpuOperation for CpuOpBpl {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        if OpCodesUtils::get_status_flag(cpu, NEGATIVE_FLAG) == 0 {
            cpu.alu.set_inputs((cpu.current_state.program_counter & 0x00FF) as u8, cpu.lookup_address.byte, false);
            cpu.alu.execute(M6502AluOp::Add);
            addr.addr_read(cpu.current_state.program_counter);
            return false;
        }
        true
    }
    fn step_1(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        let mut carry_high: u8 = 0;
        if cpu.alu.data & 0x80 > 0 {
            carry_high = 0xFF;
        }
        cpu.current_state.program_counter = cpu.current_state.program_counter & 0xFF00 | cpu.alu.result as u16;
        addr.addr_read(cpu.current_state.program_counter);
        cpu.alu.set_inputs(((cpu.current_state.program_counter & 0xFF00) >> 8) as u8, carry_high, cpu.alu.carry_out);
        cpu.alu.execute(M6502AluOp::Add);
        if cpu.current_state.program_counter & 0xFF00 == ((cpu.alu.result as u16) << 8) {
            addr.bus_state = M6502AddressBus::None;
            cpu.prefetch_state.program_counter = cpu.current_state.program_counter;
            return true;
        }
        false
    }
    fn step_2(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        cpu.current_state.program_counter = ((cpu.alu.result as u16) << 8) | cpu.current_state.program_counter & 0x00FF;
        cpu.prefetch_state.program_counter = cpu.current_state.program_counter;
        true
    }
}

pub(crate) struct CpuOpBmi {}
impl CpuOperation for CpuOpBmi {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        if OpCodesUtils::get_status_flag(cpu, NEGATIVE_FLAG) != 0 {
            cpu.alu.set_inputs((cpu.current_state.program_counter & 0x00FF) as u8, cpu.lookup_address.byte, false);
            cpu.alu.execute(M6502AluOp::Add);
            addr.addr_read(cpu.current_state.program_counter);
            return false;
        }
        true
    }
    fn step_1(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        let mut carry_high: u8 = 0;
        if cpu.alu.data & 0x80 > 0 {
            carry_high = 0xFF;
        }
        cpu.current_state.program_counter = cpu.current_state.program_counter & 0xFF00 | cpu.alu.result as u16;
        addr.addr_read(cpu.current_state.program_counter);
        cpu.alu.set_inputs(((cpu.current_state.program_counter & 0xFF00) >> 8) as u8, carry_high, cpu.alu.carry_out);
        cpu.alu.execute(M6502AluOp::Add);
        if cpu.current_state.program_counter & 0xFF00 == ((cpu.alu.result as u16) << 8) {
            addr.bus_state = M6502AddressBus::None;
            cpu.prefetch_state.program_counter = cpu.current_state.program_counter;
            return true;
        }
        false
    }
    fn step_2(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        cpu.current_state.program_counter = ((cpu.alu.result as u16) << 8) | cpu.current_state.program_counter & 0x00FF;
        cpu.prefetch_state.program_counter = cpu.current_state.program_counter;
        true
    }
}

pub(crate) struct CpuOpBvc {}
impl CpuOperation for CpuOpBvc {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        if OpCodesUtils::get_status_flag(cpu, OVERFLOW_FLAG) == 0 {
            cpu.alu.set_inputs((cpu.current_state.program_counter & 0x00FF) as u8, cpu.lookup_address.byte, false);
            cpu.alu.execute(M6502AluOp::Add);
            addr.addr_read(cpu.current_state.program_counter);
            return false;
        }
        true
    }
    fn step_1(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        let mut carry_high: u8 = 0;
        if cpu.alu.data & 0x80 > 0 {
            carry_high = 0xFF;
        }
        cpu.current_state.program_counter = cpu.current_state.program_counter & 0xFF00 | cpu.alu.result as u16;
        addr.addr_read(cpu.current_state.program_counter);
        cpu.alu.set_inputs(((cpu.current_state.program_counter & 0xFF00) >> 8) as u8, carry_high, cpu.alu.carry_out);
        cpu.alu.execute(M6502AluOp::Add);
        if cpu.current_state.program_counter & 0xFF00 == ((cpu.alu.result as u16) << 8) {
            addr.bus_state = M6502AddressBus::None;
            cpu.prefetch_state.program_counter = cpu.current_state.program_counter;
            return true;
        }
        false
    }
    fn step_2(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        cpu.current_state.program_counter = ((cpu.alu.result as u16) << 8) | cpu.current_state.program_counter & 0x00FF;
        cpu.prefetch_state.program_counter = cpu.current_state.program_counter;
        true
    }
}

pub(crate) struct CpuOpBvs {}
impl CpuOperation for CpuOpBvs {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        if OpCodesUtils::get_status_flag(cpu, OVERFLOW_FLAG) != 0 {
            cpu.alu.set_inputs((cpu.current_state.program_counter & 0x00FF) as u8, cpu.lookup_address.byte, false);
            cpu.alu.execute(M6502AluOp::Add);
            addr.addr_read(cpu.current_state.program_counter);
            return false;
        }
        true
    }
    fn step_1(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        let mut carry_high: u8 = 0;
        if cpu.alu.data & 0x80 > 0 {
            carry_high = 0xFF;
        }
        cpu.current_state.program_counter = cpu.current_state.program_counter & 0xFF00 | cpu.alu.result as u16;
        addr.addr_read(cpu.current_state.program_counter);
        cpu.alu.set_inputs(((cpu.current_state.program_counter & 0xFF00) >> 8) as u8, carry_high, cpu.alu.carry_out);
        cpu.alu.execute(M6502AluOp::Add);
        if cpu.current_state.program_counter & 0xFF00 == ((cpu.alu.result as u16) << 8) {
            addr.bus_state = M6502AddressBus::None;
            cpu.prefetch_state.program_counter = cpu.current_state.program_counter;
            return true;
        }
        false
    }
    fn step_2(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        cpu.current_state.program_counter = ((cpu.alu.result as u16) << 8) | cpu.current_state.program_counter & 0x00FF;
        cpu.prefetch_state.program_counter = cpu.current_state.program_counter;
        true
    }
}

// Status Flag Operations
pub(crate) struct CpuOpClc {}
impl CpuOperation for CpuOpClc {
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        OpCodesUtils::set_status_flag(cpu, CARRY_FLAG, false);
        true
    }
}

pub(crate) struct CpuOpCld {}
impl CpuOperation for CpuOpCld {
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        OpCodesUtils::set_status_flag(cpu, DECIMAL_MODE, false);
        true
    }
}

pub(crate) struct CpuOpCli {}
impl CpuOperation for CpuOpCli {
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        OpCodesUtils::set_status_flag(cpu, INTERRUPT_FLAG, false);
        true
    }
}

pub(crate) struct CpuOpCly {}
impl CpuOperation for CpuOpCly {
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        OpCodesUtils::set_status_flag(cpu, OVERFLOW_FLAG, false);
        true
    }
}

pub(crate) struct CpuOpSec {}
impl CpuOperation for CpuOpSec {
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        OpCodesUtils::set_status_flag(cpu, CARRY_FLAG, true);
        true
    }
}

pub(crate) struct CpuOpSed {}
impl CpuOperation for CpuOpSed {
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        OpCodesUtils::set_status_flag(cpu, DECIMAL_MODE, true);
        true
    }
}

pub(crate) struct CpuOpSei {}
impl CpuOperation for CpuOpSei {
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        OpCodesUtils::set_status_flag(cpu, INTERRUPT_FLAG, true);
        true
    }
}

// System Opcodes
struct CpuOpNop {}
impl CpuOperation for CpuOpNop {
    fn needs_addr_byte(&self, _addr: &mut AddressBus) -> bool { false }
    fn step_0(&self, _cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        false
    }
    fn step_1(&self, _cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        true
    }
}

struct CpuOpBrk {}
impl CpuOperation for CpuOpBrk {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        println!("BRK");
        cpu.current_state.program_counter += 1;
        OpCodesUtils::push_stack(cpu, addr, (cpu.current_state.program_counter >> 8) as u8);
        false
    }
    fn step_1(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        OpCodesUtils::push_stack(cpu, addr, (cpu.current_state.program_counter & 0xff) as u8);
        false
    }
    fn step_2(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        OpCodesUtils::set_status_flag(cpu, BREAK_COMMAND, true);
        OpCodesUtils::set_status_flag(cpu, IGNORED, true);
        OpCodesUtils::push_stack(cpu, addr, cpu.status_register);
        OpCodesUtils::set_status_flag(cpu, INTERRUPT_FLAG, true);
        OpCodesUtils::set_status_flag(cpu, BREAK_COMMAND, false);
        false
    }
    fn step_3(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        cpu.current_state.program_counter = 0;
        addr.addr_read(0xfffe);
        false
    }
    fn step_4(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        cpu.current_state.program_counter = addr.byte as u16;
        addr.addr_read(0xffff);
        false
    }
    fn step_5(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        cpu.current_state.program_counter += (addr.byte as u16) << 8;
        true
    }
}

struct CpuOpNmi {}
impl CpuOperation for CpuOpNmi {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        OpCodesUtils::push_stack(cpu, addr, (cpu.current_state.program_counter >> 8) as u8);
        false
    }
    fn step_1(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        OpCodesUtils::push_stack(cpu, addr, (cpu.current_state.program_counter & 0xff) as u8);
        false
    } 
    fn step_2(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        OpCodesUtils::push_stack(cpu, addr, cpu.status_register);
        false
    }
    fn step_3(&self, _cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        addr.addr_read(0xfffa);
        false
    }
    fn step_4(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        cpu.current_state.program_counter = addr.byte as u16;
        addr.addr_read(0xfffb);
        false
    }
    fn step_5(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        cpu.current_state.program_counter += (addr.byte as u16) << 8;
        true
    }
}

struct CpuOpIrq {}
impl CpuOperation for CpuOpIrq {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        println!("IRQ");
        OpCodesUtils::push_stack(cpu, addr, (cpu.current_state.program_counter >> 8) as u8);
        false
    }
    fn step_1(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        OpCodesUtils::push_stack(cpu, addr, (cpu.current_state.program_counter & 0xff) as u8);
        false
    } 
    fn step_2(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        OpCodesUtils::push_stack(cpu, addr, cpu.status_register);
        false
    }
    fn step_3(&self, _cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        addr.addr_read(0xfffe);
        false
    }
    fn step_4(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        cpu.current_state.program_counter = addr.byte as u16;
        addr.addr_read(0xffff);
        false
    }
    fn step_5(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        cpu.current_state.program_counter += (addr.byte as u16) << 8;
        //cpu.in_interrupt = false;
        true
    }
}

struct CpuOpRti {}
impl CpuOperation for CpuOpRti {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        addr.addr_read(cpu.stack_pointer_page | cpu.stack_pointer as u16);
        false
    }
    fn step_1(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        OpCodesUtils::set_status_flag(cpu, BREAK_COMMAND, false);
        OpCodesUtils::pop_stack(cpu, addr);
        false
    }
    fn step_2(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        cpu.status_register = addr.byte;
        OpCodesUtils::pop_stack(cpu, addr);
        false
    }
    fn step_3(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        cpu.current_state.program_counter = addr.byte as u16;
        OpCodesUtils::pop_stack(cpu, addr);
        false
    }
    fn step_4(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        cpu.current_state.program_counter += (addr.byte as u16) << 8;
        OpCodesUtils::set_status_flag(cpu, BREAK_COMMAND, false);
        OpCodesUtils::set_status_flag(cpu, IGNORED, true);
        true
    }
}

// unofficial opcodes
struct CpuOpSha {}
impl CpuOperation for CpuOpSha {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        let byte = cpu.accumulator & cpu.register_x & (((cpu.lookup_address.address & 0xff00) >> 8) as u8);
        addr.addr_write(cpu.lookup_address.address.wrapping_add(1), byte);
        true
    }
}

struct CpuOpAnc {}
impl CpuOperation for CpuOpAnc {
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        let byte = cpu.lookup_address.byte;
        cpu.accumulator &= byte;
        OpCodesUtils::set_status_flag(cpu, CARRY_FLAG, (cpu.accumulator & 0x80) != 0);
        OpCodesUtils::set_negative_zero(cpu, cpu.accumulator);
        true
    }
}

struct CpuOpArr {}
impl CpuOperation for CpuOpArr {
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        cpu.accumulator &= cpu.lookup_address.byte;
        cpu.accumulator >>= 1;
        if OpCodesUtils::get_status_flag(cpu, CARRY_FLAG) != 0 {
            cpu.accumulator |= 0x80;
        }
        OpCodesUtils::set_status_flag(cpu, CARRY_FLAG, cpu.accumulator & 0x40 != 0);
        OpCodesUtils::set_negative_zero(cpu, cpu.accumulator);
        OpCodesUtils::set_status_flag(cpu, OVERFLOW_FLAG, (cpu.accumulator & 0x40) ^ (cpu.accumulator & 0x20) != 0);
        true
    }
}

struct CpuOpAsr {}
impl CpuOperation for CpuOpAsr {
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        cpu.accumulator &= cpu.lookup_address.byte;
        OpCodesUtils::set_status_flag(cpu, CARRY_FLAG, (cpu.accumulator & 0x01) != 0);
        cpu.accumulator >>= 1;
        OpCodesUtils::set_negative_zero(cpu, cpu.accumulator);
        true
    }
}

struct CpuOpAxs {}
impl CpuOperation for CpuOpAxs {
    fn step_0(&self, _cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        true
    }
}
    
struct CpuOpIsc {}
impl CpuOperation for CpuOpIsc {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        cpu.lookup_address.byte = cpu.lookup_address.byte.overflowing_add(1).0;
        addr.addr_write(cpu.lookup_address.address, addr.byte);
        false
    }
    fn step_1(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        cpu.lookup_address.byte = !cpu.lookup_address.byte;
        let mut carry = 0;
        if OpCodesUtils::get_status_flag(cpu, CARRY_FLAG) > 0 {
            carry = 1;
        }
        let value = cpu.accumulator as u16 + cpu.lookup_address.byte as u16 + carry;
        OpCodesUtils::set_status_flag(cpu, CARRY_FLAG, value > 255);
        OpCodesUtils::set_status_flag(cpu, OVERFLOW_FLAG, (cpu.accumulator as u16 ^ value) & (cpu.lookup_address.byte as u16 ^ value) & 0x80 != 0);
        cpu.accumulator = value as u8;
        OpCodesUtils::set_negative_zero(cpu, cpu.accumulator);
        true
    }
}

struct CpuOpLae {}
impl CpuOperation for CpuOpLae {
    fn step_0(&self, _cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        true
    }
}

struct CpuOpLxa {}
impl CpuOperation for CpuOpLxa {
    fn step_0(&self, _cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        true
    }
}

struct CpuOpSax {}
impl CpuOperation for CpuOpSax {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        let byte: u8 = cpu.accumulator & cpu.register_x;
        addr.addr_write(cpu.lookup_address.address, byte);
        true
    }
}

struct CpuOpShs {}
impl CpuOperation for CpuOpShs {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        let byte = cpu.accumulator & cpu.register_x;
        OpCodesUtils::push_stack(cpu, addr, byte);
        false
    }
    fn step_1(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        let byte = (cpu.accumulator & (cpu.register_x & (cpu.lookup_address.address & 0xff00) as u8)) + 1;
        addr.addr_write(cpu.lookup_address.address, byte);
        true
    }
}

struct CpuOpShx {}
impl CpuOperation for CpuOpShx {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        let byte = cpu.register_x & (((cpu.lookup_address.address & 0xff00) >> 8) + 1) as u8;
        addr.addr_write(cpu.lookup_address.address, byte);
        true
    }
}

struct CpuOpShy {}
impl CpuOperation for CpuOpShy {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        let byte = cpu.register_y & (((cpu.lookup_address.address & 0xff00) >> 8) + 1) as u8;
        addr.addr_write(cpu.lookup_address.address, byte);
        true
    }
}

struct CpuOpSlo {}
impl CpuOperation for CpuOpSlo {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        OpCodesUtils::set_status_flag(cpu, CARRY_FLAG, (cpu.lookup_address.byte & 0x80) != 0);
        cpu.lookup_address.byte <<= 1;
        addr.addr_write(cpu.lookup_address.address, cpu.lookup_address.byte);
        cpu.accumulator |= addr.byte;
        OpCodesUtils::set_negative_zero(cpu, cpu.accumulator);
        true
    }
}

struct CpuOpAne {}
impl CpuOperation for CpuOpAne {
    fn step_0(&self, cpu: &mut M6502, _addr: &mut AddressBus) -> bool {
        let byte = cpu.lookup_address.byte;
        cpu.accumulator &= cpu.register_x;
        cpu.accumulator &= byte;
        OpCodesUtils::set_negative_zero(cpu, cpu.accumulator);
        true
    }
}



// Reset and Interrupts
struct CpuOpReset {}
impl CpuOperation for CpuOpReset {
    fn step_0(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        println!("reset");
        cpu.stack_pointer = 0xff;
        cpu.accumulator = 0;
        cpu.register_x = 0;
        cpu.register_y = 0;
        cpu.status_register = 0;
        OpCodesUtils::set_status_flag(cpu, INTERRUPT_FLAG, true);
        addr.addr_read(RESET_FIRST_READ);
        false
    }
    fn step_1(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        cpu.current_state.program_counter = addr.byte as u16;
        addr.addr_read(RESET_SECOND_READ);
        false
    } 
    fn step_2(&self, cpu: &mut M6502, addr: &mut AddressBus) -> bool {
        cpu.current_state.program_counter += (addr.byte as u16) << 8;
        true
    }
}

