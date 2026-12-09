
use bevy::log::info;
use emucpu::prelude::*;

use crate::vcs_cartridge::{VcsCartridge, VcsCartridgeMapper};

pub struct VcsCartridgeF8 {
    has_super_chip: bool,
}

impl VcsCartridgeF8 {
    pub fn new(has_super_chip: bool) -> Self {
        VcsCartridgeF8 {
            has_super_chip
        }
    }

    fn set_bank(&mut self, location: u16, cart: &mut VcsCartridge) -> bool {
        if location == 0x1FF8 || location == 0x0FF8 {
            cart.memory_offset = 0x0000;
            return true;
        } else if location == 0x1FF9 || location == 0x0FF9 {
            cart.memory_offset = 0x1000;
            return true;
        }
        false
    }
}

impl VcsCartridgeMapper for VcsCartridgeF8 {

    fn execute_tick(&mut self, cart: &mut VcsCartridge, addr: &mut AddressBus) {

        let mut location = addr.address & 0x1FFF;
        let address_range = 0x1000..0x2000;
        let ram_range = 0x1000..0x1100;

        if self.set_bank(location, cart) {
            return;
        }

        if addr.write {
            if self.has_super_chip && ram_range.contains(&location) {
                info!("F8 write to {:04X} with byte {:02X}", location, addr.byte);
                cart.memory_ram[(location - 0x1000) as usize] = addr.byte;
                addr.write = false;
            }
        }
        else {
            if address_range.contains(&location) {

                if self.has_super_chip && ram_range.contains(&location) {
                    addr.byte = cart.memory_ram[(location - 0x1000) as usize];
                    return;
                }

                location -= 0x1000;
                location += cart.memory_offset;
                addr.byte = cart.memory[location as usize];
            }
        }
    }
}    
/*
pub struct VcsCartridgeF8 {
    pub memory: Vec<u8>,
    pub name: String,
    pub has_super_chip: bool,
    pub memory_offset: u16,
}

impl VcsCartridgeF8 {
    
    fn set_memory_offset(&mut self, location: u16) -> bool {
        if location == 0xFF8 {
            self.memory_offset = 0x0000;
            return true;
        }
        else if location == 0xFF9 {
            self.memory_offset = 0x1000;
            return true;
        }
    
        false
    }
}

impl BaseMemory for VcsCartridgeF8 {

    fn read(&mut self, location: u16) -> u8 {
        self.set_memory_offset(location);
        <Self as VcsCartridge>::read_offset(self, location, self.memory_offset)
    }

    fn load_data(&mut self, data: &[u8]) {
        self.memory = data.to_vec();
    }

    fn write(&mut self, location: u16, byte: u8) {
        if self.set_memory_offset(location) {
            return;
        }
        self.memory[location as usize] = byte;
    }

    fn check_location(&self, location: u16) {
        if location as usize > self.memory.len() {
            panic!("Bad cart read location address");
        }
    }

    fn get_name(&self) -> String {
        String::from("ROM cartridge")
    }

}

impl MemoryRom for VcsCartridgeF8 { }

impl VcsCartridge for VcsCartridgeF8 {

    fn read_a13(&mut self, location: u16, _a13set: bool) -> u8 {            
        <Self as BaseMemory>::read(self, location)
    }

    fn read_offset(&self, location: u16, mut memory_offset: u16) -> u8 {
        if location < 0x100 && self.has_super_chip {
            memory_offset = 0;
        }
        self.memory[location as usize + memory_offset as usize]
    }

}
*/
