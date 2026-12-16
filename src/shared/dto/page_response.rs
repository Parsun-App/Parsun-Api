use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageResponse<T> {
    pub content: Vec<T>,
    pub total_elements: i64,
    pub total_pages: i64,
    pub size: i64,
    pub number: i64,
    pub first: bool,
    pub last: bool,
    pub empty: bool,
}

impl<T> PageResponse<T> {
    pub fn new(content: Vec<T>, total: i64, size: i64, number: i64) -> Self {
        let total_pages = if total == 0 { 0 } else { (total + size - 1) / size };
        Self {
            content,
            total_elements: total,
            total_pages,
            size,
            number,
            first: number == 0,
            last: number + 1 >= total_pages,
            empty: total == 0,
        }
    }
}
