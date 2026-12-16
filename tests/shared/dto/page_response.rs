use app::shared::dto::PageResponse;

#[test]
fn builds_paginated_response_with_multiple_pages() {
    let page = PageResponse::new(vec!["a", "b"], 5, 2, 0);

    assert_eq!(page.content, vec!["a", "b"]);
    assert_eq!(page.total_elements, 5);
    assert_eq!(page.total_pages, 3);
    assert_eq!(page.size, 2);
    assert_eq!(page.number, 0);
    assert!(page.first);
    assert!(!page.last);
    assert!(!page.empty);
}

#[test]
fn marks_last_page_and_non_first_page() {
    let page = PageResponse::new(vec!["e"], 5, 2, 2);

    assert_eq!(page.total_pages, 3);
    assert!(!page.first);
    assert!(page.last);
    assert!(!page.empty);
}

#[test]
fn builds_empty_page_response() {
    let page: PageResponse<String> = PageResponse::new(Vec::new(), 0, 10, 0);

    assert_eq!(page.total_pages, 0);
    assert!(page.first);
    assert!(page.last);
    assert!(page.empty);
}
