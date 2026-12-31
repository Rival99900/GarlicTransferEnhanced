//! The network of this PC during a transfer: when the Wi-Fi or the cable goes
//! away, the player is told, and the transfer is given three minutes before it
//! stops. Nothing is sent to the PS5 or on the network to know it: the address
//! this PC talks from is still there, or it is not.
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

/// How long a transfer waits for the network. The connection itself holds as long:
/// `hold_connection` of poc/dt_psk_client.py.
pub const PATIENCE: Duration = Duration::from_secs(180);
/// One miss is not enough: some systems change an address in two steps.
const SURE: u32 = 2;

#[derive(Debug, PartialEq)]
pub enum Change { None, Lost, Back, Over }

pub struct Link { ours: IpAddr, missed: u32, lost: Option<Instant> }

impl Link {
    /// The address this PC uses to talk to a PS5; nothing when there is none to watch.
    pub fn to(host: &str) -> Option<Self> {
        let host: IpAddr = host.split('%').next()?.parse().ok()?;
        let any: IpAddr = if host.is_ipv4() { Ipv4Addr::UNSPECIFIED.into() } else { Ipv6Addr::UNSPECIFIED.into() };
        let socket = UdpSocket::bind(SocketAddr::new(any, 0)).ok()?;
        // A datagram socket sends nothing when it connects.
        socket.connect(SocketAddr::new(host, 9)).ok()?;
        let ours = socket.local_addr().ok()?.ip();
        let link_local = matches!(ours, IpAddr::V6(address) if address.is_unicast_link_local());
        (!ours.is_unspecified() && !link_local).then_some(Self { ours, missed: 0, lost: None })
    }

    /// An address can only be bound while an interface has it.
    fn up(&self) -> bool { UdpSocket::bind(SocketAddr::new(self.ours, 0)).is_ok() }

    pub fn check(&mut self) -> Change { let up = self.up(); self.step(up, Instant::now()) }

    fn step(&mut self, up: bool, now: Instant) -> Change {
        if up {
            self.missed = 0;
            return if self.lost.take().is_some() { Change::Back } else { Change::None };
        }
        self.missed += 1;
        match self.lost {
            None if self.missed >= SURE => { self.lost = Some(now); Change::Lost }
            Some(since) if now.duration_since(since) >= PATIENCE => Change::Over,
            _ => Change::None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_cut_is_told_and_a_long_one_ends_the_transfer() {
        let mut link = Link { ours: Ipv4Addr::LOCALHOST.into(), missed: 0, lost: None };
        assert!(link.up());
        let start = Instant::now();
        let at = |seconds| start + Duration::from_secs(seconds);
        assert_eq!([link.step(false, at(0)), link.step(true, at(2))], [Change::None, Change::None], "one miss is not a cut");
        assert_eq!([link.step(false, at(4)), link.step(false, at(6)), link.step(false, at(100)), link.step(true, at(120)), link.step(true, at(122))],
            [Change::None, Change::Lost, Change::None, Change::Back, Change::None]);
        assert_eq!([link.step(false, at(200)), link.step(false, at(202)), link.step(false, at(381)), link.step(false, at(382))], [Change::None, Change::Lost, Change::None, Change::Over]);
    }

    #[test]
    fn an_address_that_left_is_seen() {
        // 192.0.2.0/24 is kept for the documentation: no PC has it.
        let link = Link { ours: Ipv4Addr::new(192, 0, 2, 9).into(), missed: 0, lost: None };
        assert!(!link.up());
        assert!(Link::to("not an address").is_none());
        assert_eq!(Link::to("127.0.0.1").unwrap().ours, IpAddr::from(Ipv4Addr::LOCALHOST));
    }
}
