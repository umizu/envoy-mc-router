const MAX_PACKET_LEN: usize = 300;
const HANDSHAKE_ID: i32 = 0x00;

pub struct Packet<'a> {
    pub packet_id: i32,
    pub data: &'a [u8],
}

#[expect(dead_code)]
pub struct Handshake {
    pub protocol_version: i32,
    pub server_address: String,
    pub server_port: u16,
    pub intent: Intent,
}

pub enum Intent {
    Status = 1,
    Login = 2,
    Transfer = 3,
}

impl TryFrom<i32> for Intent {
    type Error = i32;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Intent::Status),
            2 => Ok(Intent::Login),
            3 => Ok(Intent::Transfer),
            _ => Err(value),
        }
    }
}

pub enum Parse {
    Done(Handshake),
    NeedMore,
    Invalid,
}

/// result of reading one value from the front of a buffer.
enum Read<T> {
    /// the value, and how many bytes it used.
    Ok(T, usize),
    Short,
    Bad,
}

/// https://minecraft.wiki/w/Java_Edition_protocol/Packets#Type:VarInt)
fn read_varint(buf: &[u8]) -> Read<i32> {
    let mut value: u32 = 0;
    for i in 0..5 {
        let Some(&byte) = buf.get(i) else {
            return Read::Short;
        };
        value |= ((byte & 0x7F) as u32) << (7 * i);
        if byte & 0x80 == 0 {
            return Read::Ok(value as i32, i + 1);
        }
    }
    Read::Bad
}

/// splits one length-prefixed packet off the front of `buf`
fn read_packet(buf: &[u8]) -> Read<Packet<'_>> {
    let (len, n) = match read_varint(buf) {
        Read::Ok(len, n) => (len, n),
        Read::Short => return Read::Short,
        Read::Bad => return Read::Bad,
    };
    if len <= 0 || len as usize > MAX_PACKET_LEN {
        return Read::Bad;
    }
    let len = len as usize;
    let Some(body) = buf.get(n..n + len) else {
        return Read::Short; // bytes still arriving
    };

    let (packet_id, id_len) = match read_varint(body) {
        Read::Ok(id, k) => (id, k),
        _ => return Read::Bad,
    };
    Read::Ok(
        Packet {
            packet_id: packet_id,
            data: &body[id_len..],
        },
        n + len,
    )
}

fn decode_handshake(data: &[u8]) -> Option<Handshake> {
    let mut pos = 0;

    let Read::Ok(protocol_version, n) = read_varint(&data[pos..]) else {
        return None;
    };
    pos += n;

    let Read::Ok(addr_len, n) = read_varint(&data[pos..]) else {
        return None;
    };
    pos += n;
    if !(1..=255).contains(&addr_len) {
        return None;
    }
    let raw = data.get(pos..pos + addr_len as usize)?;
    pos += addr_len as usize;
    let address = std::str::from_utf8(raw).ok()?;

    let port_bytes = data.get(pos..pos + 2)?;
    let server_port = u16::from_be_bytes([port_bytes[0], port_bytes[1]]);
    pos += 2;

    let Read::Ok(intent, _) = read_varint(&data[pos..]) else {
        return None;
    };
    let intent = Intent::try_from(intent).ok()?;

    Some(Handshake {
        protocol_version: protocol_version,
        server_address: normalize(address),
        server_port: server_port,
        intent: intent,
    })
}

fn normalize(address: &str) -> String {
    address
        .split('\0')
        .next()
        .unwrap_or("")
        .trim_end_matches('.')
        .to_ascii_lowercase()
}

pub fn parse_handshake(buf: &[u8]) -> Parse {
    if buf.first() == Some(&0xFE) {
        // legacy server list ping
        return Parse::Invalid;
    }
    if let Read::Ok(_, n) = read_varint(buf) {
        if let Some(&id) = buf.get(n) {
            if id != HANDSHAKE_ID as u8 {
                return Parse::Invalid;
            }
        }
    }

    let packet = match read_packet(buf) {
        Read::Ok(packet, _) => packet,
        Read::Short => return Parse::NeedMore,
        Read::Bad => return Parse::Invalid,
    };
    if packet.packet_id != HANDSHAKE_ID {
        return Parse::Invalid;
    }
    match decode_handshake(packet.data) {
        Some(hs) if !hs.server_address.is_empty() => Parse::Done(hs),
        _ => Parse::Invalid,
    }
}
