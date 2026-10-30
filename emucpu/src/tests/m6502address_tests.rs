use emucpu::{m6502::{AddressBus, M6502, M6502AddressBus}, m6502_address::{*}};

#[test]
fn test_address_method_null() {
    let address_method: &dyn AddressMethod = &AddressMethodNull {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);

    address_method.step_0(&mut cpu, &mut addr);
    assert_eq!(cpu.lookup_address.address, 0);
}

#[test]
fn test_address_method_accumulator() {
    let address_method: &dyn AddressMethod = &AddressMethodAccumulator {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.accumulator = 0xAB;

    address_method.step_0(&mut cpu, &mut addr);
    assert_eq!(cpu.lookup_address.address, 0xAB);
    assert_eq!(cpu.lookup_address.byte, 0xAB);
    assert!(cpu.lookup_address.is_accumulator);
}

#[test]
fn test_address_method_immediate() {
    let address_method: &dyn AddressMethod = &AddressMethodImmediate {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.current_state.program_counter = 0xAB;

    address_method.step_0(&mut cpu, &mut addr);
    assert_eq!(addr.address, 0xAB);
    assert_eq!(addr.bus_state, M6502AddressBus::CpuRead);
    assert_eq!(cpu.current_state.program_counter, 0xAC);
}

#[test]
fn test_address_method_zero() {
    let address_method: &dyn AddressMethod = &AddressMethodZero {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.current_state.program_counter = 0xAB;

    address_method.step_0(&mut cpu, &mut addr);
    assert_eq!(addr.address, 0xAB);
    assert_eq!(addr.bus_state, M6502AddressBus::AddressRead);
    assert_eq!(cpu.current_state.program_counter, 0xAC);
    addr.byte = 0xDE;

    address_method.step_1(&mut cpu, &mut addr);
    assert_eq!(addr.address, 0xDE);
    assert_eq!(addr.bus_state, M6502AddressBus::CpuRead);
}

#[test]
fn test_address_method_zero_x() {
    let address_method: &dyn AddressMethod = &AddressMethodZeroX {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.current_state.program_counter = 0xAB;
    cpu.register_x = 5;

    address_method.step_0(&mut cpu, &mut addr);
    assert_eq!(addr.address, 0xAB);
    assert_eq!(addr.bus_state, M6502AddressBus::AddressRead);
    assert_eq!(cpu.current_state.program_counter, 0xAC);
    addr.byte = 0xDE;

    address_method.step_1(&mut cpu, &mut addr);
    assert_eq!(addr.address, 0xDE + (cpu.register_x as u16));
    assert_eq!(addr.bus_state, M6502AddressBus::CpuRead);
}

#[test]
fn test_address_method_zero_y() {
    let address_method: &dyn AddressMethod = &AddressMethodZeroY {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.current_state.program_counter = 0xAB;
    cpu.register_y = 5;

    address_method.step_0(&mut cpu, &mut addr);
    assert_eq!(addr.address, 0xAB);
    assert_eq!(addr.bus_state, M6502AddressBus::AddressRead);
    assert_eq!(cpu.current_state.program_counter, 0xAC);
    addr.byte = 0xDE;

    address_method.step_1(&mut cpu, &mut addr);
    assert_eq!(addr.address, 0xDE + (cpu.register_y as u16));
    assert_eq!(addr.bus_state, M6502AddressBus::CpuRead);
}

#[test]
fn test_address_method_absolute() {
    let address_method: &dyn AddressMethod = &AddressMethodAbsolute {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.current_state.program_counter = 0xAB;

    address_method.step_0(&mut cpu, &mut addr);
    assert_eq!(addr.address, 0xAB);
    assert_eq!(addr.bus_state, M6502AddressBus::AddressRead);
    assert_eq!(cpu.current_state.program_counter, 0xAC);
    addr.byte = 0xAD;

    address_method.step_1(&mut cpu, &mut addr);
    assert_eq!(cpu.lookup_address.address, 0xAD);
    assert_eq!(addr.bus_state, M6502AddressBus::AddressRead);
    assert_eq!(cpu.current_state.program_counter, 0xAD);
    addr.byte = 0xDE;

    address_method.step_2(&mut cpu, &mut addr);
    assert_eq!(cpu.lookup_address.address, 0xDEAD);
    assert_eq!(addr.bus_state, M6502AddressBus::CpuRead);
    assert_eq!(cpu.current_state.program_counter, 0xAD);
}

#[test]
fn test_address_method_absolute_x() {
    let address_method: &dyn AddressMethod = &AddressMethodAbsoluteX {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.current_state.program_counter = 0xAB;
    cpu.register_x = 5;

    address_method.step_0(&mut cpu, &mut addr);
    assert_eq!(addr.address, 0xAB);
    assert_eq!(addr.bus_state, M6502AddressBus::AddressRead);
    assert_eq!(cpu.current_state.program_counter, 0xAC);
    addr.byte = 0xAD;

    address_method.step_1(&mut cpu, &mut addr);
    assert_eq!(cpu.lookup_address.address, 0xAD);
    assert_eq!(addr.bus_state, M6502AddressBus::AddressRead);
    assert_eq!(cpu.current_state.program_counter, 0xAD);
    addr.byte = 0xDE;

    address_method.step_2(&mut cpu, &mut addr);
    assert_eq!(cpu.lookup_address.address, 0xDEAD + (cpu.register_x as u16));
    assert_eq!(addr.bus_state, M6502AddressBus::CpuRead);
    assert_eq!(cpu.current_state.program_counter, 0xAD);
}

#[test]
fn test_address_method_absolute_y() {
    let address_method: &dyn AddressMethod = &AddressMethodAbsoluteY {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.current_state.program_counter = 0xAB;
    cpu.register_y = 5;

    address_method.step_0(&mut cpu, &mut addr);
    assert_eq!(addr.address, 0xAB);
    assert_eq!(addr.bus_state, M6502AddressBus::AddressRead);
    assert_eq!(cpu.current_state.program_counter, 0xAC);
    addr.byte = 0xAD;

    address_method.step_1(&mut cpu, &mut addr);
    assert_eq!(cpu.lookup_address.address, 0xAD);
    assert_eq!(addr.bus_state, M6502AddressBus::AddressRead);
    assert_eq!(cpu.current_state.program_counter, 0xAD);
    addr.byte = 0xDE;

    address_method.step_2(&mut cpu, &mut addr);
    assert_eq!(cpu.lookup_address.address, 0xDEAD + (cpu.register_y as u16));
    assert_eq!(addr.bus_state, M6502AddressBus::CpuRead);
    assert_eq!(cpu.current_state.program_counter, 0xAD);
}

#[test]
fn test_address_method_indirect() {
    let address_method: &dyn AddressMethod = &AddressMethodIndirect {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.current_state.program_counter = 0xAB;

    address_method.step_0(&mut cpu, &mut addr);
    assert_eq!(addr.address, 0xAB);
    assert_eq!(addr.bus_state, M6502AddressBus::AddressRead);
    assert_eq!(cpu.current_state.program_counter, 0xAC);
    addr.byte = 0xAD;

    address_method.step_1(&mut cpu, &mut addr);
    assert_eq!(addr.address, 0xAC);
    assert_eq!(addr.bus_state, M6502AddressBus::AddressRead);
    assert_eq!(cpu.lookup_address.address, 0xAD);
    assert_eq!(cpu.current_state.program_counter, 0xAD);
    addr.byte = 0xDE;

    address_method.step_2(&mut cpu, &mut addr);
    assert_eq!(cpu.lookup_address.address, 0xDEAD);
    assert_eq!(addr.address, 0xDEAD);
    assert_eq!(addr.bus_state, M6502AddressBus::AddressRead);
    addr.byte = 0xEF;

    address_method.step_3(&mut cpu, &mut addr);
    assert_eq!(cpu.lookup_address.address, 0xEF);
    assert_eq!(addr.address, 0xDEAE);
    assert_eq!(addr.bus_state, M6502AddressBus::AddressRead);
    addr.byte = 0xBE;

    address_method.step_4(&mut cpu, &mut addr);
    assert_eq!(cpu.lookup_address.address, 0xBEEF);
    assert_eq!(addr.address, 0xBEEF);
    assert_eq!(addr.bus_state, M6502AddressBus::CpuRead);

}

#[test]
fn test_address_method_indirect_x() {
    let address_method: &dyn AddressMethod = &AddressMethodIndirectX {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.current_state.program_counter = 0xAB;
    cpu.register_x = 5;

    address_method.step_0(&mut cpu, &mut addr);
    assert_eq!(addr.address, 0xAB);
    assert_eq!(addr.bus_state, M6502AddressBus::AddressRead);
    assert_eq!(cpu.current_state.program_counter, 0xAC);
    addr.byte = 0xAD;

    address_method.step_1(&mut cpu, &mut addr);
    assert_eq!(addr.address, 0xAD + (cpu.register_x as u16));
    assert_eq!(addr.bus_state, M6502AddressBus::AddressRead);
    addr.byte = 0xDE;

    address_method.step_2(&mut cpu, &mut addr);
    assert_eq!(cpu.lookup_address.address, 0xDE);
    assert_eq!(addr.address, 0xAE + (cpu.register_x as u16));
    assert_eq!(addr.bus_state, M6502AddressBus::AddressRead);
    addr.byte = 0xEF;

    address_method.step_3(&mut cpu, &mut addr);
    assert_eq!(cpu.lookup_address.address, 0xEFDE);
    assert_eq!(addr.address, 0xEFDE);
    assert_eq!(addr.bus_state, M6502AddressBus::CpuRead);

}

#[test]
fn test_address_method_indirect_y() {
    let address_method: &dyn AddressMethod = &AddressMethodIndirectY {};
    let mut cpu: M6502 = M6502::default();
    let mut addr: AddressBus = AddressBus::new(0, false, 0);
    cpu.current_state.program_counter = 0xAB;
    cpu.register_y = 5;

    address_method.step_0(&mut cpu, &mut addr);
    assert_eq!(addr.address, 0xAB);
    assert_eq!(addr.bus_state, M6502AddressBus::AddressRead);
    assert_eq!(cpu.current_state.program_counter, 0xAC);
    addr.byte = 0xAD;

    address_method.step_1(&mut cpu, &mut addr);
    assert_eq!(addr.address, 0xAD);
    assert_eq!(addr.bus_state, M6502AddressBus::AddressRead);
    addr.byte = 0xDE;

    address_method.step_2(&mut cpu, &mut addr);
    assert_eq!(cpu.lookup_address.address, 0xDE);
    assert_eq!(addr.address, 0xAE + (cpu.register_x as u16));
    assert_eq!(addr.bus_state, M6502AddressBus::AddressRead);
    addr.byte = 0xEF;

    address_method.step_3(&mut cpu, &mut addr);
    assert_eq!(cpu.lookup_address.address, 0xEFDE + (cpu.register_y as u16));
    assert_eq!(addr.address, 0xEFDE + (cpu.register_y as u16));
    assert_eq!(addr.bus_state, M6502AddressBus::CpuRead);

}
