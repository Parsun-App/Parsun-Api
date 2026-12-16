use std::io::Read;

pub fn pdf_text(bytes: &[u8]) -> String {
    let mut output = String::new();
    let mut cursor = 0;
    while let Some(position) = find(bytes, b"stream", cursor) {
        let mut start = position + "stream".len();
        if bytes.get(start) == Some(&b'\r') {
            start += 1;
        }
        if bytes.get(start) == Some(&b'\n') {
            start += 1;
        }
        let Some(end) = find(bytes, b"endstream", start) else {
            break;
        };
        let data = &bytes[start..end];
        let mut decoded = Vec::new();
        if flate2::read::ZlibDecoder::new(data).read_to_end(&mut decoded).is_ok() {
            output.push_str(&String::from_utf8_lossy(&decoded));
        } else {
            output.push_str(&String::from_utf8_lossy(data));
        }
        cursor = end + "endstream".len();
    }
    if output.is_empty() {
        output.push_str(&String::from_utf8_lossy(bytes));
    }
    output
}

fn find(haystack: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    if from >= haystack.len() {
        return None;
    }
    haystack[from..]
        .windows(needle.len())
        .position(|window| window == needle)
        .map(|index| index + from)
}
