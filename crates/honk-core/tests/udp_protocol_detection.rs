//! Negative tests for the single-datagram UDP protocol detector.
//!
//! The detector feeds `protocol(...)` routing, so a false positive reroutes
//! unrelated traffic. Each case below is a near-miss of a real protocol
//! signature (bad magic, bad version, truncated, wrong direction) or a
//! different protocol whose first bytes resemble one, and must stay
//! unclassified. Positive coverage lives beside the detector.

use honk_core::control::packet_sniffer::detect_udp_protocol;

fn assert_unclassified(name: &str, packet: &[u8]) {
    assert_eq!(
        detect_udp_protocol(packet),
        None,
        "{name} must not be classified: {packet:02x?}"
    );
}

#[test]
fn empty_and_short_datagrams_are_unclassified() {
    assert_unclassified("empty", &[]);
    assert_unclassified("one byte", &[0xc0]);
    assert_unclassified("eleven zero bytes", &[0u8; 11]);
    assert_unclassified("all ones", &[0xffu8; 32]);
}

#[test]
fn stun_near_misses_are_unclassified() {
    // Correct shape, wrong magic cookie.
    let mut bad_cookie = vec![0u8; 20];
    bad_cookie[4..8].copy_from_slice(&[0x21, 0x12, 0xa4, 0x43]);
    assert_unclassified("stun bad cookie", &bad_cookie);

    // Correct cookie, length field disagrees with the datagram size.
    let mut bad_length = vec![0u8; 20];
    bad_length[2..4].copy_from_slice(&4u16.to_be_bytes());
    bad_length[4..8].copy_from_slice(&[0x21, 0x12, 0xa4, 0x42]);
    assert_unclassified("stun length mismatch", &bad_length);

    // Correct cookie, top two bits set (not a STUN message type).
    let mut bad_type = vec![0u8; 20];
    bad_type[0] = 0x40;
    bad_type[4..8].copy_from_slice(&[0x21, 0x12, 0xa4, 0x42]);
    assert_unclassified("stun top bits set", &bad_type);

    // Truncated below the 20-byte header.
    let mut truncated = vec![0u8; 19];
    truncated[4..8].copy_from_slice(&[0x21, 0x12, 0xa4, 0x42]);
    assert_unclassified("stun truncated", &truncated);
}

#[test]
fn dtls_near_misses_are_unclassified() {
    // TLS 1.2 record version (0x0303) is not DTLS, even over UDP.
    let mut tls_record = vec![0u8; 20];
    tls_record[0] = 22;
    tls_record[1] = 0x03;
    tls_record[2] = 0x03;
    assert_unclassified("tls record over udp", &tls_record);

    // DTLS version but a content type outside 20..=23.
    let mut bad_type = vec![0u8; 20];
    bad_type[0] = 24;
    bad_type[1] = 0xfe;
    bad_type[2] = 0xfd;
    assert_unclassified("dtls bad content type", &bad_type);

    // Fragment length runs past the end of the datagram.
    let mut bad_length = vec![0u8; 20];
    bad_length[0] = 22;
    bad_length[1] = 0xfe;
    bad_length[2] = 0xfd;
    bad_length[11..13].copy_from_slice(&100u16.to_be_bytes());
    assert_unclassified("dtls fragment overrun", &bad_length);
}

#[test]
fn ntp_near_misses_are_unclassified() {
    // Version 5 does not exist.
    let mut bad_version = vec![0u8; 48];
    bad_version[0] = (5 << 3) | 3;
    assert_unclassified("ntp version 5", &bad_version);

    // Mode 1 (symmetric active) and mode 6 (control) are not client/server.
    for mode in [1u8, 6] {
        let mut packet = vec![0u8; 48];
        packet[0] = (4 << 3) | mode;
        assert_unclassified("ntp non client/server mode", &packet);
    }

    // Valid header, wrong datagram size.
    for len in [47usize, 49] {
        let mut packet = vec![0u8; len];
        packet[0] = 0x23;
        assert_unclassified("ntp wrong size", &packet);
    }
}

#[test]
fn bittorrent_near_misses_are_unclassified() {
    // Tracker magic with action 1 (announce) instead of 0 (connect).
    let mut announce = vec![0u8; 16];
    announce[0..8].copy_from_slice(&0x0000_0417_2710_1980u64.to_be_bytes());
    announce[11] = 1;
    assert_unclassified("tracker announce action", &announce);

    // uTP version 2 does not exist.
    let mut utp_v2 = vec![0u8; 20];
    utp_v2[0] = (4 << 4) | 2;
    utp_v2[12..16].copy_from_slice(&[0, 1, 0, 0]);
    assert_unclassified("utp version 2", &utp_v2);

    // uTP SYN with a zero window is not a plausible handshake.
    let mut utp_zero_window = vec![0u8; 20];
    utp_zero_window[0] = (4 << 4) | 1;
    assert_unclassified("utp syn zero window", &utp_zero_window);
}

#[test]
fn quic_near_misses_are_unclassified() {
    // Long header with a grease/unknown version.
    let mut grease = vec![0u8; 20];
    grease[0] = 0xc0;
    grease[1..5].copy_from_slice(&0x0a0a_0a0au32.to_be_bytes());
    assert_unclassified("quic grease version", &grease);

    // Short header alone proves nothing about the protocol.
    let mut short_header = vec![0u8; 32];
    short_header[0] = 0x40;
    assert_unclassified("quic short header", &short_header);
}

#[test]
fn dns_near_misses_are_unclassified() {
    // Response (QR=1), not a query.
    let mut response = vec![0u8; 16];
    response[2] = 0x80;
    response[5] = 1;
    assert_unclassified("dns response", &response);

    // Non-zero opcode (inverse query).
    let mut opcode = vec![0u8; 16];
    opcode[2] = 0x08;
    opcode[5] = 1;
    assert_unclassified("dns opcode", &opcode);

    // No question.
    assert_unclassified("dns qdcount zero", &[0u8; 16]);

    // Answers present in a supposed query.
    let mut answers = vec![0u8; 16];
    answers[5] = 1;
    answers[7] = 1;
    assert_unclassified("dns ancount nonzero", &answers);

    // Truncated below the 12-byte header.
    let mut truncated = vec![0u8; 11];
    truncated[5] = 1;
    assert_unclassified("dns truncated", &truncated);
}

#[test]
fn other_protocols_are_unclassified() {
    // WireGuard handshake initiation: type 1, reserved zeroes, sender index.
    let mut wireguard = vec![0u8; 148];
    wireguard[0] = 1;
    wireguard[4..8].copy_from_slice(&[1, 2, 3, 4]);
    assert_unclassified("wireguard initiation", &wireguard);

    // Plaintext HTTP request sent over UDP.
    assert_unclassified(
        "http over udp",
        b"GET / HTTP/1.1\r\nHost: example.com\r\n\r\n",
    );
}
