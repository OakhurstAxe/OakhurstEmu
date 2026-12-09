
use bevy::log::info;
use emucpu::prelude::*;

use crate::vcs_cartridge::{VcsCartridge, VcsCartridgeMapper};

pub struct VcsCartridgeF6 {
}

impl VcsCartridgeF6 {

    fn set_bank(&mut self, location: u16, cart: &mut VcsCartridge) -> bool {

        if (0x1FF6..=0x1FF9).contains(&location) {
            cart.memory_offset = (location - 0x1FF6) * 0x1000;
            return true;
        }

        false
    }
}

impl VcsCartridgeMapper for VcsCartridgeF6 {

    fn execute_tick(&mut self, cart: &mut VcsCartridge, addr: &mut AddressBus) {

        let mut location = addr.address & 0x1FFF;
        let address_range = 0x1000..0x2000;

        if !address_range.contains(&location) {
            return;
        }
        
        if self.set_bank(location, cart) {
            return;
        }

        if addr.write {
            info!("F6 does not support writes to cartridge memory: location {:x}", location);
        }
        else {
            if address_range.contains(&location) {
                location -= 0x1000;
                location += cart.memory_offset;
                addr.byte = cart.memory[location as usize];
            }
        }
    }
}    

