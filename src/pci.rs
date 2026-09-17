use alloc::vec::Vec;
use x86_64::instructions::port::Port;

use crate::drivers::PciDriver;
use crate::drivers::DeviceSupport;

const PCI_ADDRESS_PORT: u16 = 0x0cf8;
const PCI_DATA_PORT: u16 = 0x0cfc;

fn pci_address(bus: u8, device: u8, function: u8, offset: u8) -> u32 {
    0x8000_0000u32
        | ((bus as u32) << 16)
        | ((device as u32) << 11)
        | ((function as u32) << 8)
        | ((offset as u32) & 0xfc)
}

fn pci_config_read32(address: u32) -> u32 {
    unsafe {
        let mut addr_port: Port<u32> = Port::new(PCI_ADDRESS_PORT);
        let mut data_port: Port<u32> = Port::new(PCI_DATA_PORT);

        addr_port.write(address);
        data_port.read()
    }
}

fn pci_config_write32(address: u32, value: u32) {
    unsafe {
        let mut addr_port: Port<u32> = Port::new(PCI_ADDRESS_PORT);
        let mut data_port: Port<u32> = Port::new(PCI_DATA_PORT);

        addr_port.write(address);
        data_port.write(value);
    }
}

fn pci_vendor_id(bus: u8, device: u8, function: u8) -> u16 {
    let address = pci_address(bus, device, function, 0);
    (pci_config_read32(address) & 0xffff) as u16
}

fn pci_device_id(bus: u8, device: u8, function: u8) -> u16 {
    let address = pci_address(bus, device, function, 0);
    ((pci_config_read32(address) >> 16) & 0xffff) as u16
}

fn pci_class_subprog(bus: u8, device: u8, function: u8) -> (u8, u8, u8) {
    let address = pci_address(bus, device, function, 8);
    let subprog = pci_config_read32(address);

    let class = ((subprog >> 24) & 0xff) as u8;
    let subclass = ((subprog >> 16) & 0xff) as u8;
    let prog_if = ((subprog >> 8) & 0xff) as u8;

    (class, subclass, prog_if)
}

#[derive(Debug, Clone, Copy)]
pub struct PciDevice {
    pub bus: u8,
    pub device: u8,
    pub function: u8,
    pub vendor_id: u16,
    pub device_id: u16,
    pub class: u8,
    pub subclass: u8,
    pub prog_if: u8,
}

impl PciDevice {
    fn config_read32(&self, offset: u8) -> u32 {
        let address = pci_address(self.bus, self.device, self.function, offset);
        pci_config_read32(address)
    }

    fn config_write32(&self, offset: u8, value: u32){
        let address = pci_address(self.bus, self.device, self.function, offset);
        pci_config_write32(address, value);
    }

    pub fn enable_bus_master(&self) {
        let value = self.config_read32(0x04);
        let command = (value as u16) | (1 << 2);

        self.config_write32(0x04, (value & 0xffff_0000) | command as u32);
    }
}

/// Scan the PCI bus and return a list of discovered devices.
pub fn scan_pci() -> Vec<PciDevice> {
    let mut devices: Vec<PciDevice> = Vec::new();

    for bus in 0u8..=255u8 {
        for device in 0u8..32u8 {
            let vendor = pci_vendor_id(bus, device, 0);
            if vendor == 0xffff {
                continue;
            }

            // Check if device is multifunction
            let header_address = pci_address(bus, device, 0, 0x0c);
            let header_type = ((pci_config_read32(header_address) >> 16) & 0xff) as u8; // offset 0x0e is within 0x0c dword
            let is_multifunc = (header_type & 0x80) != 0;
            let max_functions = if is_multifunc { 8 } else { 1 };

            for function in 0u8..max_functions {
                let vendor = pci_vendor_id(bus, device, function);
                if vendor == 0xffff {
                    continue;
                }

                let device_id = pci_device_id(bus, device, function);
                let (class, subclass, prog_if) = pci_class_subprog(bus, device, function);

                devices.push(PciDevice {
                    bus,
                    device,
                    function,
                    vendor_id: vendor,
                    device_id,
                    class,
                    subclass,
                    prog_if,
                });
            }
        }
    }

    devices
}

pub struct PciDriverRegistry {
    probes: Vec<fn(u16, u16) -> DeviceSupport>,
}

impl PciDriverRegistry {
    pub fn new() -> Self {
        Self { probes: Vec::new() }
    }

    // Register a driver type by pushing its associated probe function
    pub fn register<T: PciDriver + 'static>(&mut self) {
        self.probes.push(T::probe);
    }

    // Find the first registered driver that supports the given vendor/device
    pub fn find_supported(&self, vendor: u16, device_id: u16) -> Option<&str> {
        for (_i, probe) in self.probes.iter().enumerate() {
            if let DeviceSupport::Supported(name) = probe(vendor, device_id) {
                return Some(name);
            }
        }
        None
    }
}