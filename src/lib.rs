
pub trait NetWorkDevice {
    fn new() -> Self;
    fn get_netwrok_device() -> net::Hardware;
}

// impl NetWorkDevice

pub struct MacAddr{
    mac_addr: mac::Mac,
}

// @TODO 
impl MacAddr{
    fn new() -> Self {
        // #[os = "Linux"]
        
        // #[os = "Windows"]
    }
}


fn main() {
    println!("Hello, world!");
}
