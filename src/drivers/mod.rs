pub mod virtio_network_adapter;

pub trait PciDriver {
    fn probe(vendor: u16, device_id: u16) -> DeviceSupport;
}

pub enum DeviceSupport {
    Supported(&'static str),
    Unsupported
}

