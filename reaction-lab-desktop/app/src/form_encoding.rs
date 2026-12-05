pub(crate) struct FormEncoding;

impl FormEncoding {
    pub(crate) fn query(pairs: &[(&str, &str)]) -> String {
        let encoded: Vec<String> =
            pairs.iter().map(|(name, value)| format!("{}={}", Self::encode(name), Self::encode(value))).collect();

        if encoded.is_empty() { String::new() } else { format!("?{}", encoded.join("&")) }
    }

    fn encode(text: &str) -> String {
        let mut encoded = String::with_capacity(text.len());

        for byte in text.bytes() {
            match byte {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'*' | b'-' | b'.' | b'_' => encoded.push(char::from(byte)),
                b' ' => encoded.push('+'),
                _ => encoded.push_str(&format!("%{byte:02X}")),
            }
        }

        encoded
    }
}
