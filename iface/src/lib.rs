pub trait Receive {
    fn receive_buffer(&self);
}

pub trait UartData: Receive {}
