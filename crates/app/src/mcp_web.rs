//! The web build has no MCP server: browsers cannot listen on a socket.

use crate::Event;
pub use crate::protocol::*;
use std::num::NonZeroU16;
use winit::event_loop::EventLoopProxy;

pub struct Listener;

impl Listener {
    pub fn start(
        _port: NonZeroU16,
        _events: EventLoopProxy<Event>,
        _generation: u64,
    ) -> std::io::Result<Self> {
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "MCP is not available in the web build",
        ))
    }

    pub fn stop_after_response(&self) {}
}

pub fn port() -> Result<NonZeroU16, String> {
    Ok(NonZeroU16::new(7878).unwrap())
}
