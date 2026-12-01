//! Lab 06-01 — Parse gRPC length-prefaced frame
//!
//! **WHY:** Trusting unbounded lengths OOMs workers (classic prod incident class).
//! **HARD MODE:** Wipe; rebuild parse_grpc_frame.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrpcFrame<'a> {
    pub compressed: bool,
    pub message: &'a [u8],
}

pub fn parse_grpc_frame<'a>(buf: &'a [u8], max_msg: u32) -> Result<GrpcFrame<'a>, &'static str> {
    if buf.len() < 5 {
        return Err("short-header");
    }
    let compressed = buf[0] != 0;
    let length = u32::from_be_bytes([buf[1], buf[2], buf[3], buf[4]]);
    if length > max_msg {
        return Err("oversize");
    }
    let need = 5usize + length as usize;
    if buf.len() < need {
        return Err("short-body");
    }
    Ok(GrpcFrame {
        compressed,
        message: &buf[5..need],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ok() {
        let mut buf = vec![0, 0, 0, 0, 3, b'a', b'b', b'c'];
        let f = parse_grpc_frame(&buf, 1024).unwrap();
        assert!(!f.compressed);
        assert_eq!(f.message, b"abc");
        buf[0] = 1;
        assert!(parse_grpc_frame(&buf, 1024).unwrap().compressed);
    }

    #[test]
    fn fail_closed_oversize_and_short() {
        let buf = vec![0, 0, 0, 0, 3, b'a', b'b'];
        assert_eq!(parse_grpc_frame(&buf, 1024), Err("short-body"));
        let big = vec![0, 0, 0, 1, 0]; // length 256
        assert_eq!(parse_grpc_frame(&big, 128), Err("oversize"));
        assert_eq!(parse_grpc_frame(&[0, 0], 10), Err("short-header"));
    }
}
