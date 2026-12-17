use std::sync::{Mutex, OnceLock};

#[derive(Debug)]
pub struct BusinessMessages {
    pub exact: &'static [(&'static str, &'static str)],
    pub prefixes: &'static [(&'static str, &'static str)],
}

fn registry() -> &'static Mutex<Vec<&'static BusinessMessages>> {
    static REGISTRY: OnceLock<Mutex<Vec<&'static BusinessMessages>>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(Vec::new()))
}

pub fn register(messages: &'static BusinessMessages) {
    let mut entries = registry()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if entries
        .iter()
        .any(|existing| std::ptr::eq(*existing, messages))
    {
        return;
    }
    entries.push(messages);
}

pub fn translate(source: &str) -> Option<&'static str> {
    let entries = registry()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    for messages in entries.iter() {
        if let Some((_, key)) = messages
            .exact
            .iter()
            .find(|(message, _)| *message == source)
        {
            return Some(key);
        }
    }
    let mut selected: Option<(&'static str, usize)> = None;
    for messages in entries.iter() {
        for (prefix, key) in messages.prefixes {
            if source.starts_with(prefix)
                && selected.is_none_or(|(_, length)| prefix.len() > length)
            {
                selected = Some((*key, prefix.len()));
            }
        }
    }
    selected.map(|(key, _)| key)
}
