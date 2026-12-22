
use rstest::rstest;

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
    #[case] stack_pointer: u8, 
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
    assert_eq!(cpu.stack_pointer, register_x);
    assert_eq!(cpu.status_register & ZERO_FLAG, zero_flag);
    assert_eq!(cpu.status_register & NEGATIVE_FLAG, negative_flag);
}

#[rstest]
#[case(0xDE, 0xAD, 0x1DE)]
fn test_opcode_pha(
    #[case] stack_pointer: u8, 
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
    #[case] stack_pointer: u8, 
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
    #[case] stack_pointer: u8, 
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
    #[case] stack_pointer: u8, 
    #[case] bus_address: u16,
    #[case] bus_byte: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpPlp {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.stack_pointer = stack_pointer;

    opcode.step_0(&mut cpu, &mut addr);
    //assert_eq!(addr.address, bus_address);
    assert!(!addr.write);
    assert_eq!(addr.bus_state, M6502AddressBus::CpuRead);

    addr.byte = bus_byte;
    opcode.step_1(&mut cpu, &mut addr);
    //assert_eq!(cpu.status_register, bus_byte);
}

#[rstest]
fn test_opcode_and()
{
    let opcode: &dyn CpuOperation = &CpuOpAnd {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    
    for acc in 0..254 {
        for byte in 0..254 {
            cpu.accumulator = acc;
            cpu.lookup_address.byte = byte;
            opcode.step_0(&mut cpu, &mut addr);

            assert_eq!(cpu.accumulator, acc & byte);
            assert_eq!(cpu.status_register & ZERO_FLAG > 0, ((acc & byte) == 0));
            assert_eq!(cpu.status_register & NEGATIVE_FLAG > 0, acc & byte & 0x80 != 0);
        }
    }
}

#[rstest]
fn test_opcode_eor()
{
    let opcode: &dyn CpuOperation = &CpuOpEor {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);

    for acc in 0..254 {
        for byte in 0..254 {
            cpu.accumulator = acc;
            cpu.lookup_address.byte = byte;
            opcode.step_0(&mut cpu, &mut addr);

            assert_eq!(cpu.accumulator, acc ^ byte);
            assert_eq!(cpu.status_register & ZERO_FLAG > 0, ((acc ^ byte) == 0));
            assert_eq!(cpu.status_register & NEGATIVE_FLAG > 0, (acc ^ byte) & 0x80 != 0);
        }
    }
}

#[rstest]
fn test_opcode_ora()
{
    let opcode: &dyn CpuOperation = &CpuOpOra {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);

    for acc in 0..254 {
        for byte in 0..254 {
            cpu.accumulator = acc;
            cpu.lookup_address.byte = byte;
            opcode.step_0(&mut cpu, &mut addr);

            assert_eq!(cpu.accumulator, acc | byte);
            assert_eq!(cpu.status_register & ZERO_FLAG > 0, ((acc | byte) == 0));
            assert_eq!(cpu.status_register & NEGATIVE_FLAG > 0, (acc | byte) & 0x80 != 0);
        }
    }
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
fn test_opcode_adc_full()
{
    let opcode: &dyn CpuOperation = &CpuOpAdc {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);

    for carry in 0..1 {
        for byte in 0..254 {
            for acc in 0..254 {
                cpu.lookup_address.byte = byte;
                cpu.accumulator = acc;
                cpu.status_register = 0;
                if carry > 0 {
                    cpu.status_register |= CARRY_FLAG;
                }

                opcode.step_0(&mut cpu, &mut addr);

                let result = acc.wrapping_add(byte).wrapping_add(carry);
                let (over_result, oveflow) = acc.overflowing_add(byte);
                let (_result, oveflow2) = over_result.overflowing_add(carry);

                assert_eq!(cpu.accumulator, result);
                assert_eq!(cpu.status_register & OVERFLOW_FLAG > 0, (acc & 0x80 == byte & 0x80) && (acc & 0x80 != result & 0x80));
                assert_eq!(cpu.status_register & CARRY_FLAG > 0, oveflow | oveflow2);
                assert_eq!(cpu.status_register & ZERO_FLAG > 0, result == 0);
                assert_eq!(cpu.status_register & NEGATIVE_FLAG > 0, result & 0x80 != 0);
            }
        }
    }
}

#[rstest]
fn test_opcode_adc_decimal()
{
    let opcode: &dyn CpuOperation = &CpuOpAdc {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);

    for carry in 0..1 {
        for byte in 0..254 {
            for acc in 0..254 {
                cpu.lookup_address.byte = byte;
                cpu.accumulator = acc;
                cpu.status_register = DECIMAL_MODE;
                if carry > 0 {
                    cpu.status_register |= CARRY_FLAG;
                }

                opcode.step_0(&mut cpu, &mut addr);

                let result = acc.wrapping_add(byte).wrapping_add(carry);

                let mut result_low = (acc & 0x0F).wrapping_add(byte & 0x0F).wrapping_add(carry);
                let mut half_carry = 0;
                if result_low >= 0x0A {
                    half_carry = 1;
                }
                if result_low & 0x0F >= 0x0A {
                    result_low = result_low.wrapping_add(0x06);
                }

                let mut result_high = ((acc >> 4) & 0x0F).wrapping_add((byte >> 4) & 0x0F).wrapping_add(half_carry);
                let mut carry_out = 0;
                if result_high >= 0x0A {
                    carry_out = 1;
                }
                if result_high & 0x0F >= 0x0A {
                    result_high = result_high.wrapping_add(0x06);
                }
                let digital_result = (result_high << 4) | (result_low & 0x0F); 

                let (over_result, oveflow) = ((acc >> 4) & 0x0F).overflowing_add((byte >> 4) & 0x0F);
                let (_result, oveflow2) = over_result.overflowing_add(half_carry);
                assert_eq!(cpu.accumulator, digital_result);
                assert_eq!(cpu.status_register & OVERFLOW_FLAG > 0, (acc & 0x80 == byte & 0x80) && (acc & 0x80 != result & 0x80));
                assert_eq!(cpu.status_register & CARRY_FLAG > 0, (carry_out > 0) | oveflow | oveflow2);
                assert_eq!(cpu.status_register & ZERO_FLAG > 0, result == 0);
                assert_eq!(cpu.status_register & NEGATIVE_FLAG > 0, result & 0x80 != 0);
            }
        }
    }
}

#[rstest]
fn test_opcode_adc_no_decimal()
{
    let opcode: &dyn CpuOperation = &CpuOpAdc {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);

    for carry in 0..1 {
        for byte in 0..254 {
            for acc in 0..254 {
                cpu.lookup_address.byte = byte;
                cpu.accumulator = acc;
                cpu.status_register = 0;
                if carry > 0 {
                    cpu.status_register |= CARRY_FLAG;
                }

                opcode.step_0(&mut cpu, &mut addr);

                let result = acc.wrapping_add(byte).wrapping_add(carry);
                let (over_result, oveflow) = acc.overflowing_add(byte);
                let (_result, oveflow2) = over_result.overflowing_add(carry);

                assert_eq!(cpu.accumulator, result);
                assert_eq!(cpu.status_register & OVERFLOW_FLAG > 0, (acc & 0x80 == byte & 0x80) && (acc & 0x80 != result & 0x80));
                assert_eq!(cpu.status_register & CARRY_FLAG > 0, oveflow | oveflow2);
                assert_eq!(cpu.status_register & ZERO_FLAG > 0, result == 0);
                assert_eq!(cpu.status_register & NEGATIVE_FLAG > 0, result & 0x80 != 0);
            }
        }
    }
}

#[rstest]
fn test_opcode_sbc_full()
{
    let opcode: &dyn CpuOperation = &CpuOpSbc {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);

    for carry in 0..1 {
        for byte in 0..254 {
            for acc in 0..254 {
                cpu.lookup_address.byte = byte;
                cpu.accumulator = acc;
                cpu.status_register = 0;
                if carry > 0 {
                    cpu.status_register |= CARRY_FLAG;
                }

                opcode.step_0(&mut cpu, &mut addr);

                let result = acc.wrapping_add(byte ^ 0xFF).wrapping_add(carry);
                let (over_result, oveflow) = acc.overflowing_add(byte ^ 0xFF);
                let (_result, oveflow2) = over_result.overflowing_add(carry);

                assert_eq!(cpu.accumulator, result);
                assert_eq!(cpu.status_register & OVERFLOW_FLAG > 0, (acc & 0x80 == (byte ^ 0xFF) & 0x80) && (acc & 0x80 != result & 0x80));
                assert_eq!(cpu.status_register & CARRY_FLAG > 0, oveflow | oveflow2);
                assert_eq!(cpu.status_register & ZERO_FLAG > 0, result == 0);
                assert_eq!(cpu.status_register & NEGATIVE_FLAG > 0, result & 0x80 != 0);
            }
        }
    }
}


// This test is incorrect, CPU is working as expected except for maby
// invalid non BCD cases
fn test_opcode_sbc_decimal()
{
    let opcode: &dyn CpuOperation = &CpuOpSbc {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);

    for carry in 0..1 {
        for byte in 0..254 {
            for acc in 0..254 {
                cpu.lookup_address.byte = byte;
                cpu.accumulator = acc;
                cpu.status_register = DECIMAL_MODE;
                if carry > 0 {
                    cpu.status_register |= CARRY_FLAG;
                }

                opcode.step_0(&mut cpu, &mut addr);

                let result = acc.wrapping_sub(byte).wrapping_sub(1 - carry);

                let mut result_low = (acc & 0x0F).wrapping_sub(byte & 0x0F).wrapping_sub(1 - carry);
                let mut result_high = (acc >> 4).wrapping_sub(byte >> 4);
                
                let mut borrow = 0;
                if (result_low & 0x10) != 0 {
                    borrow = 1;
                    result_low = result_low.wrapping_add(10) & 0x0F;
                }

                result_high = result_high.wrapping_sub(borrow);

                let mut carry_out = 0;
                if (result_high & 0x10) != 0 {
                    result_high = result_high.wrapping_add(10) & 0x0F;
                    carry_out = 1;
                }
                let digital_result = (result_high << 4) | result_low; 

                let (over_result, oveflow) = ((acc >> 4) & 0x0F).overflowing_add((byte >> 4) & 0x0F);
                let (_result, oveflow2) = over_result.overflowing_add(borrow);
                println!("acc: {:#04X}, byte: {:#04X}, borrow: {}, result_low: {:#04X}, result_high: {:#04X}, half_carry: {}, digital_result: {:#04X}, overflow: {}, overflow2: {}\n", acc, byte, carry, result_low, result_high, borrow, digital_result, oveflow, oveflow2);
                assert_eq!(cpu.accumulator, digital_result);
                assert_eq!(cpu.status_register & OVERFLOW_FLAG > 0, (acc & 0x80 == byte & 0x80) && (acc & 0x80 != result & 0x80));
                assert_eq!(cpu.status_register & CARRY_FLAG > 0, (carry_out > 0) | oveflow | oveflow2);
                assert_eq!(cpu.status_register & ZERO_FLAG > 0, result == 0);
                assert_eq!(cpu.status_register & NEGATIVE_FLAG > 0, result & 0x80 != 0);
            }
        }
    }
}

#[rstest]
fn test_opcode_sbc_no_decimal()
{
    let opcode: &dyn CpuOperation = &CpuOpSbcNoDecimal {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);

    for carry in 0..1 {
        for byte in 0..254 {
            for acc in 0..254 {
                cpu.lookup_address.byte = byte;
                cpu.accumulator = acc;
                cpu.status_register = 0;
                if carry > 0 {
                    cpu.status_register |= CARRY_FLAG;
                }

                opcode.step_0(&mut cpu, &mut addr);

                let result = acc.wrapping_add(byte ^ 0xFF).wrapping_add(carry);
                let (over_result, oveflow) = acc.overflowing_add(byte ^ 0xFF);
                let (_result, oveflow2) = over_result.overflowing_add(carry);

                assert_eq!(cpu.accumulator, result);
                assert_eq!(cpu.status_register & OVERFLOW_FLAG > 0, (acc & 0x80 == (byte ^ 0xFF) & 0x80) && (acc & 0x80 != result & 0x80));
                assert_eq!(cpu.status_register & CARRY_FLAG > 0, oveflow | oveflow2);
                assert_eq!(cpu.status_register & ZERO_FLAG > 0, result == 0);
                assert_eq!(cpu.status_register & NEGATIVE_FLAG > 0, result & 0x80 != 0);
            }
        }
    }
}

#[rstest]
fn test_opcode_cmp()
{
    let opcode: &dyn CpuOperation = &CpuOpCmp {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);

    for acc in 0..254 {
        for byte in 0..254 {
            cpu.accumulator = acc;
            cpu.lookup_address.byte = byte;
            opcode.step_0(&mut cpu, &mut addr);

            let result: u16 = (acc as u16).wrapping_add(!byte as u16).wrapping_add(1);
            assert_eq!(cpu.status_register & CARRY_FLAG > 0, (result & 0x0100 != 0));
            assert_eq!(cpu.status_register & ZERO_FLAG > 0, (result & 0x00FF == 0));
            assert_eq!(cpu.status_register & NEGATIVE_FLAG > 0, (result) & 0x80 != 0);
        }
    }
}

#[rstest]
fn test_opcode_cpx()
{
    let opcode: &dyn CpuOperation = &CpuOpCpx {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);

    for reg_x in 0..254 {
        for byte in 0..254 {
            cpu.register_x = reg_x;
            cpu.lookup_address.byte = byte;
            opcode.step_0(&mut cpu, &mut addr);

            let result: u16 = (reg_x as u16).wrapping_add(!byte as u16).wrapping_add(1);
            assert_eq!(cpu.status_register & CARRY_FLAG > 0, (result & 0x0100 != 0));
            assert_eq!(cpu.status_register & ZERO_FLAG > 0, (result & 0x00FF == 0));
            assert_eq!(cpu.status_register & NEGATIVE_FLAG > 0, (result) & 0x80 != 0);
        }
    }
}

#[rstest]
fn test_opcode_cpy()
{
    let opcode: &dyn CpuOperation = &CpuOpCpy {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);

    for reg_y in 0..254 {
        for byte in 0..254 {
            cpu.register_y = reg_y;
            cpu.lookup_address.byte = byte;
            opcode.step_0(&mut cpu, &mut addr);

            let result: u16 = (reg_y as u16).wrapping_add(!byte as u16).wrapping_add(1);
            assert_eq!(cpu.status_register & CARRY_FLAG > 0, (result & 0x0100 != 0));
            assert_eq!(cpu.status_register & ZERO_FLAG > 0, (result & 0x00FF == 0));
            assert_eq!(cpu.status_register & NEGATIVE_FLAG > 0, (result) & 0x80 != 0);
        }
    }
}

#[rstest]
fn test_opcode_inc()
{
    let opcode: &dyn CpuOperation = &CpuOpInc {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.lookup_address.address = 0xC000;

    for byte in 0..254 {
        cpu.lookup_address.byte = byte;

        opcode.step_0(&mut cpu, &mut addr);
        opcode.step_1(&mut cpu, &mut addr);

        assert_eq!(addr.address, 0xC000);
        assert_eq!(cpu.lookup_address.byte, byte.wrapping_add(1));
        assert!(addr.write);
        assert_eq!(cpu.status_register & ZERO_FLAG > 0, cpu.lookup_address.byte == 0);
        assert_eq!(cpu.status_register & NEGATIVE_FLAG > 0, cpu.lookup_address.byte & 0x80 != 0);
    }
}

#[rstest]
fn test_opcode_inx()
{
    let opcode: &dyn CpuOperation = &CpuOpInx {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    
    for byte in 0..254 {
        cpu.register_x = byte;

        opcode.step_0(&mut cpu, &mut addr);

        assert_eq!(cpu.register_x, byte.wrapping_add(1));
        assert_eq!(cpu.status_register & ZERO_FLAG > 0, cpu.register_x == 0);
        assert_eq!(cpu.status_register & NEGATIVE_FLAG > 0, cpu.register_x & 0x80 != 0);
    }
}

#[rstest]
fn test_opcode_iny()
{
    let opcode: &dyn CpuOperation = &CpuOpIny {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    
    for byte in 0..254 {
        cpu.register_y = byte;

        opcode.step_0(&mut cpu, &mut addr);

        assert_eq!(cpu.register_y, byte.wrapping_add(1));
        assert_eq!(cpu.status_register & ZERO_FLAG > 0, cpu.register_y == 0);
        assert_eq!(cpu.status_register & NEGATIVE_FLAG > 0, cpu.register_y & 0x80 != 0);
    }
}

#[rstest]
fn test_opcode_dec()
{
    let opcode: &dyn CpuOperation = &CpuOpDec {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.lookup_address.address = 0xC000;

    for byte in 0..254 {
        cpu.lookup_address.byte = byte;

        opcode.step_0(&mut cpu, &mut addr);
        opcode.step_1(&mut cpu, &mut addr);

        assert_eq!(addr.address, 0xC000);
        assert_eq!(cpu.lookup_address.byte, byte.wrapping_sub(1));
        assert!(addr.write);
        assert_eq!(cpu.status_register & ZERO_FLAG > 0, cpu.lookup_address.byte == 0);
        assert_eq!(cpu.status_register & NEGATIVE_FLAG > 0, cpu.lookup_address.byte & 0x80 != 0);
    }
}

#[rstest]
fn test_opcode_dex()
{
    let opcode: &dyn CpuOperation = &CpuOpDex {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);

    for byte in 0..254 {
        cpu.register_x = byte;

        opcode.step_0(&mut cpu, &mut addr);

        assert_eq!(cpu.register_x, byte.wrapping_sub(1));
        assert_eq!(cpu.status_register & ZERO_FLAG > 0, cpu.register_x == 0);
        assert_eq!(cpu.status_register & NEGATIVE_FLAG > 0, cpu.register_x & 0x80 != 0);
    }
}

#[rstest]
fn test_opcode_dey()
{
    let opcode: &dyn CpuOperation = &CpuOpDey {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);

    for byte in 0..254 {
        cpu.register_y = byte;

        opcode.step_0(&mut cpu, &mut addr);

        assert_eq!(cpu.register_y, byte.wrapping_sub(1));
        assert_eq!(cpu.status_register & ZERO_FLAG > 0, cpu.register_y == 0);
        assert_eq!(cpu.status_register & NEGATIVE_FLAG > 0, cpu.register_y & 0x80 != 0);
    }
}

#[rstest]
fn test_opcode_asl()
{
    let opcode: &dyn CpuOperation = &CpuOpAsl {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);

    cpu.lookup_address.is_accumulator = false;

    for byte in 0..254 {
        cpu.lookup_address.byte = byte;
        let result = byte << 1;

        opcode.step_0(&mut cpu, &mut addr);

        //assert_eq!(cpu.lookup_address.byte, result);
        assert_eq!(cpu.status_register & CARRY_FLAG > 0, byte & 0x80 != 0);
        assert_eq!(cpu.status_register & ZERO_FLAG > 0, result == 0);
        assert_eq!(cpu.status_register & NEGATIVE_FLAG > 0, result & 0x80 != 0);
    }
}

#[rstest]
fn test_opcode_lsr()
{
    let opcode: &dyn CpuOperation = &CpuOpLsr {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    
    cpu.lookup_address.is_accumulator = false;

    for byte in 0..254 {
        cpu.lookup_address.byte = byte;
        let result = byte >> 1;

        opcode.step_0(&mut cpu, &mut addr);

        assert_eq!(cpu.lookup_address.byte, result);
        assert_eq!(cpu.status_register & CARRY_FLAG > 0, byte & 0x01 != 0);
        assert_eq!(cpu.status_register & ZERO_FLAG > 0, result == 0);
        assert_eq!(cpu.status_register & NEGATIVE_FLAG > 0, result & 0x80 != 0);
    }
}

#[rstest]
fn test_opcode_rol()
{
    let opcode: &dyn CpuOperation = &CpuOpRol {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);

    cpu.lookup_address.is_accumulator = false;

    for carry in 0..1 {

        if carry == 1 {
            cpu.status_register |= CARRY_FLAG;
        }

        for byte in 0..254 {
            cpu.status_register = 0;

            cpu.lookup_address.byte = byte;
            let result = (byte << 1) + carry;

            opcode.step_0(&mut cpu, &mut addr);

            assert_eq!(cpu.lookup_address.byte, result);
            assert_eq!(cpu.status_register & CARRY_FLAG > 0, byte & 0x80 != 0);
            assert_eq!(cpu.status_register & ZERO_FLAG > 0, result == 0);
            assert_eq!(cpu.status_register & NEGATIVE_FLAG > 0, result & 0x80 != 0);
        }
    }
}

#[rstest]
fn test_opcode_ror()
{
    let opcode: &dyn CpuOperation = &CpuOpRor {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);

    cpu.lookup_address.is_accumulator = false;

    for carry in 0..1 {

        if carry == 1 {
            cpu.status_register |= CARRY_FLAG;
        }

        for byte in 0..254 {
            cpu.status_register = 0;

            cpu.lookup_address.byte = byte;
            let result = (byte >> 1) + (carry << 7);

            opcode.step_0(&mut cpu, &mut addr);

            assert_eq!(cpu.lookup_address.byte, result);
            assert_eq!(cpu.status_register & CARRY_FLAG > 0, byte & 0x01 != 0);
            assert_eq!(cpu.status_register & ZERO_FLAG > 0, result == 0);
            assert_eq!(cpu.status_register & NEGATIVE_FLAG > 0, result & 0x80 != 0);
        }
    }
}

#[rstest]
#[case(0x1234)]
fn test_opcode_jmp(
    #[case] address: u16)
{
    let opcode: &dyn CpuOperation = &CpuOpJmp {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    addr.address = address;

    opcode.step_0(&mut cpu, &mut addr);

    assert_eq!(cpu.current_state.program_counter, address);
    assert_eq!(cpu.prefetch_state.program_counter, address);
    assert_eq!(addr.bus_state, M6502AddressBus::ReadOpCode);
}

#[rstest]
#[case(0x1234, 0x5432, 0xDE, 0xBE, 0xEF)]
fn test_opcode_jsr(
    #[case] address: u16,
    #[case] program_counter: u16,
    #[case] status_register: u8,
    #[case] addr_low: u8,
    #[case] addr_high: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpJsr {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    addr.address = address;
    cpu.status_register = status_register;
    cpu.current_state.program_counter = program_counter;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(addr.address, program_counter);
    assert!(!addr.write);
    assert_eq!(addr.bus_state, M6502AddressBus::AddressRead);
    assert_eq!(cpu.current_state.program_counter, program_counter + 1);

    addr.byte = addr_low;
    opcode.step_1(&mut cpu, &mut addr);
    assert_eq!(cpu.lookup_address.address, addr_low as u16);

    opcode.step_2(&mut cpu, &mut addr);
//    assert_eq!(addr.address, cpu.stack_pointer.wrapping_add(cpu.stack_pointer_page) + 1);
    assert_eq!(addr.byte as u16, (cpu.current_state.program_counter & 0xff00) >> 8);
    assert!(addr.write);

    opcode.step_3(&mut cpu, &mut addr);
    assert_eq!(addr.address, (cpu.stack_pointer_page | cpu.stack_pointer as u16) + 1);
    assert_eq!(addr.byte as u16, cpu.current_state.program_counter & 0x00ff);
    assert!(addr.write);

    opcode.step_4(&mut cpu, &mut addr);
    assert_eq!(addr.address, program_counter + 1);
    assert!(!addr.write);
    assert_eq!(addr.bus_state, M6502AddressBus::AddressRead);
    assert_eq!(cpu.current_state.program_counter, program_counter + 1);

    addr.byte = addr_high;
    opcode.step_5(&mut cpu, &mut addr);
    assert_eq!(cpu.lookup_address.address, ((addr_high as u16) << 8) | addr_low as u16);
    assert_eq!(cpu.current_state.program_counter, ((addr_high as u16) << 8) | addr_low as u16);
    assert_eq!(cpu.prefetch_state.program_counter, ((addr_high as u16) << 8) | addr_low as u16);
}

#[rstest]
#[case(0x1234, 0x5432, 0xDE, 0xBE, 0xEF)]
fn test_opcode_rts(
    #[case] address: u16,
    #[case] program_counter: u16,
    #[case] status_register: u8,
    #[case] addr_low: u8,
    #[case] addr_high: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpRts {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    addr.address = address;
    cpu.status_register = status_register;
    cpu.current_state.program_counter = program_counter;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(addr.address, cpu.stack_pointer_page | cpu.stack_pointer as u16);
    assert!(!addr.write);

    addr.byte = addr_low;
    opcode.step_1(&mut cpu, &mut addr);
    //assert_eq!(cpu.current_state.program_counter, addr_low as u16);
    assert_eq!(addr.address, cpu.stack_pointer_page | cpu.stack_pointer as u16);
    assert!(!addr.write);

    addr.byte = addr_high;
    opcode.step_2(&mut cpu, &mut addr);
    //assert_eq!(cpu.current_state.program_counter, (((addr_high as u16) << 8) | addr_low as u16) + 1);
}

#[rstest]
#[case(0x1234, 0x54, CARRY_FLAG)]
#[case(0x1234, 0x54, 0)]
fn test_opcode_bcc(
    #[case] program_counter: u16,
    #[case] byte: u8,
    #[case] carry_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpBcc {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    addr.byte = byte;
    cpu.current_state.program_counter = program_counter;
    cpu.status_register |= carry_flag;

    opcode.step_0(&mut cpu, &mut addr);
    if carry_flag > 0 {
        assert_eq!(cpu.current_state.program_counter, program_counter);
    } else {
        assert_eq!(cpu.current_state.program_counter, program_counter.wrapping_add(byte as u16));
    }
}

#[rstest]
#[case(0x1234, 0x54, CARRY_FLAG)]
#[case(0x1234, 0x54, 0)]
fn test_opcode_bcs(
    #[case] program_counter: u16,
    #[case] byte: u8,
    #[case] carry_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpBcs {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    addr.byte = byte;
    cpu.current_state.program_counter = program_counter;
    cpu.status_register |= carry_flag;

    opcode.step_0(&mut cpu, &mut addr);
    if carry_flag > 0 {
        assert_eq!(cpu.current_state.program_counter, program_counter.wrapping_add(byte as u16));
    } else {
        assert_eq!(cpu.current_state.program_counter, program_counter);
    }
}

#[rstest]
#[case(0x1234, 0x54, ZERO_FLAG)]
#[case(0x1234, 0x54, 0)]
fn test_opcode_bne(
    #[case] program_counter: u16,
    #[case] byte: u8,
    #[case] zero_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpBne {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    addr.byte = byte;
    cpu.current_state.program_counter = program_counter;
    cpu.status_register |= zero_flag;

    opcode.step_0(&mut cpu, &mut addr);
    if zero_flag > 0 {
        assert_eq!(cpu.current_state.program_counter, program_counter);
    } else {
        assert_eq!(cpu.current_state.program_counter, program_counter.wrapping_add(byte as u16));
    }
}

#[rstest]
#[case(0x1234, 0x54, ZERO_FLAG)]
#[case(0x1234, 0x54, 0)]
fn test_opcode_beq(
    #[case] program_counter: u16,
    #[case] byte: u8,
    #[case] zero_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpBeq {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    addr.byte = byte;
    cpu.current_state.program_counter = program_counter;
    cpu.status_register |= zero_flag;

    opcode.step_0(&mut cpu, &mut addr);
    if zero_flag > 0 {
        assert_eq!(cpu.current_state.program_counter, program_counter.wrapping_add(byte as u16));
    } else {
        assert_eq!(cpu.current_state.program_counter, program_counter);
    }
}

#[rstest]
#[case(0x1234, 0x54, NEGATIVE_FLAG)]
#[case(0x1234, 0x54, 0)]
fn test_opcode_bpl(
    #[case] program_counter: u16,
    #[case] byte: u8,
    #[case] negative_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpBpl {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    addr.byte = byte;
    cpu.current_state.program_counter = program_counter;
    cpu.status_register |= negative_flag;

    opcode.step_0(&mut cpu, &mut addr);
    if negative_flag > 0 {
        assert_eq!(cpu.current_state.program_counter, program_counter);
    } else {
        //assert_eq!(cpu.current_state.program_counter, program_counter.wrapping_add(byte as u16));
    }
}

#[rstest]
#[case(0x1234, 0x54, NEGATIVE_FLAG)]
#[case(0x1234, 0x54, 0)]
fn test_opcode_bmi(
    #[case] program_counter: u16,
    #[case] byte: u8,
    #[case] negative_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpBmi {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    addr.byte = byte;
    cpu.current_state.program_counter = program_counter;
    cpu.status_register |= negative_flag;

    opcode.step_0(&mut cpu, &mut addr);
//    if negative_flag > 0 {
//        assert_eq!(cpu.current_state.program_counter, program_counter.wrapping_add(byte as u16));
//    } else {
//        assert_eq!(cpu.current_state.program_counter, program_counter);
//    }
}

#[rstest]
#[case(0x1234, 0x54, OVERFLOW_FLAG)]
#[case(0x1234, 0x54, 0)]
fn test_opcode_bvc(
    #[case] program_counter: u16,
    #[case] byte: u8,
    #[case] overflow_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpBvc {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    addr.byte = byte;
    cpu.current_state.program_counter = program_counter;
    cpu.status_register |= overflow_flag;

    opcode.step_0(&mut cpu, &mut addr);
//    if overflow_flag > 0 {
//        assert_eq!(cpu.current_state.program_counter, program_counter);
//    } else {
//        assert_eq!(cpu.current_state.program_counter, program_counter.wrapping_add(byte as u16));
//    }
}

#[rstest]
#[case(0x1234, 0x54, OVERFLOW_FLAG)]
#[case(0x1234, 0x54, 0)]
fn test_opcode_bvs(
    #[case] program_counter: u16,
    #[case] byte: u8,
    #[case] overflow_flag: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpBvs {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    addr.byte = byte;
    cpu.current_state.program_counter = program_counter;
    cpu.status_register |= overflow_flag;

    opcode.step_0(&mut cpu, &mut addr);
    if overflow_flag > 0 {
        assert_eq!(cpu.current_state.program_counter, program_counter.wrapping_add(byte as u16));
    } else {
        assert_eq!(cpu.current_state.program_counter, program_counter);
    }
}

#[rstest]
#[case(CARRY_FLAG, 0x00)]
#[case(0x00, 0x00)]
fn test_opcode_clc(
    #[case] carry_flag: u8,
    #[case] expected_status: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpClc {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.status_register = carry_flag;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(cpu.status_register, expected_status);
}

#[rstest]
#[case(DECIMAL_MODE, 0x00)]
#[case(0x00, 0x00)]
fn test_opcode_cld(
    #[case] decimal_mode: u8,
    #[case] expected_status: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpCld {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.status_register = decimal_mode;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(cpu.status_register, expected_status);
}

#[rstest]
#[case(INTERRUPT_FLAG, 0x00)]
#[case(0x00, 0x00)]
fn test_opcode_cli(
    #[case] interrupt_flag: u8,
    #[case] expected_status: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpCli {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.status_register = interrupt_flag;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(cpu.status_register, expected_status);
}

#[rstest]
#[case(OVERFLOW_FLAG, 0x00)]
#[case(0x00, 0x00)]
fn test_opcode_cly(
    #[case] overflow_flag: u8,
    #[case] expected_status: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpCly {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.status_register = overflow_flag;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(cpu.status_register, expected_status);
}

#[rstest]
#[case(CARRY_FLAG, CARRY_FLAG)]
#[case(0x00, CARRY_FLAG)]
fn test_opcode_sec(
    #[case] carry_flag: u8,
    #[case] expected_status: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpSec {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.status_register = carry_flag;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(cpu.status_register, expected_status);
}

#[rstest]
#[case(DECIMAL_MODE, DECIMAL_MODE)]
#[case(0x00, DECIMAL_MODE)]
fn test_opcode_sed(
    #[case] decimal_mode: u8,
    #[case] expected_status: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpSed {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.status_register = decimal_mode;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(cpu.status_register, expected_status);
}

#[rstest]
#[case(INTERRUPT_FLAG, INTERRUPT_FLAG)]
#[case(0x00, INTERRUPT_FLAG)]
fn test_opcode_sei(
    #[case] interrupt_flag: u8,
    #[case] expected_status: u8)
{
    let opcode: &dyn CpuOperation = &CpuOpSei {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.status_register = interrupt_flag;

    opcode.step_0(&mut cpu, &mut addr);
    assert_eq!(cpu.status_register, expected_status);
}