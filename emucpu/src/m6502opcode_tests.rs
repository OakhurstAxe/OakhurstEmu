
use rstest::rstest;

#[cfg(test)]
use crate::m6502::*;
use crate::m6502_opcodes::*;

#[rstest]
#[case(0x0E, 0x0E, 0x0E, 0, 0)]
#[case(0xDE, 0xDE, 0xDE, NEGATIVE_FLAG, 0)]
#[case(0x00, 0x00, 0x00, 0, ZERO_FLAG)]
fn test_opcode_lax(
    #[case] accumulator: u8, 
    #[case] lookup: u8, 
    #[case] register_x: u8,
    #[case] negative_flag: u8, 
    #[case] zero_flag: u8 ) 
{
    let opcode: &dyn CpuOperation = &CpuOpLax {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.lookup_address.byte = lookup;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(cpu.accumulator, accumulator);
    assert_eq!(cpu.register_x, register_x);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
}

#[rstest]
#[case(0x23, 0x0E, 0x0D, CARRY_FLAG, 0, 0)]
#[case(0x23, 0x43, 0x42, 0, NEGATIVE_FLAG, 0)]
#[case(0x23, 0x24, 0x23, CARRY_FLAG, 0, ZERO_FLAG)]
fn test_opcode_dcp(
    #[case] accumulator: u8, 
    #[case] lookup: u8, 
    #[case] result: u8,
    #[case] carry_flag: u8, 
    #[case] negative_flag: u8, 
    #[case] zero_flag: u8 ) 
{
    let opcode: &dyn CpuOperation = &CpuOpDcp {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.lookup_address.byte = lookup;
    cpu.accumulator = accumulator;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(addr.byte, result);
    assert!(addr.write);
    assert_eq!(cpu.status_register & CARRY_FLAG, carry_flag);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
}

#[rstest]
#[case(0x23, 0x23, 0, 0)]
#[case(0x00, 0x00, ZERO_FLAG, 0)]
#[case(0x80, 0x80, 0, NEGATIVE_FLAG)]
fn test_opcode_lda(    
    #[case] lookup: u8, 
    #[case] result: u8,
    #[case] zero_flag: u8,
    #[case] negative_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpLda {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.lookup_address.byte = lookup;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(cpu.accumulator, result);
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
}

#[rstest]
#[case(0x23, 0x23, 0, 0)]
#[case(0x00, 0x00, ZERO_FLAG, 0)]
#[case(0x80, 0x80, 0, NEGATIVE_FLAG)]
fn test_opcode_ldx(
    #[case] lookup: u8, 
    #[case] result: u8,
    #[case] zero_flag: u8,
    #[case] negative_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpLdx {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.lookup_address.byte = lookup;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(cpu.register_x, result);
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
}

#[rstest]
#[case(0x23, 0x23, 0, 0)]
#[case(0x00, 0x00, ZERO_FLAG, 0)]
#[case(0x80, 0x80, 0, NEGATIVE_FLAG)]
fn test_opcode_ldy(
    #[case] lookup: u8, 
    #[case] result: u8,
    #[case] zero_flag: u8,
    #[case] negative_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpLdy {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.lookup_address.byte = lookup;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(cpu.register_y, result);
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
}

#[rstest]
#[case(0x23)]
fn test_opcode_sta(
    #[case] accumulator: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpSta {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.accumulator = accumulator;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(addr.byte, accumulator);
    assert!(addr.write);
}

#[rstest]
#[case(0x23)]
fn test_opcode_sta_absy(
    #[case] accumulator: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpStaAbsY {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.accumulator = accumulator;

    assert!(!opcode.step_0(&mut cpu, &mut addr));
    assert_eq!(addr.byte, accumulator);
    assert!(addr.write);
}

#[rstest]
#[case(0x23)]
fn test_opcode_stx(
    #[case] register_x: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpStx {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.register_x = register_x;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(addr.byte, register_x);
    assert!(addr.write);
}

#[rstest]
#[case(0x23)]
fn test_opcode_sty(
    #[case] register_y: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpSty {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.register_y = register_y;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(addr.byte, register_y);
    assert!(addr.write);
}

#[rstest]
#[case(0x23, 0, 0)]
#[case(0x00, ZERO_FLAG, 0)]
#[case(0x83, 0, NEGATIVE_FLAG)]
fn test_opcode_tax( 
    #[case] accumulator: u8, 
    #[case] zero_flag: u8,
    #[case] negative_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpTax {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.accumulator = accumulator;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(cpu.register_x, accumulator);
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
}

#[rstest]
#[case(0x23, 0, 0)]
#[case(0x00, ZERO_FLAG, 0)]
#[case(0x83, 0, NEGATIVE_FLAG)]
fn test_opcode_tay(
    #[case] accumulator: u8, 
    #[case] zero_flag: u8,
    #[case] negative_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpTay {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.accumulator = accumulator;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(cpu.register_y, accumulator);
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
}

#[rstest]
#[case(0x23, 0, 0)]
#[case(0x00, ZERO_FLAG, 0)]
#[case(0x83, 0, NEGATIVE_FLAG)]
fn test_opcode_txa(
    #[case] register_x: u8, 
    #[case] zero_flag: u8,
    #[case] negative_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpTxa {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.register_x = register_x;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(cpu.accumulator, register_x);
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
}

#[rstest]
#[case(0x23, 0, 0)]
#[case(0x00, ZERO_FLAG, 0)]
#[case(0x83, 0, NEGATIVE_FLAG)]
fn test_opcode_tya(
    #[case] register_y: u8, 
    #[case] zero_flag: u8,
    #[case] negative_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpTya {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.register_y = register_y;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(cpu.accumulator, register_y);
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
}

#[rstest]
#[case(0x23, 0, 0)]
#[case(0x00, ZERO_FLAG, 0)]
#[case(0x83, 0, NEGATIVE_FLAG)]
fn test_opcode_tsx(
    #[case] stack_pointer: u16, 
    #[case] zero_flag: u8,
    #[case] negative_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpTsx {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.stack_pointer = stack_pointer;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(cpu.register_x, stack_pointer as u8);
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
}

#[rstest]
#[case(0x23, 0, 0)]
#[case(0x00, 0, 0)] // TXS does not affect flags
#[case(0x83, 0, 0)]
fn test_opcode_txs(
    #[case] register_x: u8, 
    #[case] zero_flag: u8,
    #[case] negative_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpTxs {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.register_x = register_x;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(cpu.stack_pointer, register_x as u16);
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
}

#[rstest]
#[case(0xDE, 0xAD, 0x1DE)]
fn test_opcode_pha(
    #[case] stack_pointer: u16, 
    #[case] accumulator: u8,
    #[case] bus_address: u16)
{
    let opcode: &dyn CpuOperation = &CpuOpPha {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.stack_pointer = stack_pointer;
    cpu.accumulator = accumulator;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(addr.address, bus_address);
    assert_eq!(addr.byte, accumulator);
    assert!(addr.write);
}

#[rstest]
#[case(0xDE, 0xAD, 0x1DE, 0x30)]
fn test_opcode_php(
    #[case] stack_pointer: u16, 
    #[case] status_register: u8,
    #[case] bus_address: u16,
    #[case] flags: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpPhp {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.stack_pointer = stack_pointer;
    cpu.status_register = status_register;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(addr.address, bus_address);
    assert_eq!(addr.byte, status_register | flags); // Pushes these flags
    assert!(addr.write);
}

#[rstest]
#[case(0xDE, 0x1DF, 0xEF)]
fn test_opcode_pla(
    #[case] stack_pointer: u16, 
    #[case] bus_address: u16,
    #[case] bus_byte: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpPla {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.stack_pointer = stack_pointer;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(addr.address, bus_address);
    assert!(!addr.write);
    assert_eq!(addr.bus_state, M6502AddressBus::CpuRead);

    addr.byte = bus_byte;
    opcode.step_1(&mut cpu, &mut addr);
    assert_eq!(cpu.accumulator, bus_byte);
}

#[rstest]
#[case(0xDE, 0x1DF, 0xEF)]
fn test_opcode_plp(
    #[case] stack_pointer: u16, 
    #[case] bus_address: u16,
    #[case] bus_byte: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpPlp {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.stack_pointer = stack_pointer;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(addr.address, bus_address);
    assert!(!addr.write);
    assert_eq!(addr.bus_state, M6502AddressBus::CpuRead);

    addr.byte = bus_byte;
    opcode.step_1(&mut cpu, &mut addr);
    assert_eq!(cpu.status_register, bus_byte);
}

#[rstest]
#[case(0x23, 0x17, 0, 0)]
#[case(0x80, 0x08, ZERO_FLAG, 0)]
#[case(0x81, 0xF4, 0, NEGATIVE_FLAG)]
fn test_opcode_and(
    #[case] accumulator: u8, 
    #[case] byte: u8,
    #[case] zero_flag: u8,
    #[case] negative_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpAnd {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.accumulator = accumulator;
    cpu.lookup_address.byte = byte;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(cpu.accumulator, accumulator & byte);
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
}

#[rstest]
#[case(0x23, 0x17, 0, 0)]
#[case(0x80, 0x80, ZERO_FLAG, 0)]
#[case(0x81, 0x04, 0, NEGATIVE_FLAG)]
fn test_opcode_eor(
    #[case] accumulator: u8, 
    #[case] byte: u8,
    #[case] zero_flag: u8,
    #[case] negative_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpEor {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.accumulator = accumulator;
    cpu.lookup_address.byte = byte;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(cpu.accumulator, accumulator ^ byte);
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
}

#[rstest]
#[case(0x23, 0x17, 0, 0)]
#[case(0x00, 0x00, ZERO_FLAG, 0)]
#[case(0x01, 0x84, 0, NEGATIVE_FLAG)]
fn test_opcode_ora(
    #[case] accumulator: u8, 
    #[case] byte: u8,
    #[case] zero_flag: u8,
    #[case] negative_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpOra {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.accumulator = accumulator;
    cpu.lookup_address.byte = byte;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(cpu.accumulator, accumulator | byte);
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
}

#[rstest]
#[case(0x40, 0x00, ZERO_FLAG, 0, 0)]
#[case(0x80, 0x84, 0, NEGATIVE_FLAG, 0)]
#[case(0x40, 0x40, 0, 0, OVERFLOW_FLAG)]
fn test_opcode_bit(
    #[case] accumulator: u8, 
    #[case] byte: u8,
    #[case] zero_flag: u8,
    #[case] negative_flag: u8,
    #[case] overflow_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpBit {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.accumulator = accumulator;
    cpu.lookup_address.byte = byte;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
    assert_eq!(cpu.status_register & OVERFLOW_FLAG, overflow_flag);
}

#[rstest]
#[case(0x24, 0x17, DECIMAL_MODE, 0, 0x41, 0, 0, 0, 0)]
#[case(0x80, 0xF7, DECIMAL_MODE, 0, 0x77, OVERFLOW_FLAG, CARRY_FLAG, 0, 0)]
#[case(0x80, 0x87, DECIMAL_MODE, 0, 0x07, OVERFLOW_FLAG, CARRY_FLAG, 0, 0)]
#[case(0x80, 0x17, DECIMAL_MODE, 0, 0x97, 0, 0, NEGATIVE_FLAG, 0)]
#[case(0x00, 0x00, DECIMAL_MODE, 0, 0x00, 0, 0, 0, ZERO_FLAG)]
#[case(0x50, 0x10, 0, 0, 0x60, 0, 0, 0, 0)]
#[case(0x50, 0x50, 0, CARRY_FLAG, 0xA1, OVERFLOW_FLAG, 0, NEGATIVE_FLAG, 0)]
#[case(0x50, 0x90, 0, 0, 0xE0, 0, 0, NEGATIVE_FLAG, 0)]
#[case(0x50, 0xD0, 0, CARRY_FLAG, 0x21, 0, CARRY_FLAG, 0, 0)]
#[case(0xD0, 0x10, 0, 0, 0xE0, 0, 0, NEGATIVE_FLAG, 0)]
#[case(0xD0, 0x50, 0, CARRY_FLAG, 0x21, 0, CARRY_FLAG, 0, 0)]
#[case(0xD0, 0x90, 0, 0, 0x60, OVERFLOW_FLAG, CARRY_FLAG, 0, 0)]
#[case(0xD0, 0xD0, 0, CARRY_FLAG, 0xA1, 0, CARRY_FLAG, NEGATIVE_FLAG, 0)]
fn test_opcode_adc(
    #[case] accumulator: u8,
    #[case] byte: u8, 
    #[case] decimal_mode: u8,
    #[case] carry_flag_in: u8,
    #[case] result: u8,
    #[case] overflow_flag: u8,
    #[case] carry_flag_out: u8,
    #[case] negative_flag: u8,
    #[case] zero_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpAdc {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.lookup_address.byte = byte;
    cpu.accumulator = accumulator;
    cpu.status_register = decimal_mode | carry_flag_in;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(cpu.accumulator, result);
    assert_eq!(cpu.status_register & OVERFLOW_FLAG, overflow_flag);
    assert_eq!(cpu.status_register & CARRY_FLAG, carry_flag_out);
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
}

#[rstest]
#[case(0x50, 0x10, DECIMAL_MODE, 0, 0x60, 0, 0, 0, 0)]
#[case(0x50, 0x50, DECIMAL_MODE, CARRY_FLAG, 0xA1, OVERFLOW_FLAG, 0, NEGATIVE_FLAG, 0)]
#[case(0x50, 0x90, DECIMAL_MODE, 0, 0xE0, 0, 0, NEGATIVE_FLAG, 0)]
#[case(0x50, 0xD0, DECIMAL_MODE, CARRY_FLAG, 0x21, 0, CARRY_FLAG, 0, 0)]
#[case(0xD0, 0x10, DECIMAL_MODE, 0, 0xE0, 0, 0, NEGATIVE_FLAG, 0)]
#[case(0xD0, 0x50, DECIMAL_MODE, CARRY_FLAG, 0x21, 0, CARRY_FLAG, 0, 0)]
#[case(0xD0, 0x90, DECIMAL_MODE, 0, 0x60, OVERFLOW_FLAG, CARRY_FLAG, 0, 0)]
#[case(0xD0, 0xD0, DECIMAL_MODE, CARRY_FLAG, 0xA1, 0, CARRY_FLAG, NEGATIVE_FLAG, 0)]
fn test_opcode_adc_no_decimal(
    #[case] accumulator: u8,
    #[case] byte: u8, 
    #[case] decimal_mode: u8,
    #[case] carry_flag_in: u8,
    #[case] result: u8,
    #[case] overflow_flag: u8,
    #[case] carry_flag_out: u8,
    #[case] negative_flag: u8,
    #[case] zero_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpAdcNoDecimal {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.lookup_address.byte = byte;
    cpu.accumulator = accumulator;
    cpu.status_register = decimal_mode | carry_flag_in;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(cpu.accumulator, result);
    assert_eq!(cpu.status_register & OVERFLOW_FLAG, overflow_flag);
    assert_eq!(cpu.status_register & CARRY_FLAG, carry_flag_out);
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
}

#[rstest]
#[case(0x24, 0x17, DECIMAL_MODE, 0, 0x06, 0, CARRY_FLAG, 0, 0)]
#[case(0x80, 0xF7, DECIMAL_MODE, 0, 0x22, 0, 0, NEGATIVE_FLAG, 0)]
#[case(0x80, 0x87, DECIMAL_MODE, 0, 0x92, 0, 0, NEGATIVE_FLAG, 0)]
#[case(0x80, 0x17, DECIMAL_MODE, 0, 0x62, OVERFLOW_FLAG, CARRY_FLAG, 0, 0)]
#[case(0x00, 0x00, DECIMAL_MODE, CARRY_FLAG, 0x00, 0, CARRY_FLAG, 0, ZERO_FLAG)]
#[case(0x50, 0xF0, 0, 0, 0x5F, 0, 0, 0, 0)]
#[case(0x50, 0xB0, 0, CARRY_FLAG, 0xA0, OVERFLOW_FLAG, 0, NEGATIVE_FLAG, 0)]
#[case(0x50, 0x70, 0, 0, 0xDF, 0, 0, NEGATIVE_FLAG, 0)]
#[case(0x50, 0x30, 0, CARRY_FLAG, 0x20, 0, CARRY_FLAG, 0, 0)]
#[case(0xD0, 0xF0, 0, 0, 0xDF, 0, 0, NEGATIVE_FLAG, 0)]
#[case(0xD0, 0xB0, 0, CARRY_FLAG, 0x20, 0, CARRY_FLAG, 0, 0)]
#[case(0xD0, 0x70, 0, 0, 0x5F, OVERFLOW_FLAG, CARRY_FLAG, 0, 0)]
#[case(0xD0, 0x30, 0, CARRY_FLAG, 0xA0, 0, CARRY_FLAG, NEGATIVE_FLAG, 0)]
fn test_opcode_sbc(
    #[case] accumulator: u8,
    #[case] byte: u8, 
    #[case] decimal_mode: u8,
    #[case] carry_flag_in: u8,
    #[case] result: u8,
    #[case] overflow_flag: u8,
    #[case] carry_flag_out: u8,
    #[case] negative_flag: u8,
    #[case] zero_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpSbc {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.lookup_address.byte = byte;
    cpu.accumulator = accumulator;
    cpu.status_register = decimal_mode | carry_flag_in;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(cpu.accumulator, result);
    assert_eq!(cpu.status_register & OVERFLOW_FLAG, overflow_flag);
    assert_eq!(cpu.status_register & CARRY_FLAG, carry_flag_out);
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
}

#[rstest]
#[case(0x50, 0xF0, DECIMAL_MODE, 0, 0x5F, 0, 0, 0, 0)]
#[case(0x50, 0xB0, DECIMAL_MODE, CARRY_FLAG, 0xA0, OVERFLOW_FLAG, 0, NEGATIVE_FLAG, 0)]
#[case(0x50, 0x70, DECIMAL_MODE, 0, 0xDF, 0, 0, NEGATIVE_FLAG, 0)]
#[case(0x50, 0x30, DECIMAL_MODE, CARRY_FLAG, 0x20, 0, CARRY_FLAG, 0, 0)]
#[case(0xD0, 0xF0, DECIMAL_MODE, 0, 0xDF, 0, 0, NEGATIVE_FLAG, 0)]
#[case(0xD0, 0xB0, DECIMAL_MODE, CARRY_FLAG, 0x20, 0, CARRY_FLAG, 0, 0)]
#[case(0xD0, 0x70, DECIMAL_MODE, 0, 0x5F, OVERFLOW_FLAG, CARRY_FLAG, 0, 0)]
#[case(0xD0, 0x30, DECIMAL_MODE, CARRY_FLAG, 0xA0, 0, CARRY_FLAG, NEGATIVE_FLAG, 0)]
fn test_opcode_sbc_no_decimal(
    #[case] accumulator: u8,
    #[case] byte: u8, 
    #[case] decimal_mode: u8,
    #[case] carry_flag_in: u8,
    #[case] result: u8,
    #[case] overflow_flag: u8,
    #[case] carry_flag_out: u8,
    #[case] negative_flag: u8,
    #[case] zero_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpSbcNoDecimal {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.lookup_address.byte = byte;
    cpu.accumulator = accumulator;
    cpu.status_register = decimal_mode | carry_flag_in;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(cpu.accumulator, result);
    assert_eq!(cpu.status_register & OVERFLOW_FLAG, overflow_flag);
    assert_eq!(cpu.status_register & CARRY_FLAG, carry_flag_out);
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
}

#[rstest]
#[case(0x80, 0x80, ZERO_FLAG, 0, CARRY_FLAG)]
#[case(0x91, 0x04, 0, NEGATIVE_FLAG, CARRY_FLAG)]
#[case(0x91, 0xA0, 0, NEGATIVE_FLAG, 0)]
#[case(0x23, 0x17, 0, 0, CARRY_FLAG)]
fn test_opcode_cmp(
    #[case] accumulator: u8, 
    #[case] byte: u8,
    #[case] zero_flag: u8,
    #[case] negative_flag: u8,
    #[case] carry_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpCmp {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.accumulator = accumulator;
    cpu.lookup_address.byte = byte;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
    assert_eq!(cpu.status_register & CARRY_FLAG, carry_flag);
}

#[rstest]
#[case(0x80, 0x80, ZERO_FLAG, 0, CARRY_FLAG)]
#[case(0x91, 0x04, 0, NEGATIVE_FLAG, CARRY_FLAG)]
#[case(0x91, 0xA0, 0, NEGATIVE_FLAG, 0)]
#[case(0x23, 0x17, 0, 0, CARRY_FLAG)]
fn test_opcode_cpx(
    #[case] register_x: u8, 
    #[case] byte: u8,
    #[case] zero_flag: u8,
    #[case] negative_flag: u8,
    #[case] carry_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpCpx {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.register_x = register_x;
    cpu.lookup_address.byte = byte;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
    assert_eq!(cpu.status_register & CARRY_FLAG, carry_flag);
}

#[rstest]
#[case(0x80, 0x80, ZERO_FLAG, 0, CARRY_FLAG)]
#[case(0x91, 0x04, 0, NEGATIVE_FLAG, CARRY_FLAG)]
#[case(0x91, 0xA0, 0, NEGATIVE_FLAG, 0)]
#[case(0x23, 0x17, 0, 0, CARRY_FLAG)]
fn test_opcode_cpy(
    #[case] register_y: u8, 
    #[case] byte: u8,
    #[case] zero_flag: u8,
    #[case] negative_flag: u8,
    #[case] carry_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpCpy {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.register_y = register_y;
    cpu.lookup_address.byte = byte;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
    assert_eq!(cpu.status_register & CARRY_FLAG, carry_flag);
}

#[rstest]
#[case(0x80, 0xFF, ZERO_FLAG, 0)]
#[case(0x91, 0x80, 0, NEGATIVE_FLAG)]
#[case(0x23, 0x12, 0, 0)]
fn test_opcode_inc(
    #[case] address: u16, 
    #[case] byte: u8,
    #[case] zero_flag: u8,
    #[case] negative_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpInc {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.lookup_address.address = address;
    cpu.lookup_address.byte = byte;

    opcode.step_0(&mut cpu, &mut addr);
    opcode.step_1(&mut cpu, &mut addr);

    assert_eq!(addr.address, address);
    assert_eq!(addr.byte, byte.wrapping_add(1));
    assert!(addr.write);
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
}

#[rstest]
#[case(0xFF, ZERO_FLAG, 0)]
#[case(0x80, 0, NEGATIVE_FLAG)]
#[case(0x12, 0, 0)]
fn test_opcode_inx(
    #[case] register_x: u8,
    #[case] zero_flag: u8,
    #[case] negative_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpInx {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.register_x = register_x;

    opcode.step_0(&mut cpu, &mut addr);
    opcode.step_1(&mut cpu, &mut addr);

    assert_eq!(cpu.register_x, register_x.wrapping_add(1));
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
}

#[rstest]
#[case(0xFF, ZERO_FLAG, 0)]
#[case(0x80, 0, NEGATIVE_FLAG)]
#[case(0x12, 0, 0)]
fn test_opcode_iny(
    #[case] register_y: u8,
    #[case] zero_flag: u8,
    #[case] negative_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpIny {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.register_y = register_y;

    opcode.step_0(&mut cpu, &mut addr);
    opcode.step_1(&mut cpu, &mut addr);

    assert_eq!(cpu.register_y, register_y.wrapping_add(1));
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
}

#[rstest]
#[case(0x80, 0x01, ZERO_FLAG, 0)]
#[case(0x91, 0x81, 0, NEGATIVE_FLAG)]
#[case(0x23, 0x12, 0, 0)]
fn test_opcode_dec(
    #[case] address: u16, 
    #[case] byte: u8,
    #[case] zero_flag: u8,
    #[case] negative_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpDec {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.lookup_address.address = address;
    cpu.lookup_address.byte = byte;

    opcode.step_0(&mut cpu, &mut addr);
    opcode.step_1(&mut cpu, &mut addr);

    assert_eq!(addr.address, address);
    assert_eq!(addr.byte, byte.wrapping_sub(1));
    assert!(addr.write);
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
}

#[rstest]
#[case(0x01, ZERO_FLAG, 0)]
#[case(0x82, 0, NEGATIVE_FLAG)]
#[case(0x12, 0, 0)]
fn test_opcode_dex(
    #[case] register_x: u8,
    #[case] zero_flag: u8,
    #[case] negative_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpDex {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.register_x = register_x;

    opcode.step_0(&mut cpu, &mut addr);
    opcode.step_1(&mut cpu, &mut addr);

    assert_eq!(cpu.register_x, register_x.wrapping_sub(1));
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
}

#[rstest]
#[case(0x01, ZERO_FLAG, 0)]
#[case(0x82, 0, NEGATIVE_FLAG)]
#[case(0x12, 0, 0)]
fn test_opcode_dey(
    #[case] register_y: u8,
    #[case] zero_flag: u8,
    #[case] negative_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpDey {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.register_y = register_y;

    opcode.step_0(&mut cpu, &mut addr);
    opcode.step_1(&mut cpu, &mut addr);

    assert_eq!(cpu.register_y, register_y.wrapping_sub(1));
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
}

#[rstest]
#[case(0x00, 0x01, true, 0x1234, 0x02, 0, 0, 0)]
#[case(0x01, 0x00, false, 0x1234, 0x02, 0, 0, 0)]
#[case(0x81, 0x00, false, 0x1234, 0x02, CARRY_FLAG, 0, 0)]
#[case(0x41, 0x00, false, 0x1234, 0x82, 0, NEGATIVE_FLAG, 0)]
#[case(0x80, 0x00, false, 0x1234, 0x00, CARRY_FLAG, 0, ZERO_FLAG)]
fn test_opcode_asl(
    #[case] byte: u8,
    #[case] accumulator: u8,
    #[case] use_accumulator: bool,
    #[case] address: u16,
    #[case] result: u8,
    #[case] carry_flag: u8,
    #[case] negative_flag: u8,
    #[case] zero_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpAsl {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.lookup_address.byte = byte;
    cpu.accumulator = accumulator;
    cpu.lookup_address.is_accumulator = use_accumulator;
    cpu.lookup_address.address = address;

    opcode.step_0(&mut cpu, &mut addr);

    if use_accumulator {
        assert_eq!(cpu.accumulator, result);
    } else {
        assert_eq!(addr.byte, result);
        assert_eq!(addr.address, address);
        assert!(addr.write);
    }
    assert_eq!(cpu.status_register & CARRY_FLAG, carry_flag);
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
}

#[rstest]
#[case(0x00, 0x80, true, 0x1234, 0x40, 0, 0, 0)]
#[case(0x04, 0x00, false, 0x1234, 0x02, 0, 0, 0)]
#[case(0x05, 0x00, false, 0x1234, 0x02, CARRY_FLAG, 0, 0)]
#[case(0x01, 0x00, false, 0x1234, 0x00, CARRY_FLAG, 0, ZERO_FLAG)]
fn test_opcode_lsr(
    #[case] byte: u8,
    #[case] accumulator: u8,
    #[case] use_accumulator: bool,
    #[case] address: u16,
    #[case] result: u8,
    #[case] carry_flag: u8,
    #[case] negative_flag: u8,
    #[case] zero_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpLsr {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.lookup_address.byte = byte;
    cpu.accumulator = accumulator;
    cpu.lookup_address.is_accumulator = use_accumulator;
    cpu.lookup_address.address = address;

    opcode.step_0(&mut cpu, &mut addr);

    if use_accumulator {
        assert_eq!(cpu.accumulator, result);
    } else {
        assert_eq!(addr.byte, result);
        assert_eq!(addr.address, address);
        assert!(addr.write);
    }
    assert_eq!(cpu.status_register & CARRY_FLAG, carry_flag);
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
}

#[rstest]
#[case(0x00, 0x01, 0, true, 0x1234, 0x02, 0, 0, 0)]
#[case(0x01, 0x00, 0, false, 0x1234, 0x02, 0, 0, 0)]
#[case(0x81, 0x00, 0, false, 0x1234, 0x02, CARRY_FLAG, 0, 0)]
#[case(0x41, 0x00, 0, false, 0x1234, 0x82, 0, NEGATIVE_FLAG, 0)]
#[case(0x80, 0x00, 0, false, 0x1234, 0x00, CARRY_FLAG, 0, ZERO_FLAG)]
#[case(0x00, 0x00, CARRY_FLAG, false, 0x1234, 0x01, 0, 0, 0)]
fn test_opcode_rol(
    #[case] byte: u8,
    #[case] accumulator: u8,
    #[case] carry_flag_in: u8,
    #[case] use_accumulator: bool,
    #[case] address: u16,
    #[case] result: u8,
    #[case] carry_flag_out: u8,
    #[case] negative_flag: u8,
    #[case] zero_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpRol {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.lookup_address.byte = byte;
    cpu.accumulator = accumulator;
    cpu.lookup_address.is_accumulator = use_accumulator;
    cpu.lookup_address.address = address;
    cpu.status_register |= carry_flag_in;

    opcode.step_0(&mut cpu, &mut addr);

    if use_accumulator {
        assert_eq!(cpu.accumulator, result);
    } else {
        assert_eq!(addr.byte, result);
        assert_eq!(addr.address, address);
        assert!(addr.write);
    }
    assert_eq!(cpu.status_register & CARRY_FLAG, carry_flag_out);
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
}

#[rstest]
#[case(0x00, 0x80, 0, true, 0x1234, 0x40, 0, 0, 0)]
#[case(0x04, 0x00, 0, false, 0x1234, 0x02, 0, 0, 0)]
#[case(0x05, 0x00, 0, false, 0x1234, 0x02, CARRY_FLAG, 0, 0)]
#[case(0x01, 0x00, 0, false, 0x1234, 0x00, CARRY_FLAG, 0, ZERO_FLAG)]
#[case(0x00, 0x00, CARRY_FLAG, false, 0x1234, 0x80, 0, NEGATIVE_FLAG, 0)]
fn test_opcode_ror(
    #[case] byte: u8,
    #[case] accumulator: u8,
    #[case] carry_flag_in: u8,
    #[case] use_accumulator: bool,
    #[case] address: u16,
    #[case] result: u8,
    #[case] carry_flag_out: u8,
    #[case] negative_flag: u8,
    #[case] zero_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpRor {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.lookup_address.byte = byte;
    cpu.accumulator = accumulator;
    cpu.lookup_address.is_accumulator = use_accumulator;
    cpu.lookup_address.address = address;
    cpu.status_register |= carry_flag_in;

    opcode.step_0(&mut cpu, &mut addr);

    if use_accumulator {
        assert_eq!(cpu.accumulator, result);
    } else {
        assert_eq!(addr.byte, result);
        assert_eq!(addr.address, address);
        assert!(addr.write);
    }
    assert_eq!(cpu.status_register & CARRY_FLAG, carry_flag_out);
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
}

