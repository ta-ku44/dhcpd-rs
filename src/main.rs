use std::net::{Ipv4Addr, UdpSocket};

use bytes::Buf;

#[derive(Debug)]
struct Message {
    op: u8,
    htype: u8,
    hlen: u8,
    hops: u8,
    xid: u32,
    secs: u16,
    flags: u16,
    ciaddr: Ipv4Addr,
    yiaddr: Ipv4Addr,
    siaddr: Ipv4Addr,
    giaddr: Ipv4Addr,
    chaddr: [u8; 16],
    sname: [u8; 64],
    file: [u8; 128],
    options: Vec<(u8, Vec<u8>)>,
}

impl TryFrom<&[u8]> for Message {
    type Error = std::io::Error;

    fn try_from(mut value: &[u8]) -> Result<Self, Self::Error> {
        fn read_array<const N: usize>(buf: &mut &[u8]) -> Result<[u8; N], std::io::Error> {
            let mut dst = [0; N];
            buf.try_copy_to_slice(&mut dst)?;
            Ok(dst)
        }

        // TODO: magic cookieの確認とoptionsのTLVパース
        Ok(Message {
            op: value.try_get_u8()?,
            htype: value.try_get_u8()?,
            hlen: value.try_get_u8()?,
            hops: value.try_get_u8()?,
            xid: value.try_get_u32()?,
            secs: value.try_get_u16()?,
            flags: value.try_get_u16()?,
            ciaddr: Ipv4Addr::from(value.try_get_u32()?),
            yiaddr: Ipv4Addr::from(value.try_get_u32()?),
            siaddr: Ipv4Addr::from(value.try_get_u32()?),
            giaddr: Ipv4Addr::from(value.try_get_u32()?),
            chaddr: read_array(&mut value)?,
            sname: read_array(&mut value)?,
            file: read_array(&mut value)?,
            options: Vec::new(),
        })
    }
}

fn main() -> std::io::Result<()> {
    let socket = UdpSocket::bind("0.0.0.0:67").expect("bind should succeed");
    let mut buf = [0; 1522];

    loop {
        let (amt, src) = socket.recv_from(&mut buf)?;
        let buf = &buf[..amt];
        println!("{amt} bytes from {src}");

        let msg: Message = match buf.try_into() {
            Ok(r) => r,
            Err(e) => {
                eprintln!("{e:?}");
                continue;
            }
        };
        println!("{msg:?}");
    }
}
