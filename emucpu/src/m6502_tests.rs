use rstest::rstest;
use serde::Deserialize;
use std::fs;
use std::fs::*;
use std::io::BufReader;

use crate::m6502::*;

#[derive(Deserialize, Debug)]
struct CpuTestConfig {
    #[serde(rename = "name")]
    _name: String,
    #[serde(rename = "initial")]
    initial_state: CpuState,
    #[serde(rename = "final")]
    final_state: CpuState,
    cycles: Vec<DataBus>,
}

#[derive(Deserialize, Debug)]
struct CpuState {
    pc: u16,
    s: u8,
    a: u8,
    x: u8,
    y: u8,
    p: u8,
    ram: Vec<RamState>,
}

#[derive(Deserialize, Debug)]
struct RamState {
    address: u16,
    value: u8,
}

#[derive(Deserialize, Debug)]
struct DataBus {
    address: u16,
    value: u8,
    is_write: String,
}

#[rstest]
fn test_opcodes() {
    let entries = fs::read_dir("./src/tests/json_tests/").unwrap();

    let file_names: Vec<String> = entries
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            if path.is_file() {
                // Uses lossy conversion in case a filename contains invalid UTF-8
                Some(path.file_name()?.to_string_lossy().into_owned())
            } else {
                None
            }
        })
        .collect();

    for file_name in file_names {
        //let file = File::open(format!("./src/tests/json_tests/{}.json", opcode)).unwrap();
        let file = File::open(format!("./src/tests/json_tests/{}", file_name)).unwrap();
        let reader = BufReader::new(file);

        // Parse the JSON directly into your struct
        let mut config: Vec<CpuTestConfig> = serde_json::from_reader(reader).unwrap();

        for test_config in &mut config {
println!("Next run Opcode: {}", file_name);
            let mut cpu: M6502Runner = M6502Runner::new(M6502Version::AtariVcs);
            let mut addr: AddressBus = AddressBus { address: 0 , write: false, byte: 0x01, is_accumulator: false };// bus_state: M6502AddressBus::None };

            cpu.cpu.stack_pointer_page = 0x100;
            cpu.cpu.current_state.program_counter = test_config.initial_state.pc;
            cpu.cpu.prefetch_state.program_counter = test_config.initial_state.pc;
            cpu.cpu.accumulator = test_config.initial_state.a;
            cpu.cpu.register_x = test_config.initial_state.x;
            cpu.cpu.register_y = test_config.initial_state.y;
            cpu.cpu.status_register = test_config.initial_state.p;
            cpu.cpu.stack_pointer = test_config.initial_state.s;
            cpu.cpu.current_state.op_code = 0x0c;
            cpu.is_reset_set = false;
            cpu.runner_step = M6502RunnerStep::ReadPc;
            //addr.bus_state = M6502AddressBus::ReadOpCode;     
            addr.address = test_config.initial_state.pc;

            for cycle in &test_config.cycles {
                let mut found = false;
                for memory in &mut test_config.initial_state.ram {
                    if memory.address == addr.address {
                        found = true;
                        if addr.write {
                            memory.value = addr.byte;
                        }
                        addr.byte = memory.value;
                    }
                }
                if !found {
                    test_config.initial_state.ram.push(RamState{ address: addr.address, value: addr.byte });
                }


println!("cycle address: {:x} value: {:x} write: {}", cycle.address, cycle.value, cycle.is_write);
println!("addr address: {:x} value: {:x} write: {}", addr.address, addr.byte, addr.write);

                assert_eq!(cycle.address, addr.address);
                assert_eq!(cycle.is_write == "write", addr.write);
                assert_eq!(cycle.value, addr.byte);

                cpu.execute_tick(&mut addr);

            }
            assert_eq!(test_config.final_state.pc, cpu.cpu.current_state.program_counter);
            assert_eq!(test_config.final_state.p, cpu.cpu.status_register);
            assert_eq!(test_config.final_state.a, cpu.cpu.accumulator);
            assert_eq!(test_config.final_state.x, cpu.cpu.register_x);
            assert_eq!(test_config.final_state.y, cpu.cpu.register_y);
            assert_eq!(test_config.final_state.s, cpu.cpu.stack_pointer);

            for check_memory in &test_config.final_state.ram {
                
                let mut found = false;
                for memory in &test_config.initial_state.ram {
                    if memory.address == check_memory.address {
                        found = true;
                        assert_eq!(check_memory.value, memory.value);
                    }
                }
                assert!(found);
            }    

        }
    }
}



