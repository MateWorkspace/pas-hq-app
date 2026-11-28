use pas_hq_app::domain::usecases::PageSlice;

/// The total travels with the page so a paginator can size itself, and it is
/// independent of how many rows this page happens to hold.
#[test]
fn a_page_slice_keeps_its_total_independent_of_the_items() {
    let slice = PageSlice::new(vec![1, 2], 57);

    assert_eq!(slice.items.len(), 2);
    assert_eq!(slice.total, 57);
}

#[test]
fn an_empty_page_still_reports_the_matching_total() {
    // A filter can match rows while the requested offset sits past the end; the
    // paginator must still know how many pages exist.
    let slice = PageSlice::<i32>::new(vec![], 42);

    assert!(slice.items.is_empty());
    assert_eq!(slice.total, 42);
}

#[test]
fn a_slice_of_rows_reports_its_own_length() {
    let slice = PageSlice::of(vec!["a", "b", "c"]);

    assert_eq!(slice.total, 3);
}

#[test]
fn a_default_slice_is_empty() {
    let slice = PageSlice::<u8>::default();

    assert!(slice.items.is_empty());
    assert_eq!(slice.total, 0);
}
