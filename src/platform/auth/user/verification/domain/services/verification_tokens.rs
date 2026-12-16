use uuid::Uuid;

pub fn generate() -> String {
    format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple())
}

pub fn hash(raw: &str) -> String {
    let mut result = String::with_capacity(64);
    let seeds: [u64; 4] = [
        0xcbf29ce484222325,
        0x84222325cbf29ce4,
        0x9e3779b97f4a7c15,
        0x517cc1b727220a95,
    ];
    for seed in seeds {
        let mut hash = seed;
        for byte in raw.as_bytes() {
            hash ^= *byte as u64;
            hash = hash.wrapping_mul(0x100000001b3);
        }
        result.push_str(&format!("{hash:016x}"));
    }
    result
}
