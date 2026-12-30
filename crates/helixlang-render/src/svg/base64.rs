// RFC 4648 standard alphabet, with padding and no line breaks in the URL.
pub fn base64(bytes: &[u8], out: &mut String) {
    const ALPHABET: &[u8; 64] =
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    out.reserve(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let mut padded = [0; 4];
        padded[1..=chunk.len()].copy_from_slice(chunk);
        let bits = u32::from_be_bytes(padded);
        for (i, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            out.push(if i > chunk.len() {
                '='
            } else {
                ALPHABET[((bits >> shift) & 63) as usize] as char
            });
        }
    }
}

#[test]
fn base64_padding_and_alphabet() {
    for (bytes, expected) in [
        (b"f".as_slice(), "Zg=="),
        (b"fo", "Zm8="),
        (b"foobar", "Zm9vYmFy"),
        (&[251, 255, 255], "+///"),
    ] {
        let mut out = String::new();
        base64(bytes, &mut out);
        assert_eq!(out, expected);
    }
}
