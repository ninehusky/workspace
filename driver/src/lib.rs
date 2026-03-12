use iface::{Receive, UartData};

struct MyUart;

impl Receive for MyUart {
    fn receive_buffer(&self) {}
}

impl UartData for MyUart {}

#[flux::no_panic]
pub fn foo(x: &dyn UartData) {
    x.receive_buffer();
}
